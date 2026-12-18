use std::{future::Future, sync::Arc, time::{Duration,Instant}};

use anyhow::{Context as _, Result, anyhow, ensure};
use axum::{Json, extract::{Path, State}, http::{HeaderMap, StatusCode}};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::Serialize;
use serde_json::{Value, json};

use crate::{
    agentes::{
        autorizacion_ipc::{huella_solicitud,nonce},
        evaluador::{inferencia::Evaluar, perfil::{self, Borrador, Evidencia, Propuesta}},
        mensajes::{self, Cabecera, Solicitud, TipoResultado},
        supervisor::{Acuse, Desenlace, Peticion, Supervisor},
    },
    app::{errores::ErrorApi, estado::Estado, planificacion::{LlegadaIa,Permiso}},
    modules::acceso::sesiones::Identidad,
    modules::entrevista::ollama::{DIGEST_MODELO, FinFisicoIncierto, MODELO},
    shared::{autorizacion, operaciones::Operacion, trazas},
};

use super::{criterios, evidencia::{self, Contexto}, publicacion, revisiones};

const VIGENCIA_TOMA: i64 = 30;
const INTERVALO_RENOVACION: Duration = Duration::from_secs(10);

#[derive(Clone)]
struct Toma {
    entrega_id: String,
    operacion_id: String,
}

struct Cabeza {
    entrega_id: String,
    intento_id: String,
    revision: i64,
    llegada_estimada_ms: u64,
}

async fn procesar_controlada(app: &Estado, supervisor: &Supervisor) -> Result<bool, ErrorApi> {
    if !app.planificador.control_disponible(perfil::AGENTE) {
        return Ok(false);
    }
    let cabeza = app.consultar(|db| Ok(db.query_row(
        "SELECT l.id,l.intento_id,l.revision,coalesce(unixepoch(w.creado_en)*1000,0)
         FROM trabajos_evaluacion w JOIN entregas l ON l.id=w.entrega_id
         WHERE w.estado='pendiente' AND w.reintentar_desde<=unixepoch()
           AND w.ultimo_error IS NOT 'toma_perdida'
           AND NOT EXISTS(SELECT 1 FROM evaluaciones v WHERE v.entrega_id=l.id)
         ORDER BY w.creado_en,w.entrega_id LIMIT 1", [],
        |r| Ok(Cabeza { entrega_id:r.get(0)?,intento_id:r.get(1)?,revision:r.get(2)?,llegada_estimada_ms:r.get(3)? }),
    ).optional()?)).await?;
    let Some(cabeza) = cabeza else { return Ok(false) };
    let Some(secuencia) = app.siguiente_secuencia()? else { return Ok(false) };
    let ahora = Instant::now();
    let edad = trazas::ahora_ms().saturating_sub(cabeza.llegada_estimada_ms);
    let vence = if edad>=240_000 {
        ahora
    } else {
        ahora+Duration::from_millis(240_000-edad)
    };
    let id = nonce().map_err(ErrorApi::interno)?;
    let llegada = LlegadaIa {
        secuencia,agente:perfil::AGENTE,intento_id:cabeza.intento_id.clone(),ejecucion_id:id.clone(),
        recibido:ahora,vence,coste:Duration::ZERO,
    };
    let toma = Arc::new(Toma { entrega_id:cabeza.entrega_id.clone(),operacion_id:nonce().map_err(ErrorApi::interno)? });
    let Ok(permiso) = app.planificador.solicitar(llegada).await else { return Ok(false) };
    let resultado = ejecutar_controlada(app,supervisor,&permiso,&toma,cabeza,secuencia).await;
    let incierta = resultado.as_ref().err().is_some_and(|error| error.is::<FinFisicoIncierto>());
    let persistido = {
        let toma = toma.clone();
        app.consultar_reservada(move |db| {
            Operacion::resolver_reserva(db,&toma.operacion_id,!incierta)?;
            if incierta {
                db.execute(
                    "UPDATE trabajos_evaluacion SET ultimo_error='ejecucion_incierta'
                     WHERE entrega_id=?1 AND toma_id=?2 AND estado='en_curso'",
                    params![toma.entrega_id,toma.operacion_id],
                )?;
            }
            Ok(())
        }).await
    };
    if persistido.is_ok() && !incierta {
        app.planificador.fin_acreditado(permiso).map_err(|_| ErrorApi::interno("No se pudo liberar el planificador."))?;
    } else {
        app.planificador.suspender();
    }
    persistido?;
    match resultado {
        Ok(procesada) => Ok(procesada),
        Err(_) if incierta => Ok(false),
        Err(_) => {
            reprogramar(app,(*toma).clone(),"evaluacion_no_confirmada").await?;
            Ok(false)
        }
    }
}

