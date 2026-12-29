#![cfg(feature = "dobles-m02")]

mod fixtures;

use std::{path::Path, sync::{Arc, Mutex}};

use axum::{Json, Router, extract::State, http::{HeaderMap, StatusCode}, routing::{get, post}};
use fixtures::{Servidor, intento_lr, versiones_rubrica::{self, V1}};
use rusqlite::params;
use serde_json::{Value, json};
use sircle::{
    agentes::{mensajes::Agente, supervisor::Supervisor},
    app::{estado::Estado, router::router},
    modules::{entrevista::ollama::{DIGEST_MODELO, MODELO, Ollama}, evaluacion::trabajos},
    sqlite,
};
use tokio::net::TcpListener;

type Llamadas = Arc<Mutex<Vec<String>>>;

async fn inventario() -> Json<Value> {
    Json(json!({"models":[{"name":MODELO,"digest":DIGEST_MODELO}]}))
}

async fn marca() -> Json<Value> {
    Json(json!({
        "modelo":MODELO,
        "digest":DIGEST_MODELO,
        "generacion":"97bae062-17d1-44c5-90ba-ff31262edb99",
        "carga_sin_generacion":true
    }))
}

async fn evaluar(State(llamadas): State<Llamadas>, cabeceras: HeaderMap, Json(pedido): Json<Value>) -> Json<Value> {
    let operacion = cabeceras["x-sircle-operacion"].to_str().unwrap().to_owned();
    llamadas.lock().unwrap().push(operacion);

    let entrada: Value = serde_json::from_str(pedido["messages"][1]["content"].as_str().unwrap()).unwrap();
    let resultados: serde_json::Map<String, Value> = entrada["criterios"].as_array().unwrap().iter().map(|criterio| {
        let id = criterio["id"].as_str().unwrap().to_owned();
        (id, json!({
            "a":"La entrega de ensayo no registró esta actuación.",
            "e":[],
            "j":"omision",
            "x":"La copia conserva la actuación pendiente.",
            "m":"Registra la actuación y vincula una fuente propia."
        }))
    }).collect();

    Json(json!({
        "model":MODELO,
        "done":true,
        "done_reason":"stop",
        "prompt_eval_count":80,
        "prompt_eval_cached_count":0,
        "eval_count":12,
        "prompt_eval_duration":1,
        "eval_duration":1,
        "message":{"content":json!({"resultados":resultados}).to_string()}
    }))
}

