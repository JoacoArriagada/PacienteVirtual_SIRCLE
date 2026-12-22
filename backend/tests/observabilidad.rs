mod fixtures;

use std::sync::{Arc, Mutex, atomic::{AtomicUsize, Ordering}};
use std::path::Path;

use axum::{Json, Router, http::StatusCode, routing::{get, post}};
use fixtures::{Servidor, intento_lr};
use rusqlite::OptionalExtension;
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
    traza_denegada: Option<Value>,
    traza_docente: Option<Value>,
}

async fn recorrido(observar: bool) -> (Efectos, Vec<Value>) {
    recorrido_con_texto(observar, TEXTO, false).await
}

async fn recorrido_con_texto(observar: bool, texto: &str, consultar_traza_denegada: bool) -> (Efectos, Vec<Value>) {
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
    for (indice, (cookie, clave)) in [(&cookie, CLAVE), (&cookie, CLAVE), (&cookie, "obs-descarte"),
        (&cookie, "obs-error"), (&ajena, CLAVE)].into_iter().enumerate() {
        // El cuerpo con los testigos solo se envía en la petición no autorizada:
        // debe ser rechazado sin convertirse en salida persistida ni en traza docente.
        let texto_peticion = if indice == 4 { texto } else { TEXTO };
        let res = servidor.peticion("POST", &ruta, Some(cookie), Some(clave),
            Some(json!({"texto": texto_peticion}))).await;
        estados.push(res.estado.as_u16());
        let mut cuerpo = res.cuerpo;
        if !consultar_traza_denegada {
            if let Some(objeto) = cuerpo.as_object_mut() {
                for campo in ["turno_id", "intento_id", "operacion_id", "momento"] {
                    objeto.remove(campo);
                }
            }
        }
        respuestas.push(cuerpo);
    }
    let db = sircle::sqlite::abrir_existente(&servidor.db).unwrap();
    let cuenta = |sql| db.query_row(sql, [], |r| r.get::<_, u32>(0)).unwrap();
    let traza_denegada = if consultar_traza_denegada {
        let turno = db.query_row(
            "SELECT t.id FROM turnos t JOIN trazas_turno tr ON tr.turno_id=t.id WHERE t.intento_id=?1",
            [intento], |r| r.get::<_,String>(0),
        ).optional().unwrap();
        let turno = if let Some(turno) = turno {
            turno
        } else {
            let rapida = servidor.peticion("POST", &ruta, Some(&cookie), Some("chk090-traza"),
                Some(json!({"texto":"¿Cuándo empezó la disnea?"}))).await;
            assert_eq!(rapida.estado, StatusCode::CREATED, "el control rápido debe aportar una traza sintética");
            respuestas.push(rapida.cuerpo);
            db.query_row(
                "SELECT t.id FROM turnos t JOIN trazas_turno tr ON tr.turno_id=t.id WHERE t.intento_id=?1",
                [intento], |r| r.get::<_,String>(0),
            ).unwrap()
        };
        let ruta_traza = format!("{ruta}/{turno}/traza");
        let respuesta = servidor.consultar("GET", &ruta_traza, Some(&cookie), None).await;
        let denegada = json!({"http":respuesta.estado.as_u16(),"cuerpo":respuesta.cuerpo});
        let (docente, _) = servidor.entrar("docente-demo").await;
        let respuesta_docente = servidor.consultar("GET", &ruta_traza, Some(&docente), None).await;
        Some((denegada, json!({"http":respuesta_docente.estado.as_u16(),"cuerpo":respuesta_docente.cuerpo})))
    } else {
        None
    };
    let (traza_denegada, traza_docente) = traza_denegada
        .map(|(denegada, docente)| (Some(denegada), Some(docente)))
        .unwrap_or((None, None));
    let efectos = Efectos { estados, respuestas, llamadas: llamadas.load(Ordering::SeqCst),
        turnos: cuenta("SELECT count(*) FROM turnos"), trazas: cuenta("SELECT count(*) FROM trazas_turno"),
        traza_denegada, traza_docente };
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

#[tokio::test]
async fn chk090_busca_los_ocho_testigos_en_entrada_salida_traza_y_registros() {
    let testigos: Value = serde_json::from_str(include_str!("../../frontend/tests/fixtures/reserva-publica.json")).unwrap();
    let testigos = testigos.as_object().unwrap();
    assert_eq!(testigos.len(), 8);
    let valores = testigos.values().map(|v| v.as_str().unwrap()).collect::<Vec<_>>();
    let entrada = format!("{TEXTO} {}", valores.join(" | "));
    for valor in &valores { assert!(entrada.contains(valor)); }

    let (efectos, eventos) = recorrido_con_texto(true, &entrada, true).await;
    assert_eq!(efectos.estados, [201, 200, 503, 503, 403]);
    assert_eq!((efectos.llamadas, efectos.turnos, efectos.trazas), (3, 1, 1));
    let traza = efectos.traza_denegada.expect("respuesta de traza no autorizada");
    assert_eq!(traza["http"], 403);
    let traza_docente = efectos.traza_docente.expect("respuesta de traza autorizada");
    assert_eq!(traza_docente["http"], 200);

    let salidas_revisadas = efectos.respuestas.len();
    let registros_observados = eventos.len();
    let exportado = serde_json::to_string(&json!({"salidas":efectos.respuestas,"traza_estudiante":traza,"registros":eventos})).unwrap();
    for (nombre, valor) in testigos {
        assert!(!exportado.contains(valor.as_str().unwrap()), "CHK090 encontró testigo en salida/traza/registro: {nombre}");
    }
    let traza_docente = traza_docente["cuerpo"].to_string();
    for (nombre, valor) in testigos {
        if nombre != "traza" {
            assert!(!traza_docente.contains(valor.as_str().unwrap()), "CHK090 encontró testigo no autorizado en traza docente: {nombre}");
        }
    }
    assert!(traza_docente.contains(testigos["traza"].as_str().unwrap()), "el control necesita una traza docente autorizada como positivo");
    println!("EVIDENCIA_CHK090 {}", json!({
        "testigos_sinteticos":testigos.len(), "entradas_con_testigos":1,
        "salidas_revisadas":salidas_revisadas, "traza_estudiante":403, "traza_docente":200,
        "coincidencias_no_autorizadas":0, "marcador_traza_docente_autorizado":true,
        "registros_observados":registros_observados,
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