async fn ejecutar_controlada(
    app: &Estado, supervisor: &Supervisor, permiso: &Permiso, toma: &Arc<Toma>,
    cabeza: Cabeza, secuencia: i64,
) -> Result<bool> {
    let previa = toma.clone();
    let ejecucion = permiso.ejecucion_id().to_owned();
    let revision = cabeza.revision;
    let tomada = app.consultar_reservada(move |db| {
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let filas = tx.execute(
            "UPDATE trabajos_evaluacion SET estado='en_curso',toma_id=?1,vence=unixepoch()+?2,ultimo_error=NULL
             WHERE entrega_id=?3 AND estado='pendiente' AND reintentar_desde<=unixepoch()
               AND ultimo_error IS NOT 'toma_perdida'
               AND NOT EXISTS(SELECT 1 FROM evaluaciones WHERE entrega_id=?3)",
            params![previa.operacion_id,VIGENCIA_TOMA,previa.entrega_id],
        )?;
        if filas!=1 { return Ok(false); }
        tx.execute(
            "INSERT INTO ejecuciones (id,operacion_id,toma_id,intento_id,entrega_id,revision,agente,clase,
                 secuencia,llegada_ms,limite_ms,estado,ruta)
             VALUES (?1,?2,?2,?3,?4,?5,'evaluador','evaluacion',?6,?7,?7+240000,'pendiente','evaluacion')",
            params![ejecucion,previa.operacion_id,cabeza.intento_id,previa.entrega_id,revision,
                secuencia,cabeza.llegada_estimada_ms],
        )?;
        tx.commit()?;
        Ok(true)
    }).await.map_err(|error| anyhow!(error.mensaje))?;
    if !tomada { return Ok(false); }
    let entrega = toma.entrega_id.clone();
    let (contexto,aplicables) = app.consultar(move |db| preparar_contexto(db,&entrega)).await
        .map_err(|error| anyhow!(error.mensaje))?;
    let cabecera = cabecera_evaluacion(toma,&contexto);
    let (propuesta,invocacion) = if aplicables.is_empty() {
        (Propuesta { observaciones:Vec::new() },Value::Null)
    } else {
        let contenido = contenido_evaluacion(&contexto,&aplicables);
        let huella = huella_solicitud(&contenido)?;
        let control = app.planificador.consumir_control(permiso,&huella)
            .map_err(|causa| anyhow!("No hay presupuesto acreditado para la evaluación: {causa:?}"))?;
        let para_envio = toma.clone();
        let generacion_motor = control.generacion_motor;
        let envio = supervisor.enviar_autorizado(
            permiso,toma.operacion_id.clone(),revision,
            Peticion::Evaluar(Solicitud { cabecera:cabecera.clone(),contenido }),
            |correlacion| async move {
                app.consultar_reservada(move |db| {
                    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
                    let actualizadas = tx.execute(
                        "UPDATE ejecuciones SET estado='enviando',generacion_canal=?1,generacion_motor=?2
                         WHERE id=?3 AND toma_id=?4 AND revision=?5 AND estado='pendiente' AND clase='evaluacion'
                           AND invalidada_ms IS NULL
                           AND EXISTS(SELECT 1 FROM trabajos_evaluacion WHERE entrega_id=?6
                               AND estado='en_curso' AND toma_id=?4 AND vence>unixepoch())
                           AND NOT EXISTS(SELECT 1 FROM ejecuciones WHERE estado IN ('enviando','autorizada','incierta'))",
                        params![correlacion.orden_canal,generacion_motor,correlacion.ejecucion_id,para_envio.operacion_id,
                            revision,para_envio.entrega_id],
                    )?;
                    tx.commit()?;
                    Ok(actualizadas==1)
                }).await.unwrap_or(false)
            },
        );
        let (salida,perdida) = con_renovacion(app,toma,envio).await;
        let respuesta = match salida {
            Desenlace::Fin(Acuse::Evaluacion(respuesta)) => respuesta,
            Desenlace::Fin(Acuse::Error { mensaje }) if mensaje=="motor_no_verificado" => {
                app.planificador.suspender();
                return Err(anyhow!("La huella del motor dejó de estar verificada."));
            }
            Desenlace::Incierto => return Err(FinFisicoIncierto.into()),
            _ => return Err(anyhow!("No se obtuvo respuesta válida del Evaluador.")),
        };
        if perdida {
            let toma = toma.clone();
            app.consultar_reservada(move |db| Ok(dejar_en_revision(db,&toma)?)).await
                .map_err(|error| anyhow!(error.mensaje))?;
            return Ok(false);
        }
        if respuesta.resultado.cotejar_presupuesto(&control.presupuesto,Some(control.entrada_total)).is_err() {
            app.planificador.suspender();
            return Err(anyhow!("La evaluación perdió su presupuesto acreditado."));
        }
        interpretar_evaluacion(toma,&cabecera,respuesta)?
    };
    let (borrador,detalle) = aplicar_evaluacion(&contexto,&aplicables,&cabecera,propuesta,invocacion)?;
    let toma = (**toma).clone();
    let observacion = trazas::observacion();
    app.consultar_reservada(move |db| guardar(db,toma,borrador,detalle,observacion.as_ref())).await
        .map_err(|error| anyhow!(error.mensaje))
}

