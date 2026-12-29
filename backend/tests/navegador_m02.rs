#![cfg(feature = "dobles-m02")]

use std::{
    path::{Path, PathBuf},
    process::Stdio,
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::{
    Json, Router,
    extract::{Request, State},
    http::{Method, StatusCode},
    middleware::{self, Next},
    response::Response,
    routing::{get, post},
};
use serde_json::{Map, Value, json};
use sircle::{
    agentes::{mensajes::{Agente, Pregunta}, supervisor::Supervisor},
    app::{estado::Estado, router::router},
    modules::{
        entrevista::{hechos, ollama::{DIGEST_MODELO, MODELO, Ollama}},
        escenarios::importacion,
        evaluacion::trabajos,
        intentos::intento,
    },
    shared::contexto::Intercambio,
    sqlite,
};
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    net::TcpListener,
    process::Command,
    time::timeout,
};

type Llamadas = Arc<Mutex<Vec<Agente>>>;

async fn doble(State(llamadas): State<Llamadas>, Json(pedido): Json<Value>) -> Json<Value> {
    let criterios = &pedido["format"]["properties"]["resultados"]["properties"];
    let (agente, salida) = if let Some(criterios) = criterios.as_object() {
        let resultados: Map<_, _> = criterios.iter().map(|(id, esquema)| {
            let cita = esquema["properties"]["e"]["items"]["enum"].get(0);
            let citas: Vec<_> = cita.into_iter().cloned().collect();
            let juicio = if citas.is_empty() { "omision" } else { "acierto" };
            (id.clone(), json!({"a":"Se cotejó el registro.","e":citas,"j":juicio,
                "x":"El registro se limita a los actos documentados.","m":"Vincula el hallazgo con una decisión."}))
        }).collect();
        (Agente::Evaluador, json!({"resultados":resultados}))
    } else {
        (Agente::Lr, json!({"hecho_id":"lr-inicio"}))
    };
    llamadas.lock().unwrap().push(agente);
    Json(json!({"model":MODELO,"done":true,"done_reason":"stop","prompt_eval_count":80,"eval_count":12,
        "message":{"content":salida.to_string()}}))
}

#[derive(Clone)]
struct Banco {
    estado: Estado,
    base: PathBuf,
}

async fn preparar_siguiente(State(banco): State<Banco>, peticion: Request, siguiente: Next) -> Response {
    let ruta = peticion.uri().path();
    let accion = if peticion.method() == Method::POST {
        ruta.strip_prefix("/api/intentos/").and_then(|ruta| ruta.split_once('/'))
            .map(|(intento, accion)| (intento.to_owned(), accion.to_owned()))
    } else {
        None
    };
    let respuesta = siguiente.run(peticion).await;
    if respuesta.status() != StatusCode::CREATED { return respuesta; }
    if let Some((intento, accion)) = accion {
        match accion.as_str() {
            "turnos" => {
                if let Some(vector) = vector_tras_rapida(&banco.base, &intento) {
                    banco.estado.autorizar_vector_de_doble(Agente::Lr, &vector, 80).await.unwrap();
                }
            }
            "entrega" => {
                let vector = vector_de_evaluacion(&banco.base, &intento);
                banco.estado.autorizar_vector_de_doble(Agente::Evaluador, &vector, 80).await.unwrap();
                tokio::spawn(async move {
                    assert!(trabajos::procesar_siguiente(&banco.estado).await.unwrap());
                });
            }
            _ => {}
        }
    }
    respuesta
}

fn vector_tras_rapida(base: &Path, id: &str) -> Option<Pregunta> {
    let db = sqlite::abrir_existente(base).unwrap();
    let total: i64 = db.query_row("SELECT count(*) FROM turnos WHERE intento_id=?1", [id], |r| r.get(0)).unwrap();
    if total != 1 { return None; }
    let memoria = db.query_row("SELECT id,hablante,pregunta,respuesta FROM turnos WHERE intento_id=?1", [id],
        |r| Ok(Intercambio { turno_id:r.get(0)?, hablante:r.get(1)?, pregunta:r.get(2)?, respuesta:r.get(3)? })).unwrap();
    assert_eq!(memoria.pregunta, "¿Cuándo empezó la disnea?");
    let intento = intento::recuperar(&db, id, "estudiante-lr").unwrap();
    let candidatos = hechos::candidatos_lr(&db, &intento).unwrap();
    Some(Pregunta {
        texto:"¿Cuándo empezaste a notar que te faltaba el aire?".into(),
        candidatos:candidatos.iter().filter(|hecho| hecho.id == "lr-inicio").map(Into::into).collect(),
        memoria:vec![memoria],
    })
}

