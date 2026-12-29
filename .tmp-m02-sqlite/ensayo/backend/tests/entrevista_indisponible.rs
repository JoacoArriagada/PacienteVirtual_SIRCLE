#[path = "fixtures/http_real.rs"]
mod http_real;
mod fixtures;

use http_real::{PREGUNTA, preguntar, recuperar, sesion};
use reqwest::StatusCode;
use serde_json::json;

const CLAVE_FALLIDA: &str = "t017-recuperacion-qwen";

#[tokio::test]
async fn catalogo_rapido_y_operaciones_seguras_continuan_sin_motor() {
    use fixtures::{Servidor, intento_lr, versiones_rubrica};
    use sircle::{app::{estado::Estado, router::router}, modules::evaluacion::rubricas, sqlite};

    let mut servidor = Servidor::nuevo();
    let mut db = sqlite::abrir_existente(&servidor.db).unwrap();
    let rubrica = versiones_rubrica::cargar(&mut db, versiones_rubrica::V1);
    rubricas::habilitar_ensayo(&db, rubrica.id).unwrap();
    servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap().con_catalogo_ensayo());
    let (cookie, _) = servidor.entrar(intento_lr::ESTUDIANTE_LR).await;
    let alta = intento_lr::alta(&servidor, &cookie).await;
    let intento = alta.cuerpo["intento_id"].as_str().unwrap();
    let ruta = format!("/api/intentos/{intento}/turnos");
    let rapida = json!({"texto":"¿Cuándo empezó la disnea?"});
    let contexto = json!({"texto":"¿Cuándo empezaste a notar que te faltaba el aire?"});
    let antes_del_pre = servidor.peticion("POST", &ruta, Some(&cookie), Some("antes-pre"), Some(rapida.clone())).await;
    assert_eq!(antes_del_pre.estado, StatusCode::CONFLICT);
    intento_lr::resolver_pre(&servidor, intento);
    let revision: i64 = db.query_row("SELECT revision FROM intentos WHERE id=?1", [intento], |r| r.get(0)).unwrap();
    let desactualizada = servidor.peticion_con_revision("POST", &ruta, Some(&cookie), Some("revision-vieja"),
        Some(revision - 1), Some(rapida.clone())).await;
    assert_eq!(desactualizada.estado, StatusCode::CONFLICT);
    let voz_ajena = servidor.peticion("POST", &ruta, Some(&cookie), Some("voz-ajena"),
        Some(json!({"texto":"¿Cuándo empezó la disnea?","destinatario":"Acompañante"}))).await;
    assert_eq!(voz_ajena.estado, StatusCode::UNPROCESSABLE_ENTITY);
    let (intruso, _) = servidor.entrar("estudiante-sin-asignacion").await;
    let denegada = servidor.peticion("POST", &ruta, Some(&intruso), Some("intruso"), Some(rapida.clone())).await;
    assert_eq!(denegada.estado, StatusCode::FORBIDDEN);

    let confirmada = servidor.peticion_con_revision("POST", &ruta, Some(&cookie), Some("rapida"),
        Some(revision), Some(rapida.clone())).await;
    assert_eq!(confirmada.estado, StatusCode::CREATED);
    assert!(confirmada.cuerpo["respuesta"].as_str().unwrap().contains("hace dos días"));
    let antes = servidor.consultar("GET", &format!("/api/intentos/{intento}"), Some(&cookie), None).await;
    let protegida = servidor.peticion("POST", &ruta, Some(&cookie), Some("contextual"), Some(contexto)).await;
    assert_eq!(protegida.estado, StatusCode::SERVICE_UNAVAILABLE);
    let despues = servidor.consultar("GET", &format!("/api/intentos/{intento}"), Some(&cookie), None).await;
    assert_eq!(despues.cuerpo["turnos"], antes.cuerpo["turnos"]);
    assert_eq!(despues.cuerpo["revision"], antes.cuerpo["revision"]);
    let reenvio = servidor.peticion("POST", &ruta, Some(&cookie), Some("rapida"), Some(rapida.clone())).await;
    assert_eq!(reenvio.estado, StatusCode::OK);
    assert_eq!(reenvio.cuerpo, confirmada.cuerpo);
    let envios: i64 = db.query_row("SELECT count(*) FROM ejecuciones WHERE generacion_canal IS NOT NULL", [], |r| r.get(0)).unwrap();
    assert_eq!(envios, 0);

    let entrega = servidor.peticion("POST", &format!("/api/intentos/{intento}/entrega"), Some(&cookie),
        Some("entrega-sin-motor"), Some(json!({"revision_esperada":confirmada.cuerpo["revision"]}))).await;
    assert_eq!(entrega.estado, StatusCode::CREATED);
    let posterior = servidor.peticion("POST", &ruta, Some(&cookie), Some("despues-de-entregar"), Some(rapida)).await;
    assert_eq!(posterior.estado, StatusCode::CONFLICT);
    let trabajos: i64 = db.query_row("SELECT count(*) FROM trabajos_evaluacion WHERE estado='pendiente'", [], |r| r.get(0)).unwrap();
    assert_eq!(trabajos, 1);
}

