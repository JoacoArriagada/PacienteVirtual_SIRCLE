use std::time::Duration;

use axum::{Json, extract::{Path, State}, http::{HeaderMap, StatusCode, header}, response::{IntoResponse, Response}};
use rusqlite::{Connection, Row, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    agentes::{
        dan_sparks::{self as dan, perfil as p03},
        lr::{enrutamiento, entrevista, perfil as lr},
        mensajes::{self, Agente, Cabecera, Respuesta, Solicitud, TipoResultado},
        nannu::{self, perfil as p02},
        supervisor::{Acuse, Peticion},
    },
    app::{errores::ErrorApi, estado::Estado},
    modules::intentos::intento,
    shared::{autorizacion, contexto::{self, ContextoEntrevista}, ficha_aprobada::{self, Sugerencia}, operaciones::Operacion, trazas},
};

use super::{catalogo, hechos, intenciones::{Decision, MotivoContextual}};
use crate::{
    agentes::{autorizacion_ipc::huella_solicitud, supervisor::Desenlace},
    app::{estado::Llegada, planificacion::{LlegadaIa, Permiso, Rechazo}},
    modules::acceso::sesiones,
};
use super::ollama::Invocacion;

const INTERVALO_RESERVA: Duration = Duration::from_secs(10);
const EJECUCION_INCIERTA: &str = "ejecucion_incierta";

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Pregunta {
    texto: String,
    sugerencia_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    destinatario: Option<String>,
}

impl Pregunta {
    fn operacion<'a>(&self, identidad: &'a str, ambito: &'a str, cabeceras: &'a HeaderMap) -> Result<Operacion<'a>, ErrorApi> {
        if self.sugerencia_id.is_some() || self.destinatario.is_some() {
            Operacion::nueva(identidad, ambito, cabeceras, "POST turnos", self)
        } else {
            Operacion::nueva(identidad, ambito, cabeceras, "POST turnos", &self.texto.trim())
        }
    }
}

#[derive(Deserialize, Serialize)]
pub struct Turno {
    pub turno_id: String,
    pub intento_id: String,
    pub orden: i64,
    pub agente: String,
    pub hablante: String,
    pub pregunta: String,
    pub respuesta: String,
    pub tipo_respuesta: String,
    pub operacion_id: String,
    pub revision: i64,
}

enum Inicio {
    Reenvio(Turno),
    EnCurso(String),
    Confirmada(Turno),
    Pendiente(EntrevistaPendiente),
    Nueva(EntrevistaPreparada),
}

struct EntrevistaPendiente {
    intento: intento::Intento,
    llegada: LlegadaIa,
    toma_id: String,
    operacion_id: String,
    sesion: String,
    clave: String,
    hablante: &'static str,
    pregunta: Pregunta,
    motivo: MotivoContextual,
}

impl EntrevistaPendiente {
    fn operacion(&self) -> Result<Operacion<'_>, ErrorApi> {
        let intento = &self.intento;
        let accion = "POST turnos";
        if self.pregunta.sugerencia_id.is_some() || self.pregunta.destinatario.is_some() {
            Operacion::con_clave(&intento.estudiante_id,&intento.intento_id,&self.clave,accion,&self.pregunta)
        } else {
            Operacion::con_clave(&intento.estudiante_id,&intento.intento_id,&self.clave,accion,&self.pregunta.texto.trim())
        }
    }

    fn vigente(&self, db: &Connection) -> Result<intento::Intento, ErrorApi> {
        let identidad = sesiones::autenticar_huella(db,&self.sesion)?;
        if identidad.id != self.intento.estudiante_id || identidad.rol != "estudiante" {
            return Err(ErrorApi::nuevo(StatusCode::FORBIDDEN,"La sesión no corresponde al intento."));
        }
        if !self.operacion()?.vigente(db,&self.toma_id,self.intento.revision)? {
            return Err(ErrorApi::nuevo(StatusCode::CONFLICT,"La toma de la entrevista ya no está vigente."));
        }
        contexto_vigente(db,&self.intento)
    }
}

struct EntrevistaPreparada {
    intento: intento::Intento,
    contexto: ContextoEntrevista,
    operacion_id: String,
    toma_id: String,
    cabeceras: HeaderMap,
    pregunta: Pregunta,
    motivo_contextual: Option<MotivoContextual>,
}

pub(crate) async fn crear(
    State(app): State<Estado>,
    Path(id): Path<String>,
    cabeceras: HeaderMap,
    axum::Extension(llegada): axum::Extension<Llegada>,
    Json(pregunta): Json<Pregunta>,
) -> Result<Response, ErrorApi> {
    let limite = tokio::time::Instant::from_std(llegada.instante + Duration::from_secs(40));
    let (acotar, plazo) = tokio::sync::oneshot::channel();
    // Conserva la reserva y el acuse aunque el cliente cierre la conexión.
    let mut tarea = tokio::spawn(trazas::observar(trazas::observacion(), procesar(app,id,cabeceras,pregunta,llegada,acotar)));
    let resultado = tokio::time::timeout_at(limite, async {
        tokio::select! {
            resultado = &mut tarea => Some(resultado),
            plazo = plazo => {
                let tope = plazo.ok().map_or(limite, |instante| limite.min(instante));
                tokio::time::timeout_at(tope, &mut tarea).await.ok()
            }
        }
    }).await.ok().flatten();
    match resultado {
        Some(resultado) => resultado.map_err(ErrorApi::interno)?,
        None => Err(ErrorApi::nuevo(StatusCode::SERVICE_UNAVAILABLE,
            "La pregunta sigue sin confirmar. Consulta su estado antes de reenviarla.")
            .con_codigo(EJECUCION_INCIERTA).con_reintento(false,1)),
    }
}