pub async fn cola(app: Estado) {
    loop {
        if let Err(error) = procesar_siguiente(&app).await {
            trazas::registro(&format!("Error en la cola de evaluación: {}", error.mensaje));
        }
        app.planificador.esperar_trabajo().await;
    }
}

pub async fn procesar_siguiente(app: &Estado) -> Result<bool, ErrorApi> {
    let Some(supervisor) = &app.trabajadores else { return Ok(false) };
    if !app.tiene_base() {
        return Ok(false);
    }
    if supervisor.es_controlado() {
        return procesar_controlada(app,supervisor).await;
    }
    let Some(toma) = app.consultar(tomar).await? else { return Ok(false) };
    let observacion = app.observador.as_ref().map(|observador| observador.peticion());
    trazas::observar(observacion, procesar_toma(app, supervisor, toma)).await
}

async fn procesar_toma(app: &Estado, supervisor: &Supervisor, toma: Toma) -> Result<bool, ErrorApi> {
    if let Some(observacion) = trazas::observacion() {
        observacion.registrar("toma_evaluacion", json!({"entrega":toma.entrega_id, "operacion":toma.operacion_id}));
    }
    trazas::evento("SIRCLE_EVALUACION_TOMA", &json!({
        "entrega_id":toma.entrega_id, "toma_id":toma.operacion_id, "inicio_unix_ms":trazas::ahora_ms(),
    }));
    let entrega = toma.entrega_id.clone();
    let preparado = app.consultar(move |db| preparar_contexto(db,&entrega)).await;
    let (contexto, aplicables) = match preparado {
        Ok(preparado) => preparado,
        Err(error) => {
            reprogramar(app, toma, "contexto").await?;
            return Err(error);
        }
    };
    if !aplicables.is_empty() && !marcar_despacho(app, toma.clone()).await? {
        return Ok(false);
    }
    let (resultado, perdida) = con_renovacion(app,&toma,inferir(supervisor,&toma,contexto,aplicables)).await;
    match resultado {
        Err(error) if error.is::<FinFisicoIncierto>() => {
            app.consultar_reservada(move |db| {
                db.execute(
                    "UPDATE trabajos_evaluacion SET ultimo_error='ejecucion_incierta'
                     WHERE entrega_id=?1 AND toma_id=?2 AND estado='en_curso'",
                    params![toma.entrega_id,toma.operacion_id],
                )?;
                Ok(())
            }).await?;
            Ok(false)
        }
        _ if perdida => {
            app.consultar_reservada(move |db| {
                dejar_en_revision(db, &toma)?;
                Ok(())
            }).await?;
            Ok(false)
        }
        Ok((borrador, detalle)) => {
            let observacion = trazas::observacion();
            app.consultar_reservada(move |db| guardar(db, toma, borrador, detalle, observacion.as_ref())).await
        }
        Err(_) => {
            trazas::registro(&format!("SIRCLE_EVALUACION_FALLO {} · inferencia o validación", toma.operacion_id));
            reprogramar(app, toma, "inferencia_o_validacion").await?;
            Ok(false)
        }
    }
}

