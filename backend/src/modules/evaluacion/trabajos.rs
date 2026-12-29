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
    app::{errores::ErrorApi, estado::Estado, planificacion::{LlegadaIa,Permiso,Planificador}},
    modules::acceso::sesiones::Identidad,
    modules::entrevista::ollama::{DIGEST_MODELO, FinFisicoIncierto, MODELO},
    shared::{autorizacion, operaciones::Operacion, trazas},
};

use super::{criterios, evidencia::{self, Contexto}, publicacion, revisiones};

const VIGENCIA_TOMA: i64 = 30;
const INTERVALO_RENOVACION: Duration = Duration::from_secs(10);

#[derive(Debug)]
struct ReintentoSeguro;

#[derive(Debug)]
struct DespachoCancelado;

impl std::fmt::Display for DespachoCancelado {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("El backend canceló la autorización de evaluación antes de enviarla.")
    }
}

impl std::error::Error for DespachoCancelado {}

impl std::fmt::Display for ReintentoSeguro {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("El canal acreditó que la evaluación no se envió al motor.")
    }
}

impl std::error::Error for ReintentoSeguro {}

#[derive(Clone)]
struct Toma {
    entrega_id: String,
    operacion_id: String,
}

struct Cabeza {
    entrega_id: String,
    intento_id: String,
    revision: i64,
    llegada_ms: u64,
    llegada_verificada: bool,
    secuencia: i64,
    ciclo: i64,
}

pub(super) fn motor_evaluacion(planificador: &Planificador) -> bool {
    planificador.disponible_para_reactivar()
}

pub(super) fn abrir_ciclo(db: &Connection, entrega: &str, ciclo: i64, ahora: u64, operativo: bool) -> Result<i64,ErrorApi> {
    db.query_row(
        "UPDATE trabajos_evaluacion SET ciclo=ciclo+1,inicio_ciclo_ms=?3,intentos=0,manual=0,reintentar_desde=0,ultimo_error=NULL
         WHERE entrega_id=?1 AND ciclo=?2 AND manual=1 AND estado='pendiente' AND toma_id IS NULL
           AND ?4 AND ?3>=inicio_ciclo_ms
           AND NOT EXISTS(SELECT 1 FROM evaluaciones WHERE entrega_id=?1)
           AND NOT EXISTS(SELECT 1 FROM ejecuciones WHERE entrega_id=?1 AND estado IN ('pendiente','autorizada','enviando','incierta'))
         RETURNING ciclo",
        params![entrega,ciclo,ahora,operativo],|r| r.get(0),
    ).optional()?.ok_or_else(|| ErrorApi::nuevo(StatusCode::CONFLICT,"El ciclo no permite recuperar la evaluación o el motor sigue indisponible."))
}

