// Copy to backend/tests/p36_router.rs in one isolated arm checkout.
// This is intentionally not registered in the shared working checkout.
mod fixtures;

use std::{path::Path, sync::{Arc, Mutex}};

use axum::{Json, Router, http::StatusCode, routing::{get, post}};
use fixtures::{Servidor, intento_lr};
use rusqlite::params;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sircle::{
    agentes::mensajes::{Agente, Pregunta},
    app::{estado::Estado, router::router},
    modules::entrevista::ollama::{DIGEST_MODELO, MODELO, Ollama},
    shared::contexto::{self, Intercambio},
    agentes::supervisor::Supervisor,
    sqlite,
};
use tokio::net::TcpListener;

#[derive(Clone, Copy)]
struct Caso {
    actor: &'static str,
    actividad: &'static str,
    agente: &'static str,
    caso: &'static str,
    voz: &'static str,
    pregunta: &'static str,
    respuesta_seed: &'static str,
    hecho: &'static str,
    id_seed: &'static str,
    source_sha256: &'static str,
}

const LR: Caso = Caso {
    actor: "LR", actividad: "lr-ensayo", agente: "lr", caso: "P01", voz: "LR",
    pregunta: "¿Desde cuándo tiene esa falta de aire que comentó?",
    respuesta_seed: "Empecé a notar que me faltaba el aire hace dos días.",
    hecho: "lr-inicio", id_seed: "P-SEED-LR-01",
    source_sha256: "d8f99a42e1d27ccef03a8d3056360635f2a58a313ea1d506c5c7a60ea634befb",
};
const NANNU: Caso = Caso {
    actor: "Nannu", actividad: "nannu-ensayo", agente: "nannu", caso: "P02", voz: "Nannu",
    pregunta: "¿En qué lado está ese dolor de pecho que mencionó?",
    respuesta_seed: "Me duele el lado derecho del pecho cuando respiro.",
    hecho: "p02-dolor", id_seed: "P-SEED-NANNU-01",
    source_sha256: "2d66213b06e33e3263043d252fcebbde478904e10b7be743e0574431ac3821cb",
};
const DAN: Caso = Caso {
    actor: "Dan Sparks", actividad: "dan-ensayo", agente: "dan_sparks", caso: "P03", voz: "Dan Sparks",
    pregunta: "¿Qué actividad estaba haciendo cuando empezó la falta de aire que mencionó?",
    respuesta_seed: "Me empezó a faltar el aire hace cuatro horas, mientras trabajaba en el jardín.",
    hecho: "p03-inicio", id_seed: "P-SEED-DAN-01",
    source_sha256: "1d2894f6a9e8da0f4cbbf4d0a0d2f03f0e20483cb1eb2a98ebc03b4c0bf1a257",
};