async fn procesar(
    app: Estado, id: String, cabeceras: HeaderMap, pregunta: Pregunta, llegada: Llegada,
    acotar: tokio::sync::oneshot::Sender<tokio::time::Instant>,
) -> Result<Response, ErrorApi> {
    let recibido_ms = llegada.unix_ms;
    let secuencia = llegada.secuencia;
    let instante = llegada.instante;
    let hora_confiable = llegada.hora_confiable;
    let canal_controlado = app.trabajadores.as_ref().is_some_and(|s| s.es_controlado());
    let observacion = trazas::observacion();
    let inicio = app.consultar(move |db| {
        let tx = crate::sqlite::escritura(db, observacion.as_ref())?;
        let (identidad, contexto) = autorizacion::intento_propio(&tx, &cabeceras, &id)?;
        autorizacion::pre_resuelto(&contexto)?;
        let texto_inicial = pregunta.texto.trim();
        if texto_inicial.is_empty() || texto_inicial.chars().count() > 1000 {
            return Err(ErrorApi::nuevo(StatusCode::UNPROCESSABLE_ENTITY, "Escribe una pregunta de hasta 1000 caracteres."));
        }
        let operacion = pregunta.operacion(&identidad.id, &id, &cabeceras)?;
        if let Some(turno) = operacion.recuperar(&tx)? {
            return Ok(Inicio::Reenvio(turno));
        }
        let operacion_id = operacion.id();
        let Some(toma_id) = operacion.reservar(&tx, contexto.revision, recibido_ms, &cabeceras)? else {
            return Ok(Inicio::EnCurso(operacion_id));
        };
        let (agente, hablante) = destino(&contexto, pregunta.destinatario.as_deref())?;
        let mut motivo_contextual = None;
        if let Some((version, perfil)) = catalogo::perfil(&tx, &contexto, hablante)? {
            let decision = perfil.clasificar(texto_inicial);
            let resolucion = match decision {
                Decision::Rapida { intencion, hecho } => {
                    let dato = hechos::candidatos_para(&tx, &contexto, hablante, Some(&[hecho.into()]))?
                        .into_iter().next().ok_or_else(|| ErrorApi::nuevo(
                            StatusCode::CONFLICT, "El antecedente seleccionado ya no está vigente.",
                        ))?;
                    let detalle = json!({
                        "origen":"catalogo","catalogo_version":version,"intencion_id":intencion,"hecho":dato,
                        "mensaje":Cabecera {
                            operacion_id:operacion_id.clone(),intento_id:contexto.intento_id.clone(),
                            agente,caso:contexto.caso.clone(),version:contexto.version_caso.clone(),
                            fase:contexto.fase.clone(),hablante:hablante.into(),
                        },
                    });
                    Some((Some(dato),detalle,"","hecho",hablante))
                }
                Decision::Aclarar => Some((None,json!({"origen":"enrutador","motivo":"referente_ambiguo"}),
                    "¿A qué te refieres?","aclaracion",hablante)),
                Decision::ExamenReservado => Some((None,json!({"origen":"enrutador","motivo":"examen_reservado"}),
                    "Consulta el informe desde la sección Exámenes.","limite","Sistema")),
                Decision::Contextual(motivo) => {
                    motivo_contextual = Some(motivo);
                    None
                }
            };
            if let Some((dato, detalle, texto, tipo, voz)) = resolucion {
                let salida = dato.as_ref().map_or(
                    Salida { agente, hablante:voz, texto, tipo, hecho:None },
                    |dato| Salida::hecho(agente, dato),
                );
                Operacion::registrar_ejecucion(&tx, &toma_id, agente.id(), secuencia,false,recibido_ms)?;
                operacion.registrar_fin(&tx, &toma_id, contexto.revision, "determinista")?;
                let turno = guardar(&tx, &contexto, salida, texto_inicial, &operacion_id, &detalle)?;
                operacion.confirmar_reserva(&tx, &toma_id, &turno)?;
                crate::sqlite::commit(tx, observacion.as_ref())?;
                if let Some(observacion) = observacion {
                    observacion.registrar("commit_turno", json!({"operacion":turno.operacion_id,"ruta":"determinista"}));
                }
                return Ok(Inicio::Confirmada(turno));
            }
        }
        let literal_heredada = if canal_controlado && motivo_contextual.is_none() {
            let ids = hechos::ids(&tx,&contexto,hablante)?;
            ficha_aprobada::sugerencias_autorizadas(|id| ids.iter().any(|valor| valor == id))
                .into_iter().any(|s| Some(s.id) == pregunta.sugerencia_id.as_deref() && s.texto == pregunta.texto)
        } else {
            false
        };
        if motivo_contextual.is_some() || (canal_controlado && !literal_heredada) {
            if !hora_confiable {
                return Err(ErrorApi::nuevo(StatusCode::SERVICE_UNAVAILABLE,
                    "No se pudo comprobar el reloj de recepción.").con_codigo("reloj_no_verificado"));
            }
            let (ejecucion_id,secuencia,limite_ms) =
                Operacion::registrar_ejecucion(&tx,&toma_id,agente.id(),secuencia,true,recibido_ms)?;
            let restante = Duration::from_millis(limite_ms.saturating_sub(recibido_ms).min(40_000));
            let sesion = sesiones::huella_sesion(&cabeceras)?;
            let clave = crate::shared::operaciones::clave(&cabeceras)?.to_owned();
            crate::sqlite::commit(tx, observacion.as_ref())?;
            return Ok(Inicio::Pendiente(EntrevistaPendiente {
                llegada:LlegadaIa {
                    secuencia,agente,intento_id:contexto.intento_id.clone(),ejecucion_id,
                    recibido:instante, vence:instante+restante, coste:Duration::ZERO,
                },
                intento:contexto,toma_id,operacion_id,sesion,clave,hablante,pregunta,
                motivo:motivo_contextual.unwrap_or(MotivoContextual::SinRegla),
            }));
        }
        let entorno = contexto::entrevista(&tx, &contexto, agente, hablante)?;
        if entorno.candidatos.is_empty() {
            return Err(ErrorApi::nuevo(StatusCode::CONFLICT, "La ficha de la fase actual todavía no permite entrevistar."));
        }
        Operacion::registrar_ejecucion(&tx, &toma_id, agente.id(), secuencia,false,recibido_ms)?;
        crate::sqlite::commit(tx, observacion.as_ref())?;
        Ok(Inicio::Nueva(EntrevistaPreparada {
            intento:contexto, contexto:entorno, operacion_id,toma_id,cabeceras,pregunta,motivo_contextual,
        }))
    }).await?;
    let preparada = match inicio {
        Inicio::Reenvio(turno) => return Ok((StatusCode::OK, Json(turno)).into_response()),
        Inicio::Confirmada(turno) => {
            evento_recibido(&turno.operacion_id, &turno.intento_id, &turno.agente, recibido_ms);
            evento_confirmado(&turno, StatusCode::CREATED);
            return Ok((StatusCode::CREATED, Json(turno)).into_response());
        }
        Inicio::Pendiente(pendiente) => {
            if pendiente.llegada.vence > std::time::Instant::now() {
                let _ = acotar.send(pendiente.llegada.vence.into());
            }
            evento_recibido(&pendiente.operacion_id,&pendiente.intento.intento_id,pendiente.llegada.agente.id(),recibido_ms);
            return intentar_planificar(&app,pendiente).await;
        }
        Inicio::EnCurso(operacion_id) => return Ok((
            StatusCode::ACCEPTED, [(header::RETRY_AFTER, "1")],
            Json(json!({"estado":"en_curso","operacion_id":operacion_id})),
        ).into_response()),
        Inicio::Nueva(preparada) => preparada,
    };
    let toma = preparada.toma_id.clone();
    let resultado = confirmar_turno(&app, preparada, recibido_ms).await;
    if let Err(error) = &resultado {
        let fin_verificado = error.codigo != Some(EJECUCION_INCIERTA);
        if let Err(error) = app.consultar_reservada(move |db| Ok(Operacion::resolver_reserva(db, &toma, fin_verificado)?)).await {
            trazas::registro(&format!("No se pudo registrar el estado de la reserva del turno · {}", error.mensaje));
        }
    }
    Ok(resultado?.into_response())
}