async fn marcar_despacho(app: &Estado, toma: Toma) -> Result<bool, ErrorApi> {
    app.consultar_reservada(move |db| Ok(db.execute(
        "UPDATE trabajos_evaluacion SET ultimo_error='despacho_en_curso'
         WHERE entrega_id=?1 AND toma_id=?2 AND estado='en_curso' AND vence>unixepoch()",
        params![toma.entrega_id,toma.operacion_id],
    )? == 1)).await
}

fn dejar_en_revision(db: &Connection, toma: &Toma) -> rusqlite::Result<()> {
    db.execute(
        "UPDATE trabajos_evaluacion
         SET estado='pendiente',toma_id=NULL,vence=NULL,reintentar_desde=0,ultimo_error='toma_perdida'
         WHERE entrega_id=?1 AND toma_id=?2 AND estado='en_curso'",
        params![toma.entrega_id,toma.operacion_id],
    )?;
    Ok(())
}

async fn con_renovacion<T>(
    app: &Estado, toma: &Toma, intercambio: impl Future<Output=T>,
) -> (T,bool) {
    tokio::pin!(intercambio);
    let mut reloj = tokio::time::interval_at(
        tokio::time::Instant::now() + INTERVALO_RENOVACION, INTERVALO_RENOVACION,
    );
    reloj.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut perdida = false;
    loop {
        tokio::select! {
            resultado = &mut intercambio => return (resultado, perdida),
            _ = reloj.tick(), if !perdida => {
                let actual = toma.clone();
                let renovada = app.consultar_reservada(move |db| Ok(db.execute(
                    "UPDATE trabajos_evaluacion SET vence=unixepoch()+?1
                     WHERE entrega_id=?2 AND toma_id=?3 AND estado='en_curso' AND vence>unixepoch()",
                    params![VIGENCIA_TOMA,actual.entrega_id,actual.operacion_id],
                )? == 1)).await;
                perdida = !matches!(renovada, Ok(true));
            }
        }
    }
}