async fn procesar_controlada(app: &Estado, supervisor: &Supervisor) -> Result<bool, ErrorApi> {
    if !app.planificador.control_disponible(perfil::AGENTE) {
        return Ok(false);
    }
    let intento_ensayo = app.planificador.intento_evaluacion_ensayo();
    let cabeza = app.consultar(move |db| Ok(db.query_row(
        "SELECT l.id,l.intento_id,l.revision,w.llegada_ms,w.llegada_verificada,w.secuencia,w.ciclo
         FROM trabajos_evaluacion w JOIN entregas l ON l.id=w.entrega_id
         WHERE w.estado='pendiente' AND w.manual=0 AND w.intentos<3 AND w.reintentar_desde<=unixepoch()
           AND w.ultimo_error IS NOT 'toma_perdida'
           AND (?1 IS NULL OR l.intento_id=?1)
           AND NOT EXISTS(SELECT 1 FROM evaluaciones v WHERE v.entrega_id=l.id)
         ORDER BY w.llegada_ms,w.secuencia LIMIT 1", [intento_ensayo],
        |r| Ok(Cabeza { entrega_id:r.get(0)?,intento_id:r.get(1)?,revision:r.get(2)?,
            llegada_ms:r.get(3)?,llegada_verificada:r.get(4)?,secuencia:r.get(5)?,ciclo:r.get(6)? }),
    ).optional()?)).await?;
    let Some(cabeza) = cabeza else { return Ok(false) };
    let Some(secuencia) = app.siguiente_secuencia()? else { return Ok(false) };
    let ahora = Instant::now();
    let edad = trazas::ahora_ms().checked_sub(cabeza.llegada_ms);
    let vence = if !cabeza.llegada_verificada || edad.is_none_or(|edad| edad>=240_000) {
        ahora
    } else {
        ahora+Duration::from_millis(240_000-edad.unwrap_or(240_000))
    };
    let id = nonce().map_err(ErrorApi::interno)?;
    let llegada = LlegadaIa {
        secuencia:cabeza.secuencia,agente:perfil::AGENTE,intento_id:cabeza.intento_id.clone(),ejecucion_id:id.clone(),
        recibido:ahora,vence,coste:Duration::ZERO,
    };
    let toma = Arc::new(Toma { entrega_id:cabeza.entrega_id.clone(),operacion_id:nonce().map_err(ErrorApi::interno)? });
    let observacion = app.observador.as_ref().map(|observador| observador.peticion());
    if let Some(observacion) = &observacion {
        observacion.registrar("seleccion_evaluacion", json!({"entrega":toma.entrega_id,"operacion":toma.operacion_id}));
    }
    trazas::observar(observacion, async move {
        let Ok(permiso) = app.planificador.solicitar(llegada).await else { return Ok(false) };
        let resultado = ejecutar_controlada(app,supervisor,&permiso,&toma,cabeza,secuencia).await;
        let incierta = resultado.as_ref().err().is_some_and(|error| error.is::<FinFisicoIncierto>());
        let reintentar = resultado.as_ref().err().is_some_and(|error| error.is::<ReintentoSeguro>());
        let cancelado = resultado.as_ref().err().is_some_and(|error| error.is::<DespachoCancelado>());
        let fallo = resultado.is_err();
        let conciliacion = toma.clone();
        let observacion = trazas::observacion();
        let persistido = app.consultar_reservada(move |db| {
            let tx = crate::sqlite::escritura(db, observacion.as_ref())?;
            Operacion::resolver_reserva_en(&tx, &conciliacion.operacion_id, !incierta, false)?;
            if incierta {
                tx.execute(
                        "UPDATE trabajos_evaluacion SET ultimo_error='ejecucion_incierta'
                         WHERE entrega_id=?1 AND toma_id=?2 AND estado='en_curso'",
                        params![conciliacion.entrega_id,conciliacion.operacion_id],
                )?;
            } else if reintentar {
                reintento_seguro(&tx, &conciliacion)?;
            } else if cancelado {
                tx.execute(
                    "UPDATE trabajos_evaluacion
                     SET estado='pendiente',toma_id=NULL,vence=NULL,reintentar_desde=unixepoch()+1,
                         intentos=intentos-EXISTS(SELECT 1 FROM ejecuciones WHERE toma_id=?2 AND generacion_canal IS NOT NULL),
                         ultimo_error=NULL
                     WHERE entrega_id=?1 AND toma_id=?2 AND estado='en_curso'",
                    params![conciliacion.entrega_id, conciliacion.operacion_id],
                )?;
            } else if fallo {
                pasar_a_manual(&tx, &conciliacion, "revision_tecnica")?;
            }
            crate::sqlite::commit(tx, observacion.as_ref())?;
            Ok(())
        }).await;
        if persistido.is_ok() && !incierta {
            app.planificador.fin_acreditado(permiso).map_err(|_| ErrorApi::interno("No se pudo liberar el planificador."))?;
        } else {
            app.planificador.inmovilizar();
        }
        persistido?;
        Ok(resultado.unwrap_or(false))
    }).await
}