async fn intentar_planificar(app: &Estado, pendiente: EntrevistaPendiente) -> Result<Response, ErrorApi> {
    let toma = pendiente.toma_id.clone();
    let pendiente = std::sync::Arc::new(pendiente);
    let permiso = match app.planificador.solicitar(pendiente.llegada.clone()).await {
        Ok(permiso) => permiso,
        Err(causa) => {
            app.consultar_reservada(move |db| Ok(Operacion::resolver_admision_sin_envio(db,&toma)?)).await?;
            return Err(error_admision(causa));
        }
    };
    let resultado = ejecutar_planificada(app, &permiso, pendiente).await;
    let incierta = resultado.as_ref().err().is_some_and(|e| e.codigo == Some(EJECUCION_INCIERTA));
    match app.consultar_reservada(move |db| Ok(Operacion::resolver_reserva(db,&toma,!incierta)?)).await {
        Ok(()) if !incierta => app.planificador.fin_acreditado(permiso).map_err(error_admision)?,
        _ => app.planificador.inmovilizar(),
    }
    Ok(resultado?.into_response())
}

async fn ejecutar_planificada(
    app: &Estado, permiso: &Permiso, pendiente: std::sync::Arc<EntrevistaPendiente>,
) -> Result<(StatusCode, Json<Turno>), ErrorApi> {
    let supervisor = app.trabajadores.as_ref().ok_or_else(inferencia_indisponible)?;
    let agente = permiso.agente();
    let concesion = contexto::ConcesionContexto::para_permiso(&pendiente.intento,permiso)?;
    let local = pendiente.clone();
    let mut proyeccion = app.consultar(move |db| {
        let actual = local.vigente(db)?;
        let relevantes = hechos::ids(db,&actual,local.hablante)?.into_iter()
            .filter(|id| pertinente(agente,id,&local.pregunta.texto)).collect::<Vec<_>>();
        let referentes = match local.motivo {
            MotivoContextual::Alusion => vec![contexto::Referente::Alusion],
            MotivoContextual::Temporal => relevantes.iter().map(|id| contexto::Referente::ExtremosDe(id)).collect(),
            _ => relevantes.iter().map(|id| contexto::Referente::Hecho(id)).collect(),
        };
        contexto::proyectar(db,&actual,agente,local.hablante,Some(&concesion),&referentes,&relevantes)
    }).await?;
    if let Some(observacion) = trazas::observacion() {
        observacion.registrar("proyeccion_contextual", json!({
            "ejecucion_id":permiso.ejecucion_id(),
            "candidatos":proyeccion.contexto.candidatos.len(),
            "antecedentes":proyeccion.contexto.memoria.len(),
        }));
    }
    let cabecera = Cabecera {
        operacion_id:pendiente.operacion_id.clone(),intento_id:pendiente.intento.intento_id.clone(),
        agente,caso:pendiente.intento.caso.clone(),version:pendiente.intento.version_caso.clone(),
        fase:pendiente.intento.fase.clone(),hablante:pendiente.hablante.into(),
    };
    let texto = pendiente.pregunta.texto.trim();
    let contenido = mensajes::Pregunta {
        texto:texto.into(),
        candidatos:proyeccion.contexto.candidatos.iter().map(Into::into).collect(),
        memoria:std::mem::take(&mut proyeccion.contexto.memoria),
    };
    trazas::registrar_copia("entrevista_pregunta_ipc", texto.len());
    if contenido.candidatos.is_empty() {
        let (motivo, forma) = match &pendiente.motivo {
            MotivoContextual::Alusion => ("referente_sin_resolver", "alusion"),
            MotivoContextual::Temporal => ("contexto_sin_candidatos", "temporal"),
            MotivoContextual::Compuesta => ("contexto_sin_candidatos", "compuesta"),
            MotivoContextual::Polaridad => ("contexto_sin_candidatos", "polaridad"),
            MotivoContextual::SinRegla => ("contexto_sin_candidatos", "sin_regla"),
        };
        let vence = permiso.vence();
        let observacion = trazas::observacion();
        app.consultar_reservada(move |db| {
            let tx = crate::sqlite::escritura(db, observacion.as_ref())?;
            pendiente.vigente(&tx)?;
            if vence <= std::time::Instant::now() {
                return Err(ErrorApi::nuevo(StatusCode::CONFLICT, "Se agotó el plazo antes de confirmar."));
            }
            mensajes::registrar_rechazo_con_evidencia(&tx, &cabecera, motivo, json!({
                "forma_contextual": forma, "candidatos": 0, "envio": false,
            }))?;
            crate::sqlite::commit(tx, observacion.as_ref())?;
            Ok(())
        }).await?;
        return Err(ErrorApi::nuevo(StatusCode::UNPROCESSABLE_ENTITY,
            "No hay antecedentes suficientes para esa pregunta. Precisa el referente.")
            .con_codigo("reformular_entrevista"));
    }
    let huella = huella_solicitud(&contenido).map_err(ErrorApi::interno)?;
    let control = app.planificador.consumir_control(permiso,&huella,|| super::ollama::solicitud(
        &cabecera,&contenido.texto,&contenido.candidatos,&contenido.memoria,
    )).map_err(error_admision)?;
    let para_despacho = pendiente.clone();
    let generacion_motor = control.generacion_motor;
    let envio = supervisor.enviar_autorizado(
        permiso,pendiente.toma_id.clone(),pendiente.intento.revision,
        Peticion::Entrevistar(Solicitud { cabecera:cabecera.clone(),contenido }),
        |correlacion| async move {
            if !app.planificador.autorizar_canal(permiso) || !app.generacion_vigente(generacion_motor).await { return false; }
            let observacion = trazas::observacion();
            let registrada=app.consultar_reservada(move |db| {
                let tx = crate::sqlite::escritura(db, observacion.as_ref())?;
                let actual = para_despacho.vigente(&tx)?;
                let autorizada = para_despacho.operacion()?.autorizar_ejecucion(&tx,&correlacion.ejecucion_id,
                    &para_despacho.toma_id,actual.revision,correlacion.orden_canal,generacion_motor)?;
                crate::sqlite::commit(tx, observacion.as_ref())?;
                Ok(autorizada)
            }).await.unwrap_or(false);
            registrada && app.planificador.autorizar_canal(permiso)
        },
    );
    tokio::pin!(envio);
    let mut reloj = tokio::time::interval_at(tokio::time::Instant::now()+INTERVALO_RESERVA,INTERVALO_RESERVA);
    let mut perdida = false;
    let desenlace = loop {
        tokio::select! {
            fin = &mut envio => break fin,
            _ = reloj.tick(), if !perdida => {
                let toma = pendiente.toma_id.clone();
                perdida = !matches!(app.consultar_reservada(move |db| Ok(Operacion::renovar_reserva(db,&toma)?)).await,Ok(true));
            }
        }
    };
    let respuesta = match desenlace {
        Desenlace::Fin(Acuse::Entrevista(respuesta)) => respuesta,
        Desenlace::Fin(Acuse::Error { mensaje }) if mensaje=="motor_no_verificado" => {
            app.planificador.suspender();
            return Err(inferencia_indisponible());
        }
        Desenlace::Incierto => return Err(ErrorApi::nuevo(StatusCode::SERVICE_UNAVAILABLE,
            "La entrevista sigue sin confirmar. Consulta su estado.")
            .con_codigo(EJECUCION_INCIERTA).con_reintento(false,1)),
        _ => return Err(inferencia_indisponible()),
    };
    if discrepancia_seleccion(&cabecera,&respuesta).is_none() {
        evento_inferencia(&respuesta.resultado);
    }
    if !app.generacion_vigente(generacion_motor).await {
        app.planificador.suspender();
        return Err(inferencia_indisponible());
    }
    respuesta.resultado.cotejar_despacho(&control)
        .map_err(|_| {
            app.planificador.suspender();
            ErrorApi::nuevo(StatusCode::SERVICE_UNAVAILABLE, "La respuesta excedió o perdió su presupuesto acreditado.")
                .con_codigo("presupuesto_no_verificado").con_reintento(false,1)
        })?;
    let vence = permiso.vence();
    if perdida || vence <= std::time::Instant::now() {
        return Err(ErrorApi::nuevo(StatusCode::CONFLICT,"La operación perdió vigencia antes de confirmar."));
    }
    let registrado = app.consultar_reservada(move |db| {
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        if vence <= std::time::Instant::now() {
            return Err(ErrorApi::nuevo(StatusCode::CONFLICT, "Se agotó el plazo antes de confirmar."));
        }
        let actual = pendiente.vigente(&tx)?;
        let operacion = pendiente.operacion()?;
        operacion.registrar_fin(&tx,&pendiente.toma_id,actual.revision,"inferencia")?;
        let candidatos = &proyeccion.contexto.candidatos;
        let pregunta = pendiente.pregunta.texto.trim();
        let turno = if pendiente.motivo.requiere_antecedentes() {
            guardar_aclaracion_contextual(&tx,&actual,&cabecera,pregunta,&respuesta,candidatos)?
        } else {
            confirmar_mensaje(&tx,&actual,candidatos,pregunta,&cabecera,&respuesta)?
        };
        let Some(turno) = turno else {
            tx.commit()?;
            return Err(inferencia_indisponible());
        };
        proyeccion.guardar_antecedentes(&tx,&turno)?;
        operacion.confirmar_reserva(&tx,&pendiente.toma_id,&turno)?;
        if vence <= std::time::Instant::now() {
            return Err(ErrorApi::nuevo(StatusCode::CONFLICT, "Se agotó el plazo antes de confirmar."));
        }
        tx.commit()?;
        Ok(turno)
    }).await?;
    evento_confirmado(&registrado,StatusCode::CREATED);
    Ok((StatusCode::CREATED,Json(registrado)))
}