#[tokio::test]
async fn p36_consulta_router_con_seed_aislado_y_doble_local() {
    let arm = std::env::var("SIRCLE_P36_ARM").expect("fija SIRCLE_P36_ARM=A0|A|B");
    assert!(matches!(arm.as_str(), "A0" | "A" | "B"));
    let observadas = Arc::new(Mutex::new(Vec::<Value>::new()));
    let arm_http = arm.clone();
    let motor = {
        let observadas = observadas.clone();
        Router::new()
            .route("/api/tags", get(|| async {
                Json(json!({"models":[{"name":MODELO,"digest":DIGEST_MODELO}]}))
            }))
            .route("/sircle/motor/preparado", get(|| async {
                Json(json!({"generacion":"00000000-0000-4000-8000-000000000036",
                    "modelo":MODELO,"digest":DIGEST_MODELO,"carga_sin_generacion":true,
                    "instancia":"000000000036"}))
            }))
            .route("/_sircle/ensayo/doble", get(|| async { Json(json!({"modo":"doble"})) }))
            .route("/api/chat", post(move |Json(request): Json<Value>| {
                let observadas = observadas.clone();
                let arm = arm_http.clone();
                async move {
                    let payload: Value = serde_json::from_str(
                        request["messages"][1]["content"].as_str().expect("mensaje user JSON"),
                    ).expect("payload JSON");
                    let question = payload["pregunta"].as_str().unwrap_or_default();
                    let spec = match question {
                        q if q == LR.pregunta => LR,
                        q if q == NANNU.pregunta => NANNU,
                        q if q == DAN.pregunta => DAN,
                        _ => panic!("consulta fuera del manifiesto P36: {question}"),
                    };
                    assert_eq!(payload["destinatario"], spec.voz);
                    let candidatos: Vec<String> = payload["candidatos"].as_array().unwrap().iter()
                        .map(|candidato| candidato["id"].as_str().unwrap().to_owned()).collect();
                    assert!(candidatos.iter().any(|id| id == spec.hecho), "{candidatos:?}");
                    if arm == "B" { assert_eq!(candidatos, vec![spec.hecho.to_owned()]); }
                    let memoria: Vec<Intercambio> = serde_json::from_value(
                        payload["intercambios_confirmados"].clone(),
                    ).unwrap();
                    assert_eq!(memoria.len(), 1);
                    assert_eq!(memoria[0].turno_id, spec.id_seed);
                    assert_eq!(memoria[0].hablante, spec.voz);
                    assert_eq!(memoria[0].pregunta, seed_question(spec.actor));
                    assert_eq!(memoria[0].respuesta, spec.respuesta_seed);
                    observadas.lock().unwrap().push(json!({
                        "arm":arm,"actor":spec.actor,"pregunta":question,
                        "candidatos":candidatos,"seed_match":true,
                    }));
                    Json(json!({"model":MODELO,"done":true,"done_reason":"stop",
                        "prompt_eval_count":80,"eval_count":5,"total_duration":1_000_000,
                        "load_duration":0,
                        "message":{"content":json!({"hecho_id":spec.hecho}).to_string()}}))
                }
            }))
    };
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let http = tokio::spawn(async move { axum::serve(listener, motor).await.unwrap() });
    let supervisor = Supervisor::iniciar_controlado(Path::new(env!("CARGO_BIN_EXE_sircle")), &url).await.unwrap();

    let mut total = 0;
    for ciclo in (3..=36).step_by(3) {
        for spec in [LR, NANNU, DAN] {
            // Each slot owns a fresh imported database and attempt. The ID and
            // seed text are fixed so the three arm runs are directly mappable.
            let mut servidor = Servidor::nuevo();
            let db = sqlite::abrir_existente(&servidor.db).unwrap();
            db.execute("UPDATE actividades SET habilitada=1 WHERE id=?1", [spec.actividad]).unwrap();
            db.execute("INSERT OR IGNORE INTO asignaciones VALUES (?1,'estudiante-lr','docente-demo')",
                [spec.actividad]).unwrap();
            drop(db);
            let estado = Estado::con_base(servidor.db.clone()).unwrap()
                .con_catalogo_ensayo()
                .con_epoca_persistida().unwrap()
                .con_trabajadores(supervisor.clone())
                .con_ollama(Ollama::nueva(&url).unwrap());
            servidor.app = router(estado.clone());
            let (cookie, _) = servidor.entrar("estudiante-lr").await;
            let alta = servidor.peticion("POST", "/api/intentos", Some(&cookie),
                Some(&format!("p36-alta-{ciclo}-{}", spec.agente)),
                Some(json!({"actividad_id":spec.actividad}))).await;
            assert_eq!(alta.estado, StatusCode::CREATED, "{} ciclo {ciclo}: {:?}", spec.actor, alta.cuerpo);
            let intento_id = alta.cuerpo["intento_id"].as_str().unwrap().to_owned();
            intento_lr::resolver_pre(&servidor, &intento_id);
            let vigente = {
                let db = sqlite::abrir_existente(&servidor.db).unwrap();
                let intento = sircle::modules::intentos::intento::recuperar(&db, &intento_id, "estudiante-lr").unwrap();
                let bytes: Vec<u8> = db.query_row(
                    "SELECT r.contenido FROM hechos h JOIN revisiones_fuente r ON r.id=h.revision_fuente_id
                     WHERE h.escenario_id=?1 AND h.version_clinica_id=(
                       SELECT id FROM versiones_clinicas WHERE escenario_id=?1 AND version=?2
                     ) AND h.id=?3",
                    params![intento.caso, intento.version_caso, spec.hecho], |row| row.get(0),
                ).unwrap();
                assert_eq!(format!("{:x}", Sha256::digest(&bytes)), spec.source_sha256);
                intento
            };
            assert_eq!(vigente.caso, spec.caso);
            assert_eq!(vigente.fase, "inicial");
            seed(&servidor, &vigente, spec);
            let vector = {
                let db = sqlite::abrir_existente(&servidor.db).unwrap();
                let previo = contexto::entrevista(&db, &vigente, agente(spec.agente), spec.voz).unwrap();
                Pregunta {
                    texto: spec.pregunta.into(),
                    candidatos: previo.candidatos.iter().filter(|hecho| hecho.id == spec.hecho).map(Into::into).collect(),
                    memoria: previo.memoria,
                }
            };
            estado.autorizar_vector_de_doble(agente(spec.agente), &vector, 80).await.unwrap();
            let route = format!("/api/intentos/{intento_id}/turnos");
            let response = servidor.peticion("POST", &route, Some(&cookie),
                Some(&format!("p36-offer-{ciclo}-{}", spec.agente)),
                Some(json!({"texto":spec.pregunta}))).await;
            assert_eq!(response.estado, StatusCode::CREATED,
                "{} ciclo {ciclo}: {:?}", spec.actor, response.cuerpo);
            assert_eq!(response.cuerpo["agente"], spec.agente);
            assert_eq!(response.cuerpo["hablante"], spec.voz);
            assert_eq!(response.cuerpo["tipo_respuesta"], "hecho");
            assert_eq!(response.cuerpo["respuesta"], spec.respuesta_seed);
            let turno_id = response.cuerpo["turno_id"].as_str().unwrap();
            let db = sqlite::abrir_existente(&servidor.db).unwrap();
            let (guardada, traza): (String, String) = db.query_row(
                "SELECT t.respuesta,z.detalle FROM turnos t JOIN trazas_turno z ON z.turno_id=t.id WHERE t.id=?1",
                [turno_id], |row| Ok((row.get(0)?,row.get(1)?)),
            ).unwrap();
            assert_eq!(guardada, spec.respuesta_seed);
            assert_eq!(serde_json::from_str::<Value>(&traza).unwrap()["hecho"]["id"], spec.hecho);
            if arm == "B" {
                let ref_order: i64 = db.query_row(
                    "SELECT orden_antecedente FROM referencias_turno WHERE intento_id=?1 AND orden=(SELECT orden FROM turnos WHERE id=?2) AND posicion=1",
                    params![intento_id, turno_id], |row| row.get(0),
                ).unwrap();
                assert_eq!(ref_order, 1);
            }
            total += 1;
            println!("P36_ROUTER_CASE {}", json!({"arm":arm,"cycle":ciclo,"actor":spec.actor,
                "case":spec.caso,"fact":spec.hecho,"source_sha256":spec.source_sha256,
                "status":response.estado.as_u16(),"persisted":true}));
        }
    }
    assert_eq!(total, 36);
    assert_eq!(observadas.lock().unwrap().len(), 36);
    supervisor.apagar().await;
    http.abort();
}