#[tokio::test]
#[ignore = "requiere Axum real, el turno T015 y Ollama detenido"]
async fn una_pregunta_nueva_sin_motor_devuelve_503_y_preserva_el_historial() {
    let (cliente, cookie, ruta) = sesion().await;
    let antes = recuperar(&cliente, &ruta, &cookie).await;
    let confirmados = antes["turnos"].as_array().unwrap();
    assert!(confirmados.iter().any(|turno| turno["pregunta"] == PREGUNTA));
    let (codigo, error) = preguntar(&cliente, &ruta, &cookie, CLAVE_FALLIDA).await;
    assert_eq!(codigo, StatusCode::SERVICE_UNAVAILABLE);
    assert!(error["mensaje"].as_str().unwrap().contains("Reintenta"));
    assert!(error.get("turno_id").is_none());
    let despues = recuperar(&cliente, &ruta, &cookie).await;
    assert_eq!(despues["turnos"], antes["turnos"]);
    assert_eq!(despues["revision"], antes["revision"]);

    println!("EVIDENCIA {}", json!({
        "intento_id": antes["intento_id"],
        "pregunta": PREGUNTA,
        "clave": CLAVE_FALLIDA,
        "http": codigo.as_u16(),
        "respuesta": error,
        "turnos_antes": confirmados.iter().map(|turno| &turno["turno_id"]).collect::<Vec<_>>(),
        "turnos_despues": despues["turnos"].as_array().unwrap().iter().map(|turno| &turno["turno_id"]).collect::<Vec<_>>(),
        "turnos_nuevos": 0,
        "revision": despues["revision"],
    }));
}

#[tokio::test]
#[ignore = "requiere Axum real y Ollama recuperado después de T017"]
async fn la_clave_fallida_se_recupera_una_vez_y_reenvia_el_mismo_acuse() {
    let (cliente, cookie, ruta) = sesion().await;
    let antes = recuperar(&cliente, &ruta, &cookie).await;
    let (codigo, acuse) = preguntar(&cliente, &ruta, &cookie, CLAVE_FALLIDA).await;
    assert!(matches!(codigo, StatusCode::CREATED | StatusCode::OK), "HTTP {codigo}: {acuse}");
    assert_eq!(acuse["intento_id"], antes["intento_id"]);
    assert_eq!(acuse["hablante"], "LR");
    assert_eq!(acuse["pregunta"], PREGUNTA);
    assert!(acuse["respuesta"].as_str().unwrap().contains("hace dos días"));

    let (codigo_reenvio, reenvio) = preguntar(&cliente, &ruta, &cookie, CLAVE_FALLIDA).await;
    assert_eq!(codigo_reenvio, StatusCode::OK);
    assert_eq!(reenvio, acuse);
    let despues = recuperar(&cliente, &ruta, &cookie).await;
    let historial = despues["turnos"].as_array().unwrap();
    let coincidencias = historial.iter()
        .filter(|turno| turno["operacion_id"] == acuse["operacion_id"])
        .collect::<Vec<_>>();
    assert_eq!(coincidencias, [&acuse]);
    let antes = antes["turnos"].as_array().unwrap();
    assert_eq!(historial.len(), antes.len() + usize::from(codigo == StatusCode::CREATED));

    println!("EVIDENCIA {}", json!({
        "clave": CLAVE_FALLIDA,
        "primera_confirmacion": {"http": codigo.as_u16(), "acuse": acuse},
        "reenvio": {"http": codigo_reenvio.as_u16(), "acuse": reenvio},
        "turnos_antes": antes.iter().map(|turno| &turno["turno_id"]).collect::<Vec<_>>(),
        "turnos_despues": historial.iter().map(|turno| &turno["turno_id"]).collect::<Vec<_>>(),
        "pares_confirmados_para_la_operacion": coincidencias.len(),
    }));
}