fn error_admision(causa: Rechazo) -> ErrorApi {
    let (estado,mensaje) = match causa {
        Rechazo::Indisponible => (StatusCode::SERVICE_UNAVAILABLE,
            "La inferencia contextual requiere una calibración vigente."),
        Rechazo::Proteccion => (StatusCode::SERVICE_UNAVAILABLE,
            "La inferencia contextual está suspendida por protección."),
        Rechazo::Saturacion => (StatusCode::TOO_MANY_REQUESTS,
            "La cola de inferencia está ocupada."),
        Rechazo::Plazo => (StatusCode::TOO_MANY_REQUESTS,
            "No hay capacidad para atender la pregunta dentro del plazo."),
        Rechazo::IntentoOcupado => (StatusCode::CONFLICT,
            "Consulta el estado de la pregunta en curso."),
        Rechazo::EntradaExcesiva => (StatusCode::UNPROCESSABLE_ENTITY,
            "La pregunta y sus antecedentes exceden el presupuesto verificado. Acota la consulta."),
    };
    let error = ErrorApi::nuevo(estado,mensaje).con_codigo(causa.codigo());
    match causa {
        Rechazo::Saturacion => error.con_reintento(true,1),
        Rechazo::Plazo | Rechazo::Indisponible | Rechazo::Proteccion => error.con_reintento(false,1),
        Rechazo::IntentoOcupado | Rechazo::EntradaExcesiva => error,
    }
}

