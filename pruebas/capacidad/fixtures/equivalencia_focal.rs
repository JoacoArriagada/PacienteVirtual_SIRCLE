mod fixtures;

use std::sync::{Arc, Mutex, atomic::{AtomicUsize, Ordering}};
use std::path::Path;

use axum::{Json, Router, http::StatusCode, routing::{get, post}};
use fixtures::{Servidor, intento_lr};
use serde_json::{Value, json};
use sircle::{
    agentes::supervisor::Supervisor,
    app::{estado::Estado, router::router},
    modules::entrevista::ollama::{DIGEST_MODELO, MODELO},
};
use tokio::net::TcpListener;

const TEXTO: &str = "¿Desde cuándo te cuesta respirar? OBS-CLINICA";
const CLAVE: &str = "obs-clave-no-publicar";

#[derive(Debug, PartialEq)]
struct Efectos {
    estados: Vec<u16>,
    respuestas: Vec<Value>,
    llamadas: usize,
    turnos: u32,
    trazas: u32,
}

#[tokio::test]
async fn equivalencia_focal() {
    let mut servidor = Servidor::nuevo();
    let (cookie, _) = servidor.entrar(intento_lr::ESTUDIANTE_LR).await;
    let ajena = servidor.entrar("estudiante-sin-asignacion").await.0;
    let alta = intento_lr::alta(&servidor, &cookie).await;
    let intento = alta.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor, intento);
    let ruta = format!("/api/intentos/{intento}/turnos");

    let llamadas = Arc::new(AtomicUsize::new(0));
    let peticiones = Arc::new(Mutex::new(Vec::new()));
    let chat = {
        let peticiones = peticiones.clone();
        let llamadas = llamadas.clone();
        post(move |Json(peticion): Json<Value>| {
            peticiones.lock().unwrap().push(peticion);
            let llamada = llamadas.fetch_add(1, Ordering::SeqCst);
            async move {
                match llamada {
                    0 => (StatusCode::OK, Json(json!({"model":MODELO, "done":true,
                        "message":{"content":"{\"hecho_id\":\"lr-inicio\"}"},
                        "prompt_eval_count":15, "prompt_eval_duration":1200, "eval_count":3, "eval_duration":700}))),
                    1 => (StatusCode::OK, Json(json!({"model":MODELO, "done":true,
                        "message":{"content":"{\"hecho_id\":\"fuera-de-candidatos\"}"}}))),
                    _ => (StatusCode::SERVICE_UNAVAILABLE, Json(json!({"error":TEXTO}))),
                }
            }
        })
    };
    let motor = Router::new()
        .route("/api/tags", get(|| async { Json(json!({"models":[{"name":MODELO, "digest":DIGEST_MODELO}]})) }))
        .route("/api/chat", chat);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let motor = tokio::spawn(async move { axum::serve(listener, motor).await.unwrap() });
    let supervisor = Supervisor::iniciar(Path::new(env!("CARGO_BIN_EXE_sircle")), &url).await.unwrap();
    let estado = Estado::con_base(servidor.db.clone()).unwrap().con_trabajadores(supervisor.clone());
    // OBSERVADOR_DE_ENSAYO
    servidor.app = router(estado);

    let mut estados = Vec::new();
    let mut respuestas = Vec::new();
    for (cookie, clave) in [(&cookie, CLAVE), (&cookie, CLAVE), (&cookie, "obs-descarte"),
        (&cookie, "obs-error"), (&ajena, CLAVE)] {
        let res = servidor.peticion("POST", &ruta, Some(cookie), Some(clave),
            Some(json!({"texto": TEXTO}))).await;
        estados.push(res.estado.as_u16());
        let mut cuerpo = res.cuerpo;
        if let Some(objeto) = cuerpo.as_object_mut() {
            for campo in ["turno_id", "intento_id", "operacion_id", "momento"] {
                objeto.remove(campo);
            }
        }
        respuestas.push(cuerpo);
    }
    let db = sircle::sqlite::abrir_existente(&servidor.db).unwrap();
    let cuenta = |sql| db.query_row(sql, [], |r| r.get::<_, u32>(0)).unwrap();
    let efectos = Efectos { estados, respuestas, llamadas: llamadas.load(Ordering::SeqCst),
        turnos: cuenta("SELECT count(*) FROM turnos"), trazas: cuenta("SELECT count(*) FROM trazas_turno") };
    supervisor.apagar().await;
    motor.abort();
    drop(servidor);
    assert_eq!(efectos.estados, [201, 200, 503, 503, 403]);
    assert_eq!((efectos.llamadas, efectos.turnos, efectos.trazas), (3, 1, 1));
    println!("EQUIVALENCIA_M02 {}", json!({
        "estados": efectos.estados, "respuestas": efectos.respuestas,
        "llamadas": efectos.llamadas, "turnos": efectos.turnos, "trazas": efectos.trazas,
        "peticiones_motor": *peticiones.lock().unwrap(),
    }));
}