fn tomar(db: &mut Connection) -> Result<Option<Toma>, ErrorApi> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let toma = tx.query_row(
        "UPDATE trabajos_evaluacion SET estado='en_curso',toma_id=lower(hex(randomblob(16))),vence=unixepoch()+?1
         WHERE entrega_id=(
           SELECT entrega_id FROM trabajos_evaluacion
           WHERE ((estado='pendiente' AND reintentar_desde<=unixepoch()) OR (estado='en_curso' AND vence<=unixepoch()))
             AND ultimo_error IS NOT 'toma_perdida'
             AND NOT EXISTS(SELECT 1 FROM trabajos_evaluacion WHERE estado='en_curso'
                 AND (vence>unixepoch() OR ultimo_error IN ('ejecucion_incierta','despacho_en_curso')))
           ORDER BY creado_en,entrega_id LIMIT 1
         ) RETURNING entrega_id,toma_id",
        [VIGENCIA_TOMA], |fila| Ok(Toma { entrega_id: fila.get(0)?, operacion_id: fila.get(1)? }),
    ).optional()?;
    tx.commit()?;
    Ok(toma)
}

async fn reprogramar(app: &Estado, toma: Toma, motivo: &'static str) -> Result<(), ErrorApi> {
    app.consultar_reservada(move |db| {
        db.execute(
            "UPDATE trabajos_evaluacion SET estado='pendiente',toma_id=NULL,vence=NULL,reintentar_desde=unixepoch()+15,ultimo_error=?1
             WHERE entrega_id=?2 AND toma_id=?3 AND estado='en_curso'",
            params![motivo, toma.entrega_id, toma.operacion_id],
        )?;
        Ok(())
    }).await
}

async fn inferir(supervisor: &Supervisor, toma: &Toma, contexto: Contexto, aplicables: Vec<String>) -> Result<(Borrador, Value)> {
    let cabecera = cabecera_evaluacion(toma,&contexto);
    let (propuesta, invocacion) = if aplicables.is_empty() {
        (Propuesta { observaciones: Vec::new() }, Value::Null)
    } else {
        let peticion = Peticion::Evaluar(Solicitud {
            cabecera:cabecera.clone(),contenido:contenido_evaluacion(&contexto,&aplicables),
        });
        let enviado = supervisor.enviar(perfil::AGENTE, peticion).await.context(FinFisicoIncierto)?;
        let respuesta = match enviado {
            Acuse::Evaluacion(respuesta) => respuesta,
            Acuse::Error { mensaje } => return Err(anyhow!(mensaje)),
            Acuse::FinIncierto => return Err(FinFisicoIncierto.into()),
            _ => return Err(anyhow!("Acuse de evaluación inesperado")),
        };
        interpretar_evaluacion(toma,&cabecera,respuesta)?
    };
    aplicar_evaluacion(&contexto,&aplicables,&cabecera,propuesta,invocacion)
}

fn preparar_contexto(db: &mut Connection, entrega: &str) -> Result<(Contexto,Vec<String>),ErrorApi> {
    let tx = db.transaction()?;
    let contexto = evidencia::construir(&tx,entrega).map_err(ErrorApi::interno)?
        .ok_or_else(|| ErrorApi::interno("No se recuperó la entrega confirmada"))?;
    let aplicables = criterios::aplicables(&tx,&contexto).map_err(ErrorApi::interno)?;
    Ok((contexto,aplicables))
}

fn cabecera_evaluacion(toma: &Toma, contexto: &Contexto) -> Cabecera {
    let entrega=&contexto.entrada.entrega;
    Cabecera {
        operacion_id:toma.operacion_id.clone(),intento_id:entrega.intento_id.clone(),agente:perfil::AGENTE,
        caso:entrega.caso.clone(),version:entrega.version_caso.clone(),fase:"entregado".into(),hablante:"Evaluador".into(),
    }
}

fn contenido_evaluacion(ctx: &Contexto, aplicables: &[String]) -> Evaluar {
    Evaluar {
        entrada:ctx.entrada.clone(),aplicables:aplicables.to_vec(),
        fuentes_permitidas:ctx.rubrica.criterios.iter().map(|c| (c.id.clone(),c.evidencias.clone())).collect(),
        posiciones:ctx.rubrica.criterios.iter().filter_map(|c| c.hipotesis_posicion.map(|n| (c.id.clone(),n))).collect(),
    }
}