async fn confirmar_turno(
    app: &Estado, preparada: EntrevistaPreparada, recibido_ms: u64,
) -> Result<(StatusCode, Json<Turno>), ErrorApi> {
    let EntrevistaPreparada { intento, contexto, operacion_id, toma_id, cabeceras, pregunta, motivo_contextual } = preparada;
    let texto: std::sync::Arc<str> = pregunta.texto.trim().into();
    let candidatos = contexto.candidatos;
    let literal = ficha_aprobada::literal(pregunta.sugerencia_id.as_deref(), &pregunta.texto, &candidatos);
    let cabecera = Cabecera {
        operacion_id: operacion_id.clone(), intento_id: contexto.intento_id, agente: contexto.agente,
        caso: contexto.caso, version: contexto.version, fase: contexto.fase, hablante: contexto.hablante,
    };
    evento_recibido(&operacion_id, &intento.intento_id, cabecera.agente.id(), recibido_ms);
    let respuesta = if literal.is_none() {
        let solicitud = Solicitud {
            cabecera: cabecera.clone(),
            contenido: mensajes::Pregunta { texto: texto.clone(), candidatos: candidatos.iter().map(Into::into).collect(),
                memoria: contexto.memoria },
        };
        let acuse = enviar_con_reserva(app, &toma_id, solicitud).await?;
        let respuesta = match acuse {
            Acuse::Entrevista(respuesta) => respuesta,
            Acuse::Error { .. } => {
                trazas::registro(&format!("Ollama · {operacion_id} · inferencia no disponible"));
                return Err(inferencia_indisponible());
            }
            Acuse::FinIncierto => return Err(ErrorApi::nuevo(StatusCode::SERVICE_UNAVAILABLE,
                "La entrevista sigue sin confirmar. Consulta el estado antes de volver a enviar.")
                .con_codigo(EJECUCION_INCIERTA)),
            _ => return Err(inferencia_indisponible()),
        };
        evento_inferencia(&respuesta.resultado);
        Some(respuesta)
    } else {
        None
    };

    let evento = trazas::observacion();
    let resultado = app.consultar(move |db| {
        let tx = crate::sqlite::escritura(db, evento.as_ref())?;
        let (identidad, actual) = autorizacion::intento_propio(&tx, &cabeceras, &intento.intento_id)?;
        autorizacion::pre_resuelto(&actual)?;
        let operacion = pregunta.operacion(&identidad.id, &intento.intento_id, &cabeceras)?;
        if let Some(turno) = operacion.recuperar(&tx)? {
            return Ok((StatusCode::OK, Json(turno)));
        }
        comprobar_contexto(&actual, &intento)?;
        let ruta = if literal.is_some() { "determinista" } else { "inferencia" };
        operacion.registrar_fin(&tx, &toma_id, actual.revision, ruta)?;
        let turno = match literal {
            Some(sugerencia) if cabecera.agente == Agente::Lr =>
                Some(entrevista::confirmar_literal(&tx, &intento, &texto, &operacion_id, sugerencia)?),
            Some(sugerencia) => confirmar_literal_actor(&tx, &intento, &cabecera, &texto, sugerencia).map(Some)?,
            None => {
                let respuesta = respuesta.ok_or_else(inferencia_indisponible)?;
                if motivo_contextual.as_ref().is_some_and(MotivoContextual::requiere_antecedentes) {
                    guardar_aclaracion_contextual(&tx, &actual, &cabecera, &texto, &respuesta, &candidatos)?
                } else {
                    confirmar_mensaje(&tx, &intento, &candidatos, &texto, &cabecera, &respuesta)?
                }
            }
        };
        let Some(turno) = turno else {
            crate::sqlite::commit(tx, evento.as_ref())?;
            if let Some(evento) = evento {
                evento.registrar("descarte", json!({}));
            }
            return Err(inferencia_indisponible());
        };
        operacion.confirmar_reserva(&tx, &toma_id, &turno)?;
        crate::sqlite::commit(tx, evento.as_ref())?;
        if let Some(evento) = evento {
            evento.registrar("commit_turno", json!({"operacion": turno.operacion_id}));
        }
        Ok((StatusCode::CREATED, Json(turno)))
    }).await?;
    let (estado, Json(turno)) = &resultado;
    evento_confirmado(turno, *estado);
    Ok(resultado)
}

