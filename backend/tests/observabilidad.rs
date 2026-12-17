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
    shared::trazas::Observador,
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

async fn recorrido(observar: bool) -> (Efectos, Vec<Value>) {
    let mut servidor = Servidor::nuevo();
    let (cookie, _) = servidor.entrar(intento_lr::ESTUDIANTE_LR).await;
    let ajena = servidor.entrar("estudiante-sin-asignacion").await.0;
    let alta = intento_lr::alta(&servidor, &cookie).await;
    let intento = alta.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor, intento);
    let ruta = format!("/api/intentos/{intento}/turnos");

    let llamadas = Arc::new(AtomicUsize::new(0));
    let chat = {
        let llamadas = llamadas.clone();
        post(move || {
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
    let eventos = Arc::new(Mutex::new(Vec::new()));
    let estado = Estado::con_base(servidor.db.clone()).unwrap().con_trabajadores(supervisor.clone());
    servidor.app = if observar {
        let eventos = eventos.clone();
        router(estado.con_observador(Observador::nuevo(move |e| eventos.lock().unwrap().push(e))))
    } else {
        router(estado)
    };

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
    let eventos = eventos.lock().unwrap().clone();
    (efectos, eventos)
}

#[tokio::test]
async fn observar_conserva_acuses_e_inferencia_y_sanea_datos() {
    let (sin, eventos_sin) = recorrido(false).await;
    let (con, eventos) = recorrido(true).await;
    assert_eq!(sin, con);
    assert_eq!(con.estados, [201, 200, 503, 503, 403]);
    assert_eq!((con.llamadas, con.turnos, con.trazas), (3, 1, 1));
    assert!(eventos_sin.is_empty());
    cotejar_eventos(&eventos);
    let json = serde_json::to_string(&eventos).unwrap();
    for reservado in [TEXTO, CLAVE, "sircle_sesion", "estudiante-lr"] {
        assert!(!json.contains(reservado));
    }
    assert!(eventos.iter().any(|e| e["etapa"] == "inferencia" && e["tokens_entrada"] == 15));
    assert!(eventos.iter().any(|e| e["etapa"] == "inferencia" && e["tokens_entrada"].is_null()));
    for etapa in ["ipc", "sqlite_escritura", "sqlite_commit", "commit_turno", "descarte"] {
        assert!(eventos.iter().any(|e| e["etapa"] == etapa), "{etapa}");
    }
    assert!(!eventos.iter().any(|e| matches!(e["etapa"].as_str(), Some("fifo" | "admision" | "permiso"))));
    let mut alterados = eventos.clone();
    alterados.retain(|e| e["etapa"] != "respuesta");
    assert!(std::panic::catch_unwind(|| cotejar_eventos(&alterados)).is_err());
    let mut conteos = std::collections::BTreeMap::new();
    for evento in &eventos {
        *conteos.entry(evento["etapa"].as_str().unwrap()).or_insert(0_u32) += 1;
    }
    println!("EVIDENCIA_M02 {}", json!({
        "estados": con.estados, "llamadas_doble": con.llamadas, "turnos": con.turnos, "trazas": con.trazas,
        "eventos_por_etapa": conteos, "paridad": true, "control_negativo_detectado": true,
    }));
}

fn cotejar_eventos(eventos: &[Value]) {
    let recibidas = eventos.iter().filter(|e| e["etapa"] == "recepcion").collect::<Vec<_>>();
    assert_eq!(recibidas.len(), 5);
    for inicial in recibidas {
        let id = inicial["id"].as_str().expect("correlación opaca");
        let respuestas = eventos.iter().filter(|e| e["etapa"] == "respuesta" && e["id"] == id).collect::<Vec<_>>();
        assert_eq!(respuestas.len(), 1);
        assert!(respuestas[0]["monotono_ns"].as_u64().unwrap() >= inicial["monotono_ns"].as_u64().unwrap());
    }
}