fn interpretar_evaluacion(
    toma: &Toma, cabecera: &Cabecera,
    respuesta: mensajes::Respuesta<crate::modules::entrevista::ollama::Invocacion<Propuesta>>,
) -> Result<(Propuesta,Value)> {
    let r = &respuesta.resultado;
    ensure!(mensajes::discrepancia(cabecera,&respuesta.cabecera).is_none()
        && respuesta.tipo == TipoResultado::Evaluacion && r.operacion_id == toma.operacion_id
        && r.modelo == MODELO && r.digest == DIGEST_MODELO, FinFisicoIncierto);
    r.observar();
    trazas::evento("SIRCLE_INFERENCIA_EVALUACION",&json!({
        "entrega_id":toma.entrega_id,"operacion_id":r.operacion_id,
        "inicio_unix_ms":r.inicio_unix_ms,"fin_unix_ms":r.fin_unix_ms,
    }));
    let invocacion = serde_json::to_value(r)?;
    Ok((respuesta.resultado.seleccion,invocacion))
}

fn aplicar_evaluacion(
    contexto: &Contexto, aplicables: &[String], cabecera: &Cabecera, propuesta: Propuesta, invocacion: Value,
) -> Result<(Borrador, Value)> {
    let entrada = &contexto.entrada;
    let borrador = criterios::aplicar(contexto,aplicables,propuesta)?;
    let detalle = json!({
        "entrega":entrada.entrega,"rubrica":entrada.rubrica,"mensaje":cabecera,
        "aplicables":aplicables,"entrada":entrada,"invocacion":invocacion,
        "acuses_sin_evento":contexto.acuses_sin_evento,
    });
    Ok((borrador, detalle))
}

fn guardar(db: &mut Connection, toma: Toma, borrador: Borrador, mut detalle: Value, observacion: Option<&trazas::Observacion>) -> Result<bool, ErrorApi> {
    let tx = crate::sqlite::escritura(db, observacion)?;
    let filas = tx.execute(
        "UPDATE trabajos_evaluacion SET estado='terminado',toma_id=NULL,vence=NULL,reintentar_desde=0,ultimo_error=NULL
         WHERE entrega_id=?1 AND toma_id=?2 AND estado='en_curso' AND vence>unixepoch()",
        params![toma.entrega_id, toma.operacion_id],
    )?;
    if filas == 0 {
        dejar_en_revision(&tx, &toma)?;
        crate::sqlite::commit(tx, observacion)?;
        if let Some(observacion) = observacion {
            observacion.registrar("descarte_evaluacion", json!({"entrega":toma.entrega_id, "operacion":toma.operacion_id}));
        }
        trazas::evento("SIRCLE_EVALUACION_DESCARTADA", &json!({
            "entrega_id":toma.entrega_id,"toma_id":toma.operacion_id,"motivo":"toma_vencida_o_reemplazada",
        }));
        return Ok(false);
    }
    let datos = serde_json::to_value(&borrador).map_err(ErrorApi::interno)?;
    let (id, momento): (String, String) = tx.query_row(
        "INSERT INTO evaluaciones (id,entrega_id,operacion_id,borrador,momento)
         VALUES (lower(hex(randomblob(16))),?1,?2,?3,strftime('%Y-%m-%dT%H:%M:%fZ','now')) RETURNING id,momento",
        params![toma.entrega_id, toma.operacion_id, datos.to_string()], |fila| Ok((fila.get(0)?, fila.get(1)?)),
    )?;
    revisiones::registrar_base(&tx, &id, borrador, momento).map_err(ErrorApi::interno)?;
    detalle["evaluacion_id"] = json!(id);
    detalle["borrador_guardado"] = datos;
    trazas::guardar_evaluacion(&tx, &id, &toma.operacion_id, &detalle)?;
    tx.execute(
        "UPDATE ejecuciones SET estado='confirmada',fin_ms=max(llegada_ms,?1)
         WHERE toma_id=?2 AND entrega_id=?3 AND clase='evaluacion' AND estado IN ('pendiente','enviando')",
        params![trazas::ahora_ms(),toma.operacion_id,toma.entrega_id],
    )?;
    crate::sqlite::commit(tx, observacion)?;
    if let Some(observacion) = observacion {
        observacion.registrar("commit_evaluacion", json!({
            "entrega":toma.entrega_id, "operacion":toma.operacion_id, "evaluacion":id,
        }));
    }
    trazas::evento("SIRCLE_EVALUACION_CONFIRMADA", &json!({"entrega_id":toma.entrega_id,"toma_id":toma.operacion_id,"evaluacion_id":id}));
    Ok(true)
}