fn evento_recibido(operacion: &str, intento: &str, agente: &str, recibido_ms: u64) {
    trazas::evento("SIRCLE_TURNO_RECIBIDO", &json!({
        "operacion_id":operacion,"intento_id":intento,"agente":agente,"recibido_unix_ms":recibido_ms,
    }));
}

fn evento_inferencia(invocacion:&Invocacion) {
    invocacion.observar();
    trazas::evento("SIRCLE_INFERENCIA", &json!({
        "operacion_id": invocacion.operacion_id, "modelo": invocacion.modelo, "digest": invocacion.digest,
        "inicio_unix_ms": invocacion.inicio_unix_ms, "fin_unix_ms": invocacion.fin_unix_ms,
    }));
}

fn evento_confirmado(turno: &Turno, estado: StatusCode) {
    trazas::evento("SIRCLE_TURNO_CONFIRMADO", &json!({
        "operacion_id": turno.operacion_id, "intento_id": turno.intento_id, "turno_id": turno.turno_id,
        "http": estado.as_u16(), "confirmado_unix_ms": trazas::ahora_ms(),
    }));
}

async fn enviar_con_reserva(
    app: &Estado, toma: &str, solicitud: Solicitud<mensajes::Pregunta>,
) -> Result<Acuse, ErrorApi> {
    let trabajadores = app.trabajadores.as_ref().ok_or_else(inferencia_indisponible)?;
    let operacion_id = solicitud.cabecera.operacion_id.clone();
    let envio = trabajadores.enviar(solicitud.cabecera.agente, Peticion::Entrevistar(solicitud));
    tokio::pin!(envio);
    let mut renovacion = tokio::time::interval_at(tokio::time::Instant::now() + INTERVALO_RESERVA, INTERVALO_RESERVA);
    let mut vigencia_perdida = false;
    loop {
        tokio::select! {
            acuse = &mut envio => return match acuse {
                Ok(_) if vigencia_perdida => Err(inferencia_indisponible()),
                Ok(acuse) => Ok(acuse),
                Err(error) => {
                    trazas::registro(&format!("Ollama · {operacion_id} · {error:#}"));
                    Err(ErrorApi::nuevo(StatusCode::SERVICE_UNAVAILABLE,
                        "La entrevista sigue sin confirmar. Consulta el estado antes de volver a enviar.")
                        .con_codigo(EJECUCION_INCIERTA))
                }
            },
            _ = renovacion.tick(), if !vigencia_perdida => {
                let toma = toma.to_owned();
                // Perder la renovación quita autoridad para confirmar. El canal aún debe acreditar el fin.
                vigencia_perdida = !matches!(app.consultar_reservada(move |db| Ok(Operacion::renovar_reserva(db, &toma)?)).await, Ok(true));
            }
        }
    }
}

pub fn confirmar_mensaje(
    db: &Transaction<'_>, contexto: &intento::Intento, candidatos: &[hechos::Hecho], texto: &str,
    esperada: &Cabecera, recibida: &Respuesta<Invocacion>,
) -> Result<Option<Turno>, ErrorApi> {
    let motivo = discrepancia_seleccion(esperada, recibida);
    if let Some(motivo) = motivo {
        mensajes::registrar_rechazo(db, esperada, motivo)?;
        return Ok(None);
    }
    match esperada.agente {
        Agente::Lr => {
            match entrevista::confirmar_correlacionada(db, contexto, candidatos, texto, &recibida.resultado, esperada) {
                Ok(turno) => Ok(Some(turno)),
                Err(error) if error.estado == StatusCode::SERVICE_UNAVAILABLE => {
                    rechazo_inferencia(db, esperada, "seleccion_lr_rechazada", &recibida.resultado, candidatos)?;
                    Ok(None)
                }
                Err(error) => Err(error),
            }
        }
        Agente::Nannu | Agente::DanSparks => confirmar_actor(db, contexto, esperada, candidatos, texto, &recibida.resultado),
        Agente::Evaluador => Err(inferencia_indisponible()),
    }
}

fn discrepancia_seleccion(esperada: &Cabecera, recibida: &Respuesta<Invocacion>) -> Option<&'static str> {
    mensajes::discrepancia(esperada, &recibida.cabecera)
        .or_else(|| (recibida.tipo != TipoResultado::Seleccion).then_some("tipo_no_coincide"))
        .or_else(|| (recibida.resultado.operacion_id != esperada.operacion_id).then_some("invocacion_no_coincide"))
}