async fn ejecutar_controlada(
    app: &Estado, supervisor: &Supervisor, permiso: &Permiso, toma: &Arc<Toma>,
    cabeza: Cabeza, secuencia: i64,
) -> Result<bool> {
    let previa = toma.clone();
    let ejecucion = permiso.ejecucion_id().to_owned();
    let revision = cabeza.revision;
    let observacion = trazas::observacion();
    let tomada = app.consultar_reservada(move |db| {
        let tx = crate::sqlite::escritura(db, observacion.as_ref())?;
        let filas = tx.execute(
            "UPDATE trabajos_evaluacion SET estado='en_curso',toma_id=?1,vence=unixepoch()+?2,ultimo_error=NULL
             WHERE entrega_id=?3 AND estado='pendiente' AND manual=0 AND intentos<3 AND reintentar_desde<=unixepoch()
               AND ciclo=?4 AND secuencia=?5 AND ultimo_error IS NOT 'toma_perdida'
               AND ((ciclo=0 AND ?6-llegada_ms<480000) OR (ciclo>0 AND ?6-inicio_ciclo_ms<240000))
               AND NOT EXISTS(SELECT 1 FROM evaluaciones WHERE entrega_id=?3)",
            params![previa.operacion_id,VIGENCIA_TOMA,previa.entrega_id,cabeza.ciclo,cabeza.secuencia,trazas::ahora_ms()],
        )?;
        if filas!=1 { return Ok(false); }
        tx.execute(
            "INSERT INTO ejecuciones (id,operacion_id,toma_id,intento_id,entrega_id,revision,agente,clase,
                 secuencia,llegada_ms,limite_ms,estado,ruta)
             VALUES (?1,?2,?2,?3,?4,?5,'evaluador','evaluacion',?6,?7,?7+240000,'pendiente','evaluacion')",
            params![ejecucion,previa.operacion_id,cabeza.intento_id,previa.entrega_id,revision,
                secuencia,cabeza.llegada_ms],
        )?;
        crate::sqlite::commit(tx, observacion.as_ref())?;
        Ok(true)
    }).await.map_err(|error| anyhow!(error.mensaje))?;
    if !tomada { return Ok(false); }
    if let Some(observacion) = trazas::observacion() {
        observacion.registrar("toma_evaluacion", json!({"entrega":toma.entrega_id,"operacion":toma.operacion_id}));
    }
    let propia = toma.clone();
    let (contexto,aplicables) = app.consultar(move |db| {
        preparar_contexto_vigente(db, &propia, revision)
    }).await.map_err(|error| anyhow!(error.mensaje))?;
    let cabecera = cabecera_evaluacion(toma,&contexto);
    let (propuesta,invocacion) = if aplicables.is_empty() {
        (Propuesta { observaciones:Vec::new() },Value::Null)
    } else {
        let contenido = contenido_evaluacion(&contexto,&aplicables);
        let huella = huella_solicitud(&contenido)?;
        let control = app.planificador.consumir_control(permiso,&huella,||crate::agentes::evaluador::inferencia::solicitud(&contenido))
            .map_err(|causa| anyhow!("No hay presupuesto acreditado para la evaluación: {causa:?}"))?;
        let para_envio = toma.clone();
        let generacion_motor = control.generacion_motor;
        let envio = supervisor.enviar_autorizado(
            permiso,toma.operacion_id.clone(),revision,
            Peticion::Evaluar(Solicitud { cabecera:cabecera.clone(),contenido }),
            |correlacion| async move {
                if !app.planificador.autorizar_canal(permiso) || !app.generacion_vigente(generacion_motor).await { return false; }
                let observacion = trazas::observacion();
                let registrada=app.consultar_reservada(move |db| {
                    let tx = crate::sqlite::escritura(db, observacion.as_ref())?;
                    if !mandato_vigente(&tx, &para_envio, revision)? {
                        return Ok(false);
                    }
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
                    if actualizadas!=1 { return Ok(false); }
                    let contada=tx.execute(
                        "UPDATE trabajos_evaluacion SET intentos=intentos+1,ultimo_error='despacho_en_curso'
                         WHERE entrega_id=?1 AND toma_id=?2 AND estado='en_curso' AND intentos<3 AND vence>unixepoch()",
                        params![para_envio.entrega_id,para_envio.operacion_id],
                    )?;
                    if contada!=1 { return Ok(false); }
                    crate::sqlite::commit(tx, observacion.as_ref())?;
                    Ok(true)
                }).await.unwrap_or(false);
                registrada && app.planificador.autorizar_canal(permiso)
            },
        );
        let (salida,perdida) = con_renovacion(app,toma,envio).await;
        if matches!(&salida,Desenlace::Incierto) { return Err(FinFisicoIncierto.into()); }
        if perdida {
            let toma = toma.clone();
            app.consultar_reservada(move |db| Ok(dejar_en_revision(db,&toma)?)).await
                .map_err(|error| anyhow!(error.mensaje))?;
            return Ok(false);
        }
        let respuesta = match salida {
            Desenlace::Fin(Acuse::Evaluacion(respuesta)) => respuesta,
            Desenlace::Fin(Acuse::Error { mensaje }) if mensaje=="motor_no_verificado" => {
                app.planificador.suspender();
                return Err(anyhow!("La huella del motor dejó de estar verificada."));
            }
            Desenlace::SinEnvio => return Err(ReintentoSeguro.into()),
            Desenlace::Cancelado => return Err(DespachoCancelado.into()),
            Desenlace::Incierto => return Err(FinFisicoIncierto.into()),
            _ => return Err(anyhow!("No se obtuvo respuesta válida del Evaluador.")),
        };
        if !app.generacion_vigente(generacion_motor).await {
            app.planificador.suspender();
            return Err(anyhow!("El motor cambió de generación durante la evaluación."));
        }
        if respuesta.resultado.cotejar_despacho(&control).is_err() {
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
    if app.trabajadores.as_ref().is_some_and(Supervisor::es_controlado) {
        tokio::join!(procesar_cola(&app), vigilar_plazos(&app));
    } else {
        procesar_cola(&app).await;
    }
}

async fn procesar_cola(app: &Estado) {
    loop {
        if let Err(error) = procesar_siguiente(app).await {
            trazas::registro(&format!("Error en la cola de evaluación: {}", error.mensaje));
        }
        app.planificador.esperar_trabajo().await;
    }
}

async fn vigilar_plazos(app: &Estado) {
    loop {
        tokio::time::sleep(Duration::from_secs(1)).await;
        let operativo = motor_evaluacion(&app.planificador);
        if let Err(error) = app.consultar(move |db| gestionar_plazos(db,trazas::ahora_ms(),operativo)).await {
            trazas::registro(&format!("No se pudieron vigilar los plazos del Evaluador: {}",error.mensaje));
        }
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
    pasar_a_manual(db,toma,"toma_perdida")
}

fn pasar_a_manual(db: &Connection, toma: &Toma, causa: &'static str) -> rusqlite::Result<()> {
    db.execute(
        "UPDATE trabajos_evaluacion
         SET estado='pendiente',toma_id=NULL,vence=NULL,reintentar_desde=0,manual=1,ultimo_error=?3
         WHERE entrega_id=?1 AND toma_id=?2 AND estado='en_curso' AND ultimo_error IS NOT 'ejecucion_incierta'",
        params![toma.entrega_id,toma.operacion_id,causa],
    )?;
    Ok(())
}

fn reintento_seguro(db: &Connection, toma: &Toma) -> rusqlite::Result<()> {
    db.execute(
        "WITH intento AS MATERIALIZED (
             SELECT intentos+NOT EXISTS (SELECT 1 FROM ejecuciones WHERE toma_id=?2 AND generacion_canal IS NOT NULL) AS total
             FROM trabajos_evaluacion WHERE entrega_id=?1 AND toma_id=?2
         )
         UPDATE trabajos_evaluacion
         SET estado='pendiente',toma_id=NULL,vence=NULL,intentos=(SELECT total FROM intento),
             manual=(SELECT total>=3 FROM intento),
             reintentar_desde=CASE (SELECT total FROM intento) WHEN 1 THEN unixepoch()+15 WHEN 2 THEN unixepoch()+30 ELSE 0 END,
             ultimo_error=CASE WHEN (SELECT total>=3 FROM intento) THEN 'reintentos_agotados' ELSE 'envio_no_realizado' END
         WHERE entrega_id=?1 AND toma_id=?2 AND estado='en_curso' AND ultimo_error IS NOT 'ejecucion_incierta'",
        params![toma.entrega_id,toma.operacion_id],
    )?;
    Ok(())
}

fn gestionar_plazos(db: &mut Connection, ahora:u64, operativo:bool) -> Result<(),ErrorApi> {
    let candidatos = {
        let mut consulta=db.prepare_cached(
            "SELECT w.entrega_id,w.ciclo FROM trabajos_evaluacion w
             WHERE w.estado!='terminado' AND (w.manual=0 OR w.aviso_tardio_ms IS NULL) AND (
                (w.aviso_tardio_ms IS NULL AND ?1-w.llegada_ms>=240000)
                OR (w.estado='pendiente' AND w.manual=0 AND (
                    (?1-w.llegada_ms>=240000 AND NOT ?2)
                    OR (w.ciclo=0 AND ?1-w.llegada_ms>=480000)
                    OR (w.ciclo>0 AND ?1-w.inicio_ciclo_ms>=240000)
                ) AND NOT EXISTS (SELECT 1 FROM ejecuciones e WHERE e.entrega_id=w.entrega_id
                    AND e.estado IN ('pendiente','enviando','autorizada','incierta')))
             ) ORDER BY w.llegada_ms,w.secuencia LIMIT 64",
        )?;
        consulta.query_map(params![ahora,operativo],|r| Ok((r.get::<_,String>(0)?,r.get::<_,i64>(1)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?
    };
    if candidatos.is_empty() { return Ok(()); }
    let tx=db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    for (entrega,ciclo) in candidatos {
        tx.execute(
            "UPDATE trabajos_evaluacion SET aviso_tardio_ms=?1
             WHERE entrega_id=?2 AND estado!='terminado' AND aviso_tardio_ms IS NULL AND ?1-llegada_ms>=240000",
            params![ahora,entrega],
        )?;
        tx.execute(
            "UPDATE trabajos_evaluacion SET manual=1,reintentar_desde=0,
                 ultimo_error=CASE WHEN ?4 THEN 'plazo_de_espera' ELSE 'motor_indisponible' END
             WHERE entrega_id=?2 AND ciclo=?3 AND estado='pendiente' AND manual=0 AND (
                 (?1-llegada_ms>=240000 AND NOT ?4) OR (ciclo=0 AND ?1-llegada_ms>=480000)
                 OR (ciclo>0 AND ?1-inicio_ciclo_ms>=240000)
             ) AND NOT EXISTS (SELECT 1 FROM ejecuciones e WHERE e.entrega_id=?2
                 AND e.estado IN ('pendiente','enviando','autorizada','incierta'))",
            params![ahora,entrega,ciclo,operativo],
        )?;
    }
    tx.commit()?;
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
           WHERE manual=0
             AND ((estado='pendiente' AND reintentar_desde<=unixepoch()) OR (estado='en_curso' AND vence<=unixepoch()))
             AND ultimo_error IS NOT 'toma_perdida'
             AND NOT EXISTS(SELECT 1 FROM trabajos_evaluacion WHERE estado='en_curso'
                 AND (vence>unixepoch() OR ultimo_error IN ('ejecucion_incierta','despacho_en_curso')))
           ORDER BY llegada_ms,secuencia LIMIT 1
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
    cargar_contexto(&tx, entrega)
}

fn preparar_contexto_vigente(db: &mut Connection, toma: &Toma, revision: i64) -> Result<(Contexto,Vec<String>),ErrorApi> {
    let tx = db.transaction()?;
    if !mandato_vigente(&tx, toma, revision)? {
        return Err(ErrorApi::nuevo(StatusCode::CONFLICT, "La toma de evaluación dejó de estar vigente."));
    }
    cargar_contexto(&tx, &toma.entrega_id)
}

fn mandato_vigente(db: &Connection, toma: &Toma, revision: i64) -> rusqlite::Result<bool> {
    db.query_row(
        "SELECT EXISTS(
            SELECT 1 FROM trabajos_evaluacion w JOIN entregas e ON e.id=w.entrega_id
            JOIN intentos i ON i.id=e.intento_id
            JOIN asignaciones a ON a.actividad_id=i.actividad_id AND a.estudiante_id=i.estudiante_id
            JOIN identidades d ON d.id=a.docente_id AND d.rol='docente'
            JOIN rubricas r ON r.id=e.rubrica_id AND r.actividad_id=i.actividad_id
                AND r.sha256=e.rubrica_sha256 AND r.version=e.version_rubrica AND r.estado='aprobada'
            WHERE w.entrega_id=?1 AND w.toma_id=?2 AND w.estado='en_curso' AND w.vence>unixepoch()
              AND e.revision=?3
        )",
        params![toma.entrega_id, toma.operacion_id, revision], |fila| fila.get(0),
    )
}

fn cargar_contexto(db: &Connection, entrega: &str) -> Result<(Contexto,Vec<String>),ErrorApi> {
    let contexto = evidencia::construir(db,entrega).map_err(ErrorApi::interno)?
        .ok_or_else(|| ErrorApi::interno("No se recuperó la entrega confirmada"))?;
    let aplicables = criterios::aplicables(db,&contexto).map_err(ErrorApi::interno)?;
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
    let aplicables = aplicables.iter().map(|id| trazas::copiar_texto("evaluacion_criterio_aplicable", id)).collect::<Vec<_>>();
    Evaluar {
        entrada:Arc::clone(&ctx.entrada),
        fuentes_permitidas:ctx.rubrica.criterios.iter()
            .map(|c| (trazas::copiar_texto("evaluacion_clave_fuentes", &c.id), c.evidencias.clone())).collect(),
        posiciones:ctx.rubrica.criterios.iter().filter_map(|c| c.hipotesis_posicion
            .map(|n| (trazas::copiar_texto("evaluacion_clave_posicion", &c.id),n))).collect(),
        hipotesis_generales:ctx.rubrica.criterios.iter().any(|c| c.hipotesis_posicion.is_none()
            && c.ambito==super::rubricas::Ambito::Hipotesis && aplicables.contains(&c.id)),
        aplicables,
    }
}

#[cfg(feature="dobles-m02")]
pub fn vector_de_doble(db:&mut Connection,entrega:&str) -> Result<Evaluar,ErrorApi> {
    let (contexto,aplicables)=preparar_contexto(db,entrega)?;
    Ok(contenido_evaluacion(&contexto,&aplicables))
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
        "UPDATE trabajos_evaluacion SET estado='terminado',toma_id=NULL,vence=NULL,reintentar_desde=0,ultimo_error=NULL,
             aviso_tardio_ms=coalesce(aviso_tardio_ms,CASE WHEN ?3-llegada_ms>240000 THEN ?3 END)
         WHERE entrega_id=?1 AND toma_id=?2 AND estado='en_curso' AND vence>unixepoch()",
        params![toma.entrega_id, toma.operacion_id,trazas::ahora_ms()],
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
            revision_actual, evidencias: Arc::unwrap_or_clone(contexto.entrada).evidencias, publicacion }))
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

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn conserva_la_entrada_arc_de_la_entrega_sin_copiarla() {
        use crate::{
            agentes::evaluador::perfil::{Entrada, Entrega, RubricaFijada},
            modules::evaluacion::rubricas::{Ambito, Criterio, Regla, Rubrica},
        };

        let entrada=Arc::new(Entrada {
            entrega:Entrega { id:"entrega".into(),intento_id:"intento".into(),revision:1,
                caso:"P01".into(),version_caso:"v1".into(),confirmada:true },
            rubrica:RubricaFijada { id:"rubrica".into(),version:"1".into(),sha256:"a".repeat(64),
                nivel:perfil::NIVEL.into(),criterios:vec![] },
            evidencias:vec![],hipotesis:vec![],
        });
        let rubrica=Rubrica { codigo:"ensayo".into(),version:"1".into(),actividad:"actividad".into(),
            caso:"P01".into(),nivel:perfil::NIVEL.into(),criterios:vec![Criterio {
                id:"valoracion".into(),ambito:Ambito::Valoracion,peso:100,
                evidencias:vec![perfil::TipoEvidencia::Medicion],expectativa:"Medir".into(),hipotesis_posicion:None,
            }],regla:Regla::SumaPonderadaNormalizada };
        let contexto=Contexto { entrada:Arc::clone(&entrada),rubrica,acuses_sin_evento:vec![] };

        let evaluacion=contenido_evaluacion(&contexto,&["valoracion".into()]);

        assert!(Arc::ptr_eq(&entrada,&contexto.entrada));
        assert!(Arc::ptr_eq(&entrada,&evaluacion.entrada),
            "la ruta de compactación comparte el Arc de la entrada, sin clonar profundamente la entrega");
        assert_eq!(Arc::strong_count(&entrada),3,"solo existen las referencias del fixture, contexto y solicitud");
    }

    fn esquema() -> Connection {
        let db=Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE identidades(id TEXT PRIMARY KEY);
             CREATE TABLE trabajos_evaluacion(entrega_id TEXT PRIMARY KEY,estado TEXT,creado_en TEXT,
                 toma_id TEXT,vence INTEGER,ultimo_error TEXT,reintentar_desde INTEGER DEFAULT 0);
             CREATE TABLE ejecuciones(entrega_id TEXT,toma_id TEXT,estado TEXT,generacion_canal TEXT);
             CREATE TABLE evaluaciones(entrega_id TEXT PRIMARY KEY);
             CREATE VIEW evidencias_registradas AS SELECT 1 AS legado;",
        ).unwrap();
        db.execute_batch(include_str!("../../../migrations/0022_evaluacion.sql")).unwrap();
        db
    }

    #[test]
    fn las_esperas_consumen_solo_dos_reintentos_y_no_reabren_incertidumbre() {
        let db=esquema();
        let toma=Toma { entrega_id:"uno".into(),operacion_id:"toma".into() };
        db.execute("INSERT INTO trabajos_evaluacion(entrega_id,estado) VALUES('uno','pendiente')",[]).unwrap();
        for (n,espera) in [(1,15_i64),(2,30),(3,0)] {
            db.execute("UPDATE trabajos_evaluacion SET manual=0,estado='en_curso',toma_id='toma',vence=unixepoch()+30",[]).unwrap();
            reintento_seguro(&db,&toma).unwrap();
            let (intentos,restante,manual,estado)=db.query_row(
                "SELECT intentos,max(0,reintentar_desde-unixepoch()),manual,estado FROM trabajos_evaluacion",[],
                |r| Ok((r.get::<_,i64>(0)?,r.get::<_,i64>(1)?,r.get::<_,bool>(2)?,r.get::<_,String>(3)?)),
            ).unwrap();
            assert_eq!((intentos,manual,estado.as_str()),(n,n==3,"pendiente"));
            assert!((espera.saturating_sub(1)..=espera).contains(&restante));
        }
        db.execute("UPDATE trabajos_evaluacion SET manual=0,estado='en_curso',toma_id='toma',ultimo_error='ejecucion_incierta'",[]).unwrap();
        reintento_seguro(&db,&toma).unwrap();
        let estado:String=db.query_row("SELECT estado FROM trabajos_evaluacion",[],|r|r.get(0)).unwrap();
        assert_eq!(estado,"en_curso");
    }

    #[test]
    fn los_plazos_conservan_la_barrera_y_no_reinician_la_llegada() {
        let mut db=esquema();
        db.execute_batch(
            "INSERT INTO trabajos_evaluacion(entrega_id,estado,llegada_ms,inicio_ciclo_ms,secuencia) VALUES
              ('uno','pendiente',1000,1000,1),('dos','pendiente',1000,1000,2),('tres','en_curso',1000,1000,3);
             INSERT INTO ejecuciones VALUES('dos','toma2','incierta','canal'),('tres','toma3','enviando','canal');",
        ).unwrap();
        gestionar_plazos(&mut db,240_999,false).unwrap();
        assert_eq!(db.query_row("SELECT count(*) FROM trabajos_evaluacion WHERE aviso_tardio_ms IS NOT NULL",[],|r|r.get::<_,i64>(0)).unwrap(),0);
        gestionar_plazos(&mut db,241_000,true).unwrap();
        assert_eq!(db.query_row("SELECT count(*) FROM trabajos_evaluacion WHERE aviso_tardio_ms=241000 AND manual=0",[],|r|r.get::<_,i64>(0)).unwrap(),3);
        gestionar_plazos(&mut db,241_001,false).unwrap();
        assert_eq!(db.query_row("SELECT entrega_id FROM trabajos_evaluacion WHERE manual=1",[],|r|r.get::<_,String>(0)).unwrap(),"uno");
        assert!(abrir_ciclo(&db,"uno",0,250_000,false).is_err());
        assert!(abrir_ciclo(&db,"dos",0,250_000,true).is_err());
        assert_eq!(abrir_ciclo(&db,"uno",0,250_000,true).unwrap(),1);
        assert!(abrir_ciclo(&db,"uno",0,250_001,true).is_err());
        gestionar_plazos(&mut db,490_000,true).unwrap();
        let (llegada,aviso,manual)=db.query_row("SELECT llegada_ms,aviso_tardio_ms,manual FROM trabajos_evaluacion WHERE entrega_id='uno'",[],
            |r| Ok((r.get::<_,i64>(0)?,r.get::<_,i64>(1)?,r.get::<_,bool>(2)?))).unwrap();
        assert_eq!((llegada,aviso,manual),(1000,241000,true));
    }

    #[test]
    fn el_ciclo_inicial_pasa_a_manual_al_cumplir_480_segundos() {
        let mut db=esquema();
        db.execute(
            "INSERT INTO trabajos_evaluacion(entrega_id,estado,llegada_ms,inicio_ciclo_ms,secuencia,ciclo)
             VALUES('inicial','pendiente',1000,1000,1,0)",[],
        ).unwrap();

        gestionar_plazos(&mut db,480_999,true).unwrap();
        let estado:(bool,Option<String>)=db.query_row(
            "SELECT manual,ultimo_error FROM trabajos_evaluacion WHERE entrega_id='inicial'",[],
            |r|Ok((r.get(0)?,r.get(1)?)),
        ).unwrap();
        assert_eq!(estado,(false,None),"479999 ms de ciclo inicial todavía no vence");

        gestionar_plazos(&mut db,481_000,true).unwrap();
        let estado:(bool,Option<String>)=db.query_row(
            "SELECT manual,ultimo_error FROM trabajos_evaluacion WHERE entrega_id='inicial'",[],
            |r|Ok((r.get(0)?,r.get(1)?)),
        ).unwrap();
        assert_eq!(estado,(true,Some("plazo_de_espera".into())),"480000 ms exactos cierra el ciclo inicial");
    }

    #[test]
    fn el_ciclo_reactivado_pasa_a_manual_al_cumplir_240_segundos() {
        let mut db=esquema();
        db.execute(
            "INSERT INTO trabajos_evaluacion(entrega_id,estado,llegada_ms,inicio_ciclo_ms,secuencia,ciclo,aviso_tardio_ms)
             VALUES('reactivado','pendiente',1000,200000,1,1,241000)",[],
        ).unwrap();

        gestionar_plazos(&mut db,439_999,true).unwrap();
        let estado:(bool,Option<String>)=db.query_row(
            "SELECT manual,ultimo_error FROM trabajos_evaluacion WHERE entrega_id='reactivado'",[],
            |r|Ok((r.get(0)?,r.get(1)?)),
        ).unwrap();
        assert_eq!(estado,(false,None),"239999 ms del ciclo reactivado todavía no vence");

        gestionar_plazos(&mut db,440_000,true).unwrap();
        let estado:(bool,Option<String>)=db.query_row(
            "SELECT manual,ultimo_error FROM trabajos_evaluacion WHERE entrega_id='reactivado'",[],
            |r|Ok((r.get(0)?,r.get(1)?)),
        ).unwrap();
        assert_eq!(estado,(true,Some("plazo_de_espera".into())),"240000 ms exactos cierra el ciclo reactivado");
    }
}