#[derive(Serialize)]
pub struct Evaluacion {
    evaluacion_id: String,
    intento_id: String,
    entrega_id: String,
    operacion_id: String,
    rubrica_id: i64,
    version_rubrica: String,
    rubrica_sha256: String,
    borrador: Borrador,
    revision_actual: revisiones::Revision,
    evidencias: Vec<Evidencia>,
    publicacion: Option<publicacion::Publicacion>,
}

pub async fn leer(
    State(app): State<Estado>, Path(id): Path<String>, cabeceras: HeaderMap,
) -> Result<Json<Evaluacion>, ErrorApi> {
    app.consultar(move |db| {
        let tx = db.transaction()?;
        autorizar(&tx, &id, &cabeceras)?;
        let (intento_id, entrega_id, operacion_id, rubrica_id, version_rubrica, rubrica_sha256, borrador):
            (String, String, String, i64, String, String, String) = tx.query_row(
            "SELECT e.intento_id,v.entrega_id,v.operacion_id,e.rubrica_id,e.version_rubrica,e.rubrica_sha256,v.borrador
             FROM evaluaciones v JOIN entregas e ON e.id=v.entrega_id WHERE v.id=?1",
            [&id], |fila| Ok((fila.get(0)?,fila.get(1)?,fila.get(2)?,fila.get(3)?,fila.get(4)?,fila.get(5)?,fila.get(6)?)),
        )?;
        let revision_actual = revisiones::ultima(&tx, &id)?;
        let publicacion = publicacion::ultima(&tx, &id)?;
        let contexto = evidencia::construir(&tx, &entrega_id).map_err(ErrorApi::interno)?
            .ok_or_else(|| ErrorApi::interno("Falta la entrega de la evaluación"))?;
        Ok(Json(Evaluacion { evaluacion_id: id, intento_id, entrega_id, operacion_id, rubrica_id, version_rubrica,
            rubrica_sha256, borrador: serde_json::from_str(&borrador).map_err(ErrorApi::interno)?,
            revision_actual, evidencias: contexto.entrada.evidencias, publicacion }))
    }).await
}

pub async fn leer_traza(
    State(app): State<Estado>, Path(id): Path<String>, cabeceras: HeaderMap,
) -> Result<Json<Value>, ErrorApi> {
    app.consultar(move |db| {
        let tx = db.transaction()?;
        autorizar(&tx, &id, &cabeceras)?;
        let detalle: String = tx.query_row("SELECT detalle FROM trazas_evaluacion WHERE evaluacion_id=?1", [&id], |fila| fila.get(0))?;
        Ok(Json(serde_json::from_str(&detalle).map_err(ErrorApi::interno)?))
    }).await
}

pub(crate) fn autorizar(db: &Connection, id: &str, cabeceras: &HeaderMap) -> Result<Identidad, ErrorApi> {
    let id: String = db.query_row(
        "SELECT e.intento_id FROM evaluaciones v JOIN entregas e ON e.id=v.entrega_id WHERE v.id=?1",
        [id], |fila| fila.get(0),
    ).optional()?.ok_or_else(|| ErrorApi::nuevo(StatusCode::FORBIDDEN, "La evaluación está reservada al docente responsable."))?;
    autorizacion::docente_del_intento(db, cabeceras, &id)
}