fn guardar_aclaracion_contextual(
    db: &Transaction<'_>, actual: &intento::Intento, esperada: &Cabecera, pregunta: &str,
    recibida: &Respuesta<Invocacion>, candidatos: &[hechos::Hecho],
) -> Result<Option<Turno>, ErrorApi> {
    if let Some(motivo) = discrepancia_seleccion(esperada, recibida) {
        mensajes::registrar_rechazo(db, esperada, motivo)?;
        return Ok(None);
    }
    if recibida.resultado.seleccion.hecho_id != "sin_hecho" {
        rechazo_inferencia(db, esperada, "alcance_completo_no_acreditado", &recibida.resultado, candidatos)?;
    }
    let salida = Salida {
        agente:esperada.agente, hablante:&esperada.hablante, texto:"¿Puedes precisar a qué te refieres?",
        tipo:"aclaracion", hecho:None,
    };
    let detalle = json!({"origen":"enrutador","motivo":"alcance_completo_no_acreditado",
        "mensaje":esperada,"invocacion":recibida.resultado});
    guardar(db, actual, salida, pregunta, &esperada.operacion_id, &detalle).map(Some)
}

fn destino(intento: &intento::Intento, solicitado: Option<&str>) -> Result<(Agente, &'static str), ErrorApi> {
    match intento.caso.as_str() {
        p02::ESCENARIO => nannu::enrutamiento::destino(intento, solicitado.unwrap_or(p02::PACIENTE)),
        p03::ESCENARIO if solicitado.is_none_or(|voz| voz == p03::HABLANTE) => dan::enrutamiento::destino(intento),
        lr::ESCENARIO if solicitado.is_none_or(|voz| voz == lr::HABLANTE) => enrutamiento::destino(intento),
        _ => Err(ErrorApi::nuevo(StatusCode::UNPROCESSABLE_ENTITY, "El destinatario no corresponde a la entrevista de este caso.")),
    }
}

fn hecho_de_actor<'a>(contexto: &'a ContextoEntrevista, seleccion: &str) -> Result<&'a hechos::Hecho, ErrorApi> {
    match contexto.agente {
        Agente::Nannu => nannu::entrevista::elegir(contexto, seleccion),
        Agente::DanSparks => dan::entrevista::elegir(contexto, seleccion),
        _ => Err(inferencia_indisponible()),
    }
}

fn pertinente(agente:Agente,id:&str,pregunta:&str) -> bool {
    match agente {
        Agente::Lr => entrevista::pertinente(id,pregunta),
        Agente::Nannu => nannu::entrevista::pertinente(id,pregunta),
        Agente::DanSparks => dan::entrevista::pertinente(id,pregunta),
        Agente::Evaluador => false,
    }
}

fn confirmar_actor(
    db: &Transaction<'_>, previo: &intento::Intento, cabecera: &Cabecera, candidatos: &[hechos::Hecho],
    pregunta: &str, invocacion: &Invocacion,
) -> Result<Option<Turno>, ErrorApi> {
    let actual = contexto_vigente(db, previo)?;
    let contexto = contexto::revalidar_candidato(db,&actual,cabecera.agente,&cabecera.hablante,&invocacion.seleccion.hecho_id)?;
    let Ok(hecho) = hecho_de_actor(&contexto, &invocacion.seleccion.hecho_id) else {
        let motivo = if cabecera.agente == Agente::Nannu { "seleccion_fuera_de_hablante" } else { "seleccion_fuera_contexto_p03" };
        rechazo_inferencia(db, cabecera, motivo, invocacion, candidatos)?;
        return Ok(None);
    };
    if !candidatos.contains(hecho) || !pertinente(cabecera.agente,&hecho.id,pregunta) {
        rechazo_inferencia(db, cabecera, "seleccion_no_pertinente", invocacion, candidatos)?;
        return Ok(None);
    }
    let detalle = json!({"hecho": hecho, "origen": "ollama", "invocacion": invocacion, "mensaje": cabecera});
    guardar(db, &actual, Salida::hecho(cabecera.agente, hecho), pregunta, &cabecera.operacion_id, &detalle).map(Some)
}

fn rechazo_inferencia(
    db: &Connection, cabecera: &Cabecera, motivo: &str, invocacion: &Invocacion, candidatos: &[hechos::Hecho],
) -> rusqlite::Result<()> {
    let fuentes: Vec<_> = candidatos.iter().map(|hecho| json!({
        "id": hecho.id, "fuente": hecho.fuente, "linea": hecho.linea, "pasaje": hecho.pasaje,
        "revision_fuente_id": hecho.revision_fuente_id,
    })).collect();
    mensajes::registrar_rechazo_con_evidencia(db, cabecera, motivo, json!({
        "seleccion": invocacion.seleccion, "modelo": invocacion.modelo, "digest": invocacion.digest,
        "inicio_unix_ms": invocacion.inicio_unix_ms, "fin_unix_ms": invocacion.fin_unix_ms, "fuentes": fuentes,
    }))
}

fn confirmar_literal_actor(
    db: &Transaction<'_>, previo: &intento::Intento, cabecera: &Cabecera, pregunta: &str, sugerencia: Sugerencia,
) -> Result<Turno, ErrorApi> {
    let actual = contexto_vigente(db, previo)?;
    let contexto = contexto::revalidar_candidato(db,&actual,cabecera.agente,&cabecera.hablante,sugerencia.hecho_id)?;
    let hecho = hecho_de_actor(&contexto, sugerencia.hecho_id)?;
    let detalle = json!({"hecho": hecho, "origen": "ficha", "sugerencia_id": sugerencia.id, "mensaje": cabecera});
    guardar(db, &actual, Salida::hecho(cabecera.agente, hecho), pregunta, &cabecera.operacion_id, &detalle)
}

