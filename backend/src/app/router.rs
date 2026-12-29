use axum::{Json, Router, extract::{Request, State}, http::{HeaderMap, HeaderValue, StatusCode, header}, middleware, response::Response, routing::{get, post, put}};
use serde_json::{Value, json};

use crate::modules::{acceso::{actividades, sesiones}, entrevista::{traza, turnos}, intentos::{intento, vista}, valoracion::{ficha, hallazgos, mediciones}};
use crate::modules::examenes::ordenes;
use crate::modules::encuestas::{informe, respuestas};
use crate::modules::evaluacion::{entregas, publicacion, revisiones, trabajos, traza as traza_evaluacion};
use crate::modules::razonamiento::escritura;

use super::{errores::ErrorApi, estado::Estado};

pub fn router(app: Estado) -> Router {
    let observador = app.observador.clone();
    let rutas = Router::new()
        .route("/api/estado", get(estado))
        .route("/_sircle/preflight-inferencia", get(preflight_inferencia))
        .route("/api/sesiones", post(sesiones::crear).get(sesiones::leer).delete(sesiones::cerrar))
        .route("/api/actividades", get(actividades::listar))
        .route("/api/actividades/{id}", get(actividades::leer))
        .route("/api/docente/actividades", get(revisiones::actividades))
        .route("/api/actividades/{id}/entregas", get(revisiones::entregas))
        .route("/api/actividades/{id}/resultados-educativos", get(informe::leer))
        .route("/api/intentos", post(intento::crear))
        .route("/api/intentos/{id}", get(vista::leer))
        .route("/api/intentos/{id}/operacion", get(vista::consultar_operacion))
        .route("/api/intentos/{id}/operaciones", get(vista::listar_operaciones))
        .route("/api/intentos/{id}/encuestas/{momento}", get(respuestas::leer).put(respuestas::confirmar))
        .route("/api/intentos/{id}/mediciones", get(mediciones::listar).post(mediciones::crear))
        .route("/api/intentos/{id}/mediciones/{medicion}/ficha", put(ficha::registrar))
        .route("/api/intentos/{id}/exploraciones", get(hallazgos::listar).post(hallazgos::crear))
        .route("/api/intentos/{id}/ordenes", post(ordenes::confirmar))
        .route("/api/intentos/{id}/ordenes/{orden}", get(ordenes::consultar))
        .route("/api/intentos/{id}/razonamiento", put(escritura::guardar))
        .route("/api/intentos/{id}/entrega", post(entregas::confirmar))
        .route("/api/entregas/{id}/reintentos", post(entregas::reactivar))
        .route("/api/intentos/{id}/devolucion", get(publicacion::leer))
        .route("/api/evaluaciones/{id}", get(trabajos::leer).patch(revisiones::rectificar))
        .route("/api/evaluaciones/{id}/revisiones/{revision}", get(revisiones::leer))
        .route("/api/evaluaciones/{id}/publicacion", post(publicacion::publicar))
        .route("/api/evaluaciones/{id}/traza", get(trabajos::leer_traza))
        .route("/api/evaluaciones/{id}/criterios/{criterio}/traza", get(traza_evaluacion::criterio))
        .route("/api/intentos/{id}/turnos", post(turnos::crear))
        .route("/api/intentos/{id}/turnos/{turno}/traza", get(traza::leer))
        .route("/api/intentos/{id}/trazas-rechazadas", get(traza::rechazos))
        .layer(middleware::from_fn_with_state(app.clone(), recibir))
        .layer(middleware::from_fn(|req: Request, siguiente: middleware::Next| async move {
            let mut respuesta = siguiente.run(req).await;
            respuesta.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
            respuesta
        }))
        .with_state(app);
    match observador {
        Some(observador) => rutas.layer(middleware::from_fn(move |req: Request, siguiente: middleware::Next| {
            let observacion = observador.peticion();
            async move {
                let muestra = req.headers().get("x-sircle-muestra").and_then(|v| v.to_str().ok())
                    .filter(|v| v.len() == 32 && v.bytes().all(|b| b.is_ascii_hexdigit()));
                observacion.registrar("recepcion", json!({"muestra": muestra}));
                let respuesta = crate::shared::trazas::observar(Some(observacion.clone()), siguiente.run(req)).await;
                observacion.registrar("respuesta", json!({"http": respuesta.status().as_u16()}));
                respuesta
            }
        })),
        None => rutas,
    }
}

async fn preflight_inferencia(State(app): State<Estado>, cabeceras: HeaderMap) -> StatusCode {
    let Some(instancia) = cabeceras.get("x-sircle-instancia").and_then(|h| h.to_str().ok()) else {
        return StatusCode::SERVICE_UNAVAILABLE;
    };
    if app.preflight_inferencia(instancia.to_owned()).await {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    }
}

async fn recibir(
    State(app): State<Estado>, mut req: Request, siguiente: middleware::Next,
) -> Result<Response, ErrorApi> {
    let llegada = app.recibir()?;
    if let Some(observacion) = crate::shared::trazas::observacion() {
        observacion.registrar("admitida_http", json!({
            "llegada_ms":llegada.unix_ms,"secuencia":llegada.secuencia,
            "hora_confiable":llegada.hora_confiable,
            "adquisicion_ns":crate::shared::trazas::nanos(llegada.instante.elapsed()),
        }));
    }
    req.extensions_mut().insert(llegada.clone());
    let respuesta = siguiente.run(req).await;
    drop(llegada);
    Ok(respuesta)
}

async fn estado(State(app): State<Estado>) -> Json<Value> {
    let (base_disponible, disponible) = tokio::join!(app.base_disponible(), async {
        match &app.ollama {
            Some(ollama) => ollama.disponible().await,
            None => false,
        }
    });
    let impedimento=app.planificador.impedimento();
    let mut modelo = json!({ "disponible": disponible });
    if app.ollama.is_some() {
        modelo["nombre"] = json!(crate::modules::entrevista::ollama::MODELO);
        modelo["digest_esperado"] = json!(crate::modules::entrevista::ollama::DIGEST_MODELO);
        modelo["contexto_entrevista"] = json!(crate::modules::entrevista::ollama::CONTEXTO);
        if !disponible {
            modelo["aviso"] = json!("La inferencia aún no está disponible. Si la preparación falló, revisa los registros de inferencia y reinicia el servicio.");
        }
    }
    Json(json!({
        "servicio": "sircle",
        "base": { "disponible": base_disponible },
        "modelo": modelo,
        "despacho": {
            "disponible": base_disponible && disponible && impedimento.is_none(),
            "motivo": if !base_disponible { Some("base_no_disponible") }
                else { impedimento.or((!disponible).then_some("motor_no_verificado")) },
        },
    }))
}