fn seed_question(actor: &str) -> &'static str {
    match actor {
        "LR" => "¿Desde cuándo comenzó la falta de aire?",
        "Nannu" => "¿Qué dolor sientes cuando respiras?",
        "Dan Sparks" => "¿Hace cuánto comenzó la dificultad para respirar?",
        _ => unreachable!(),
    }
}

fn agente(id: &str) -> Agente {
    match id {
        "lr" => Agente::Lr,
        "nannu" => Agente::Nannu,
        "dan_sparks" => Agente::DanSparks,
        _ => unreachable!(),
    }
}

fn seed(servidor: &Servidor, intento: &sircle::modules::intentos::intento::Intento, caso: Caso) {
    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    let orden: i64 = db.query_row("SELECT coalesce(max(orden),0)+1 FROM turnos WHERE intento_id=?1",
        [&intento.intento_id], |row| row.get(0)).unwrap();
    assert_eq!(orden, 1);
    db.execute(
        "INSERT INTO turnos (id,intento_id,orden,agente,hablante,pregunta,respuesta,tipo_respuesta,operacion_id,revision,fase)
         VALUES (?1,?2,?3,?4,?5,?6,?7,'hecho',?1,1,'inicial')",
        params![caso.id_seed,intento.intento_id,orden,caso.agente,caso.voz,
            seed_question(caso.actor),caso.respuesta_seed],
    ).unwrap();
    if std::env::var("SIRCLE_P36_ARM").as_deref() == Ok("B") {
        let version = db.query_row("SELECT version_caso_id FROM intentos WHERE id=?1", [&intento.intento_id],
            |row| row.get::<_,i64>(0)).unwrap();
        db.execute(
            "INSERT INTO referencias_turno (intento_id,orden,posicion,version_clinica_id,fase_hecho,hablante_hecho,hecho_id)
             VALUES (?1,?2,0,?3,'inicial',?4,?5)",
            params![intento.intento_id,orden,version,caso.voz,caso.hecho],
        ).unwrap();
    }
}