pub(crate) fn contexto_vigente(db: &Connection, anterior: &intento::Intento) -> Result<intento::Intento, ErrorApi> {
    let actual = intento::recuperar(db, &anterior.intento_id, &anterior.estudiante_id)?;
    comprobar_contexto(&actual, anterior)?;
    Ok(actual)
}

fn comprobar_contexto(actual: &intento::Intento, anterior: &intento::Intento) -> Result<(), ErrorApi> {
    if actual.revision != anterior.revision || actual.estado != "atencion" || actual.pre == "pendiente"
        || actual.fase != anterior.fase || actual.version_caso != anterior.version_caso
    {
        return Err(ErrorApi::nuevo(StatusCode::CONFLICT, "El intento cambió durante la entrevista. Recarga su estado."));
    }
    Ok(())
}

pub(crate) struct Salida<'a> {
    pub agente: Agente,
    pub hablante: &'a str,
    pub texto: &'a str,
    pub tipo: &'a str,
    pub hecho: Option<&'a hechos::Hecho>,
}

impl<'a> Salida<'a> {
    pub fn hecho(agente: Agente, hecho: &'a hechos::Hecho) -> Self {
        Self { agente, hablante: &hecho.hablante, texto: &hecho.respuesta, tipo: "hecho", hecho: Some(hecho) }
    }
}

pub(crate) fn guardar(
    db: &Transaction<'_>, actual: &intento::Intento, salida: Salida<'_>, texto: &str,
    operacion: &str, detalle: &Value,
) -> Result<Turno, ErrorApi> {
    let revision = actual.revision + 1;
    let filas = db.execute(
        "UPDATE intentos SET revision=?1 WHERE id=?2 AND revision=?3 AND fase=?4 AND estado='atencion'",
        params![revision, actual.intento_id, actual.revision, actual.fase],
    )?;
    if filas != 1 {
        return Err(ErrorApi::nuevo(StatusCode::CONFLICT, "El intento cambió antes de confirmar el turno."));
    }
    let turno = db.query_row(
        "INSERT INTO turnos (id, intento_id, orden, agente, hablante, pregunta, respuesta, tipo_respuesta, operacion_id, revision, fase)
         VALUES (lower(hex(randomblob(16))), ?1, (SELECT coalesce(max(orden),0)+1 FROM turnos WHERE intento_id=?1),
                 ?2,?3,?4,?5,?6,?7,?8,?9)
         RETURNING id,intento_id,orden,agente,hablante,pregunta,respuesta,tipo_respuesta,operacion_id,revision",
        params![actual.intento_id, salida.agente.id(), salida.hablante, texto, salida.texto, salida.tipo, operacion,
            revision, actual.fase], desde_fila,
    )?;
    trazas::guardar_turno(db, &turno.turno_id, &turno.operacion_id, detalle)?;
    if let Some(hecho) = salida.hecho {
        let referencias = db.execute(
            "INSERT INTO referencias_turno (intento_id,orden,posicion,version_clinica_id,fase_hecho,hablante_hecho,hecho_id,
                     catalogo_version,intencion_id)
             SELECT i.id,?1,0,h.version_clinica_id,h.fase,h.hablante,h.id,?6,?7
             FROM intentos i JOIN hechos h ON h.version_clinica_id=i.version_caso_id AND h.fase=i.fase
             WHERE i.id=?2 AND h.hablante=?3 AND h.id=?4 AND h.revision_fuente_id=?5",
            params![turno.orden, turno.intento_id, hecho.hablante, hecho.id, hecho.revision_fuente_id,
                detalle.get("catalogo_version").and_then(Value::as_str), detalle.get("intencion_id").and_then(Value::as_str)],
        )?;
        if referencias != 1 {
            return Err(ErrorApi::nuevo(StatusCode::CONFLICT, "La procedencia del hecho cambió antes de confirmar."));
        }
    }
    Ok(turno)
}

pub(crate) fn historico(db: &Connection, id: &str) -> Result<Vec<Turno>, ErrorApi> {
    let mut consulta = db.prepare(
        "SELECT id, intento_id, orden, agente, hablante, pregunta, respuesta,
                tipo_respuesta, operacion_id, revision
         FROM turnos WHERE intento_id=?1 ORDER BY orden",
    )?;
    let filas = consulta.query_map([id], desde_fila)?;
    Ok(filas.collect::<rusqlite::Result<_>>()?)
}

pub(crate) fn desde_fila(fila: &Row<'_>) -> rusqlite::Result<Turno> {
    let turno = Turno {
        turno_id: fila.get(0)?, intento_id: fila.get(1)?, orden: fila.get(2)?, agente: fila.get(3)?,
        hablante: fila.get(4)?, pregunta: fila.get(5)?, respuesta: fila.get(6)?, tipo_respuesta: fila.get(7)?,
        operacion_id: fila.get(8)?, revision: fila.get(9)?,
    };
    trazas::registrar_copia("sqlite_a_turno", [
        &turno.turno_id, &turno.intento_id, &turno.agente, &turno.hablante,
        &turno.pregunta, &turno.respuesta, &turno.tipo_respuesta, &turno.operacion_id,
    ].into_iter().map(String::len).sum());
    Ok(turno)
}

fn inferencia_indisponible() -> ErrorApi {
    ErrorApi::nuevo(StatusCode::SERVICE_UNAVAILABLE, "Entrevista temporalmente indisponible. Reintenta cuando se recupere el modelo local.")
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn proteccion_precede_a_la_respuesta_de_saturacion() {
        let protegida = error_admision(Rechazo::Proteccion);
        assert_eq!(protegida.estado, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(protegida.codigo, Some("proteccion_activa"));

        let llena = error_admision(Rechazo::Saturacion);
        assert_eq!(llena.estado, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(llena.codigo, Some("cola_saturada"));
    }
}