#[tokio::test]
async fn t114_caida_reactivacion_y_retorno_confirman_una_evaluacion() {
    let mut servidor = Servidor::nuevo();
    let mut db = sqlite::abrir_existente(&servidor.db).unwrap();
    let rubrica = versiones_rubrica::cargar(&mut db, V1);
    sircle::modules::evaluacion::rubricas::habilitar_ensayo(&db, rubrica.id).unwrap();

    servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap().con_catalogo_ensayo());
    let alumno = versiones_rubrica::abrir(&servidor, intento_lr::ESTUDIANTE_LR, rubrica).await;
    intento_lr::resolver_pre(&servidor, &alumno.id);
    let ruta = format!("/api/intentos/{}", alumno.id);
    let revision: i64 = db.query_row("SELECT revision FROM intentos WHERE id=?1", [&alumno.id], |r| r.get(0)).unwrap();
    let rapida = servidor.peticion_con_revision("POST", &format!("{ruta}/turnos"), Some(&alumno.cookie), Some("t114-rapida"),
        Some(revision), Some(json!({"texto":"¿Cuándo empezó la disnea?"}))).await;
    assert_eq!(rapida.estado, StatusCode::CREATED, "la pregunta rápida sigue disponible sin motor");
    let lectura = servidor.consultar("GET", &ruta, Some(&alumno.cookie), None).await;
    assert_eq!(lectura.estado, StatusCode::OK, "la lectura segura sigue disponible durante la caída");
    assert_eq!(lectura.cuerpo["turnos"].as_array().unwrap().len(), 1);

    let medicion = servidor.peticion("POST", &format!("{ruta}/mediciones"), Some(&alumno.cookie), Some("t114-medicion"),
        Some(json!({"instrumento":"presion","accion":"toma_completa"}))).await;
    assert_eq!(medicion.estado, StatusCode::CREATED, "la medición segura sigue disponible sin motor");
    let guardar = servidor.peticion_con_revision("PUT", &format!("{ruta}/mediciones/{}/ficha", medicion.cuerpo["medicion_id"].as_str().unwrap()),
        Some(&alumno.cookie), Some("t114-guardar-medicion"), Some(medicion.cuerpo["revision"].as_i64().unwrap()), Some(json!({}))).await;
    assert_eq!(guardar.estado, StatusCode::OK, "la medición puede incorporarse a la ficha durante la caída");
    assert_eq!(guardar.cuerpo["en_ficha"], true);
    let apunte = servidor.peticion_con_revision("PUT", &format!("{ruta}/razonamiento"), Some(&alumno.cookie), Some("t114-apunte"),
        Some(guardar.cuerpo["revision"].as_i64().unwrap()), Some(json!({"revision_esperada":guardar.cuerpo["revision"],
            "apunte":"La medición de presión se registró durante la caída del motor."}))).await;
    assert_eq!(apunte.estado, StatusCode::OK, "el apunte se guarda sin motor");
    let lectura_actual = servidor.consultar("GET", &ruta, Some(&alumno.cookie), None).await;
    assert_eq!(lectura_actual.cuerpo["apuntes"].as_array().unwrap().len(), 1);
    assert_eq!(lectura_actual.estado, StatusCode::OK);
    assert_eq!(lectura_actual.cuerpo["ficha"]["hallazgos"].as_array().unwrap().len(), 1);

    let entrega = servidor.peticion("POST", &format!("{ruta}/entrega"), Some(&alumno.cookie), Some("t114-entrega"),
        Some(json!({"revision_esperada":lectura_actual.cuerpo["revision"]}))).await;
    assert_eq!(entrega.estado, StatusCode::CREATED);
    let entrega_id = entrega.cuerpo["entrega_id"].as_str().unwrap().to_owned();
    let app_sin_motor = Estado::con_base(servidor.db.clone()).unwrap();
    assert!(!trabajos::procesar_siguiente(&app_sin_motor).await.unwrap());
    assert_eq!(db.query_row("SELECT count(*) FROM evaluaciones", [], |r| r.get::<_, i64>(0)).unwrap(), 0,
        "la caída no genera una evaluación sin motor");

    let cierre_post = servidor.peticion("PUT", &format!("{ruta}/encuestas/post"), Some(&alumno.cookie), Some("t114-post"),
        Some(json!({"estado":"omitido"}))).await;
    assert_eq!(cierre_post.estado, StatusCode::OK, "el post se cierra durante la caída del motor");
    assert_eq!(cierre_post.cuerpo["estado"], "omitido");

    let llamadas = Llamadas::default();
    let doble = Router::new()
        .route("/api/tags", get(inventario))
        .route("/sircle/motor/preparado", get(marca))
        .route("/api/chat", post(evaluar))
        .with_state(llamadas.clone());
    let escucha = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", escucha.local_addr().unwrap());
    let tarea_doble = tokio::spawn(async move { axum::serve(escucha, doble).await.unwrap() });
    let supervisor = Supervisor::iniciar_controlado(Path::new(env!("CARGO_BIN_EXE_sircle")), &url).await.unwrap();
    // La fecha se adelanta en la fixture; el vigilante productivo realiza la transición.
    db.execute("UPDATE trabajos_evaluacion SET llegada_ms=unixepoch()*1000-241000 WHERE entrega_id=?1", [&entrega_id]).unwrap();
    let app_caida = Estado::con_base(servidor.db.clone()).unwrap().con_trabajadores(supervisor.clone());
    let vigilancia = tokio::spawn(trabajos::cola(app_caida));
    tokio::time::timeout(std::time::Duration::from_secs(8), async {
        loop {
            let manual: bool = db.query_row("SELECT manual FROM trabajos_evaluacion WHERE entrega_id=?1", [&entrega_id], |r| r.get(0)).unwrap();
            if manual { break; }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
    }).await.expect("el vigilante debe pasar el trabajo a manual al vencer el plazo");
    vigilancia.abort();
    let causa: String = db.query_row("SELECT ultimo_error FROM trabajos_evaluacion WHERE entrega_id=?1", [&entrega_id], |r| r.get(0)).unwrap();
    assert_eq!(causa, "motor_indisponible");
    assert_eq!(db.query_row("SELECT count(*) FROM evaluaciones", [], |r| r.get::<_, i64>(0)).unwrap(), 0);
    let app = Estado::con_base(servidor.db.clone()).unwrap().con_epoca_persistida().unwrap()
        .con_trabajadores(supervisor.clone())
        .con_ollama(Ollama::nueva(&url).unwrap());
    let vector = trabajos::vector_de_doble(&mut db, &entrega_id).unwrap();
    app.autorizar_vector_de_doble(Agente::Evaluador, &vector, 80).await.unwrap();
    servidor.app = router(app.clone());

    let (docente, _) = servidor.entrar("docente-demo").await;
    let ruta_reactivacion = format!("/api/entregas/{entrega_id}/reintentos");
    let reactivacion = servidor.peticion("POST", &ruta_reactivacion, Some(&docente), Some("t114-reactivar"),
        Some(json!({"ciclo":0,"motivo":"Caída controlada; doble local disponible"}))).await;
    assert_eq!(reactivacion.estado, StatusCode::OK, "el docente reactiva el ciclo tras verificar el doble");
    assert_eq!(reactivacion.cuerpo["ciclo"], 1);
    let (manual, ciclo): (bool, i64) = db.query_row(
        "SELECT manual,ciclo FROM trabajos_evaluacion WHERE entrega_id=?1", [&entrega_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    ).unwrap();
    assert_eq!((manual, ciclo), (false, 1));

    assert!(trabajos::procesar_siguiente(&app).await.unwrap(), "la cola procesa la entrega reactivada una vez");
    assert!(!trabajos::procesar_siguiente(&app).await.unwrap(), "no queda una segunda ejecución para la misma entrega");

    let (evaluacion_id, operacion_id): (String, String) = db.query_row(
        "SELECT id,operacion_id FROM evaluaciones WHERE entrega_id=?1", [&entrega_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    ).unwrap();
    let confirmadas: i64 = db.query_row(
        "SELECT count(*) FROM evaluaciones v
         JOIN revisiones_evaluacion r ON r.evaluacion_id=v.id AND r.revision=1
         JOIN trazas_evaluacion t ON t.evaluacion_id=v.id
         JOIN trabajos_evaluacion w ON w.entrega_id=v.entrega_id AND w.estado='terminado'
         JOIN ejecuciones x ON x.entrega_id=v.entrega_id AND x.toma_id=v.operacion_id
             AND x.clase='evaluacion' AND x.estado='confirmada'
         WHERE v.id=?1 AND v.operacion_id=?2", params![evaluacion_id, operacion_id], |r| r.get(0),
    ).unwrap();
    assert_eq!(confirmadas, 1, "revisión, traza, fin y entrega pertenecen a una sola confirmación");
    assert_eq!(llamadas.lock().unwrap().as_slice(), [operacion_id.as_str()], "el doble recibió una invocación");

    let lectura_evaluacion = servidor.consultar("GET", &format!("/api/evaluaciones/{evaluacion_id}"), Some(&docente), None).await;
    let traza = servidor.consultar("GET", &format!("/api/evaluaciones/{evaluacion_id}/traza"), Some(&docente), None).await;
    assert_eq!(lectura_evaluacion.estado, StatusCode::OK);
    assert_eq!(traza.estado, StatusCode::OK);
    assert_eq!(lectura_evaluacion.cuerpo["evaluacion_id"], evaluacion_id);
    assert_eq!(traza.cuerpo["evaluacion_id"], evaluacion_id);
    assert_eq!(reactivacion.cuerpo["entrega_id"], entrega_id, "el acuse docente conserva la entrega");

    supervisor.apagar().await;
    tarea_doble.abort();
}