fn vector_de_evaluacion(base: &Path, intento: &str) -> impl serde::Serialize {
    let mut db = sqlite::abrir_existente(base).unwrap();
    let id: String = db.query_row("SELECT id FROM entregas WHERE intento_id=?1", [intento], |r| r.get(0)).unwrap();
    trabajos::vector_de_doble(&mut db, &id).unwrap()
}

#[tokio::test]
#[ignore = "Requiere Node, frontend compilado y SIRCLE_CHROMIUM"]
async fn navegador_rapida_contextual_y_evaluacion_con_permisos_de_un_solo_uso() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let chromium = std::env::var_os("SIRCLE_CHROMIUM").expect("Indica el navegador local en SIRCLE_CHROMIUM");
    let llamadas: Llamadas = Arc::default();
    let motor = Router::new()
        .route("/api/tags", get(|| async { Json(json!({"models":[{"name":MODELO,"digest":DIGEST_MODELO}]})) }))
        .route("/sircle/motor/preparado", get(|| async { Json(json!({"modelo":MODELO,"digest":DIGEST_MODELO,
            "generacion":"67bae062-17d1-44c5-90ba-ff31262edb99","carga_sin_generacion":true})) }))
        .route("/api/chat", post(doble)).with_state(llamadas.clone());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let motor = tokio::spawn(async move { axum::serve(listener, motor).await.unwrap() });
    let supervisor = Supervisor::iniciar_controlado(Path::new(env!("CARGO_BIN_EXE_sircle")), &url).await.unwrap();

    for (guion, esperadas) in [
        ("verificar-chat-integrado.mjs", &[Agente::Lr][..]),
        ("verificar-recorrido-modulo01.mjs", &[Agente::Lr, Agente::Evaluador][..]),
    ] {
        let temporal = tempfile::tempdir().unwrap();
        let base = temporal.path().join("pruebas.sqlite");
        importacion::preparar_con_material(&base, &raiz.join("dataset"), true, None).unwrap();
        let estado = Estado::con_base(base.clone()).unwrap().con_catalogo_ensayo().con_epoca_persistida().unwrap()
            .con_trabajadores(supervisor.clone()).con_ollama(Ollama::nueva(&url).unwrap());
        let app = router(estado.clone()).layer(middleware::from_fn_with_state(Banco { estado, base }, preparar_siguiente));
        let backend = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let puerto = backend.local_addr().unwrap().port();
        let backend = tokio::spawn(async move { axum::serve(backend, app).await.unwrap() });
        let scripts = raiz.join("frontend/scripts");
        let mut frontend = Command::new("node").arg(scripts.join("dev-integrado.mjs"))
            .env("SIRCLE_PUERTO_FRONTEND", "0").env("SIRCLE_PUERTO_BACKEND", puerto.to_string())
            .stdout(Stdio::piped()).kill_on_drop(true).spawn().unwrap();
        let mut salida = BufReader::new(frontend.stdout.take().unwrap()).lines();
        let primera_linea = timeout(Duration::from_secs(15), salida.next_line()).await.unwrap().unwrap().unwrap();
        let sitio = primera_linea.strip_prefix("Frontend integrado disponible en ").unwrap();
        let destino = std::env::var_os("SIRCLE_EVIDENCIA_NAVEGADOR").map(PathBuf::from)
            .unwrap_or_else(|| temporal.path().to_owned()).join(guion);
        let resultados = timeout(Duration::from_secs(90), Command::new("node").arg(scripts.join(guion)).arg(destino)
            .env("SIRCLE_MODULO", "02").env("SIRCLE_MODO_IA", "doble").env("SIRCLE_CHROMIUM", &chromium)
            .env("SIRCLE_MODULO01_URL", sitio).kill_on_drop(true).output()).await.unwrap().unwrap();
        assert!(resultados.status.success(), "{guion}: {}", String::from_utf8_lossy(&resultados.stderr));
        assert_eq!(llamadas.lock().unwrap().as_slice(), esperadas, "{guion}");
        println!("NAVEGADOR {guion}: {} despachos autorizados al doble", esperadas.len());
        llamadas.lock().unwrap().clear();
        frontend.kill().await.unwrap();
        backend.abort();
    }
    supervisor.apagar().await;
    motor.abort();
}
