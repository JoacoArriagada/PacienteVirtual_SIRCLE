mod fixtures;

use std::{
    path::Path,
    sync::{Arc, atomic::{AtomicUsize, Ordering}},
    time::Duration,
};

use axum::{Json, Router, body::Body, extract::State, http::{Request, StatusCode, header}, routing::{get, post}};
use fixtures::{Servidor, intento_lr};
use serde_json::{Value, json};
use sircle::{
    agentes::supervisor::Supervisor,
    app::{estado::Estado, router::router},
    modules::entrevista::ollama::{DIGEST_MODELO, MODELO},
    sqlite,
};
use tokio::{net::TcpListener, sync::Notify, time::{sleep, timeout}};
use tower::ServiceExt;

#[derive(Default)]
struct Motor {
    fallar_segunda: bool,
    consultas: AtomicUsize,
    recibida: Notify,
    liberar: Notify,
}

async fn chat(State(motor): State<Arc<Motor>>) -> (StatusCode, Json<Value>) {
    let llamada = motor.consultas.fetch_add(1, Ordering::SeqCst);
    if llamada == 0 {
        motor.recibida.notify_one();
        motor.liberar.notified().await;
    }
    if llamada == 1 && motor.fallar_segunda {
        return (StatusCode::SERVICE_UNAVAILABLE, Json(json!({"error":"fallo de prueba"})));
    }
    (StatusCode::OK, Json(json!({
        "model": MODELO, "done": true, "message": {"content":r#"{"hecho_id":"lr-inicio"}"#},
    })))
}

#[tokio::test]
async fn un_turno_en_curso_se_confirma_una_vez_y_la_clave_fallida_admite_reintento() {
    let mut servidor = Servidor::nuevo();
    let (cookie, _) = servidor.entrar(intento_lr::ESTUDIANTE_LR).await;
    let alta = intento_lr::alta(&servidor, &cookie).await;
    let intento = alta.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor, intento);
    let ruta = format!("/api/intentos/{intento}/turnos");
    let motor = Arc::new(Motor { fallar_segunda: true, ..Motor::default() });
    let ollama = Router::new()
        .route("/api/tags", get(|| async { Json(json!({"models":[{"name": MODELO, "digest": DIGEST_MODELO}]})) }))
        .route("/api/chat", post(chat))
        .with_state(motor.clone());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let http = tokio::spawn(async move { axum::serve(listener, ollama).await.unwrap() });
    let supervisor = Supervisor::iniciar(Path::new(env!("CARGO_BIN_EXE_sircle")), &url).await.unwrap();
    servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap().con_trabajadores(supervisor.clone()));
    let servidor = Arc::new(servidor);

    let texto = json!({"texto":"¿Desde cuándo te cuesta respirar?"});
    let diferente = json!({"texto":"¿Qué te duele?"});
    let inicial = {
        let (servidor, ruta, cookie, texto) = (servidor.clone(), ruta.clone(), cookie.clone(), texto.clone());
        tokio::spawn(async move { servidor.peticion("POST", &ruta, Some(&cookie), Some("mismo-turno"), Some(texto)).await })
    };
    timeout(Duration::from_secs(10), motor.recibida.notified()).await.unwrap();
    let enviar = |clave, texto| servidor.peticion("POST", &ruta, Some(&cookie), Some(clave), Some(texto));
    let pendiente = timeout(Duration::from_secs(5), enviar("mismo-turno", texto.clone())).await.unwrap();
    assert_eq!(pendiente.estado, StatusCode::ACCEPTED);
    assert_eq!(pendiente.cabeceras[header::RETRY_AFTER], "1");
    assert_eq!(pendiente.cuerpo["estado"], "en_curso");
    assert!(pendiente.cuerpo["operacion_id"].as_str().is_some());
    let competidora = timeout(Duration::from_secs(5), enviar("otra-clave", texto.clone())).await.unwrap();
    assert_eq!(competidora.estado, StatusCode::CONFLICT);
    assert_eq!(motor.consultas.load(Ordering::SeqCst), 1);
    assert_eq!(enviar("mismo-turno", diferente.clone()).await.estado, StatusCode::CONFLICT);
    let medicion = servidor.peticion("POST", &format!("/api/intentos/{intento}/mediciones"), Some(&cookie),
        Some("mismo-turno"), Some(json!({"instrumento":"presion","accion":"toma_completa"}))).await;
    assert_eq!(medicion.estado, StatusCode::CONFLICT);
    let competidora = servidor.peticion("POST", &format!("/api/intentos/{intento}/mediciones"), Some(&cookie),
        Some("medicion-competidora"), Some(json!({"instrumento":"presion","accion":"toma_completa"}))).await;
    assert_eq!(competidora.estado, StatusCode::CONFLICT);
    let sin_sesion = servidor.peticion("POST", &ruta, None, Some("mismo-turno"), Some(texto.clone())).await;
    assert_eq!(sin_sesion.estado, StatusCode::UNAUTHORIZED);

    inicial.abort();
    assert!(inicial.await.is_err());
    assert_eq!(enviar("mismo-turno", texto.clone()).await.estado, StatusCode::ACCEPTED);
    motor.liberar.notify_one();
    let confirmado = timeout(Duration::from_secs(10), async {
        loop {
            let respuesta = enviar("mismo-turno", texto.clone()).await;
            if respuesta.estado != StatusCode::ACCEPTED {
                break respuesta;
            }
            sleep(Duration::from_millis(20)).await;
        }
    }).await.unwrap();
    assert_eq!(confirmado.estado, StatusCode::OK);
    assert_eq!(confirmado.cuerpo["operacion_id"], pendiente.cuerpo["operacion_id"]);
    assert_eq!(motor.consultas.load(Ordering::SeqCst), 1);
    let id_publico = confirmado.cuerpo["operacion_id"].as_str().unwrap();
    let estado = format!("/api/intentos/{intento}/operacion?operacion_id={id_publico}");
    let lectura = servidor.consultar("GET", &estado, Some(&cookie), None).await;
    assert_eq!(lectura.estado, StatusCode::OK);
    assert_eq!(lectura.cuerpo, confirmado.cuerpo);
    let ajena = servidor.entrar("estudiante-sin-asignacion").await.0;
    assert_eq!(servidor.consultar("GET", &estado, Some(&ajena), None).await.estado, StatusCode::FORBIDDEN);
    assert_eq!(servidor.consultar("POST", &estado, Some(&cookie), None).await.estado, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(motor.consultas.load(Ordering::SeqCst), 1);

    assert_eq!(enviar("recuperar-turno", texto.clone()).await.estado, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(enviar("recuperar-turno", diferente).await.estado, StatusCode::CONFLICT);
    let recuperado = enviar("recuperar-turno", texto.clone()).await;
    assert_eq!(recuperado.estado, StatusCode::CREATED);
    assert_eq!(enviar("recuperar-turno", texto).await.cuerpo, recuperado.cuerpo);
    assert_eq!(motor.consultas.load(Ordering::SeqCst), 3);

    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    let cuenta = |sql| db.query_row(sql, [], |fila| fila.get::<_, usize>(0)).unwrap();
    assert_eq!(cuenta("SELECT count(*) FROM turnos"), 2);
    assert_eq!(cuenta("SELECT count(*) FROM trazas_turno"), 2);
    assert_eq!(cuenta("SELECT count(*) FROM ejecuciones e JOIN turnos t ON t.operacion_id=e.operacion_id
        JOIN trazas_turno tr ON tr.turno_id=t.id JOIN operaciones o ON o.ambito=t.intento_id
          AND json_extract(o.respuesta,'$.turno_id')=t.id
        WHERE e.estado='confirmada' AND e.fin_ms IS NOT NULL AND e.revision+1=t.revision"), 2);
    assert_eq!(cuenta("SELECT count(*) FROM ejecuciones WHERE estado='resuelta' AND fin_ms IS NOT NULL"), 1);
    let lista = format!("/api/intentos/{intento}/operaciones?limite=1");
    let primera_pagina = servidor.consultar("GET", &lista, Some(&cookie), None).await;
    assert_eq!(primera_pagina.estado, StatusCode::OK);
    let cursor = primera_pagina.cuerpo["siguiente"].as_str().unwrap();
    let siguiente = servidor.consultar("GET", &format!("{lista}&despues_de={cursor}"), Some(&cookie), None).await;
    assert_eq!(siguiente.estado, StatusCode::OK);
    assert_ne!(primera_pagina.cuerpo["operaciones"][0]["operacion_id"], siguiente.cuerpo["operaciones"][0]["operacion_id"]);
    assert_eq!(siguiente.cuerpo["operaciones"][0]["estado"], "confirmada");
    supervisor.apagar().await;
    http.abort();
}

#[tokio::test]
async fn dos_reenvios_de_la_ruta_rapida_convergen_en_un_solo_turno_sin_motor() {
    let mut servidor = Servidor::nuevo();
    servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap().con_catalogo_ensayo());
    let (cookie, _) = servidor.entrar(intento_lr::ESTUDIANTE_LR).await;
    let alta = intento_lr::alta(&servidor, &cookie).await;
    let intento = alta.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor, intento);
    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    let revision: i64 = db.query_row("SELECT revision FROM intentos WHERE id=?1", [intento], |r| r.get(0)).unwrap();
    let ruta = format!("/api/intentos/{intento}/turnos");
    let cuerpo = json!({"texto":"¿Cuándo empezó la disnea?"});
    let enviar = || servidor.peticion_con_revision("POST", &ruta, Some(&cookie), Some("t067-rapida"),
        Some(revision), Some(cuerpo.clone()));
    let (uno, dos) = tokio::join!(enviar(), enviar());
    assert!(matches!(uno.estado, StatusCode::CREATED | StatusCode::OK | StatusCode::ACCEPTED));
    assert!(matches!(dos.estado, StatusCode::CREATED | StatusCode::OK | StatusCode::ACCEPTED));
    assert!(uno.estado == StatusCode::CREATED || dos.estado == StatusCode::CREATED);
    let finalizado = enviar().await;
    assert_eq!(finalizado.estado, StatusCode::OK);
    assert!(finalizado.cuerpo["respuesta"].as_str().unwrap().contains("hace dos días"));
    let contextual = servidor.peticion("POST", &ruta, Some(&cookie), Some("t067-contextual"),
        Some(json!({"texto":"¿Cuándo empezaste a notar que te faltaba el aire?"}))).await;
    assert_eq!(contextual.estado, StatusCode::SERVICE_UNAVAILABLE);
    let turnos: i64 = db.query_row("SELECT count(*) FROM turnos WHERE intento_id=?1", [intento], |r| r.get(0)).unwrap();
    let envios: i64 = db.query_row("SELECT count(*) FROM ejecuciones WHERE generacion_canal IS NOT NULL", [], |r| r.get(0)).unwrap();
    assert_eq!((turnos, envios), (1, 0));
}

#[tokio::test]
async fn una_clave_nueva_no_puede_reutilizar_una_revision_ya_confirmada() {
    let mut servidor = Servidor::nuevo();
    let (cookie, _) = servidor.entrar(intento_lr::ESTUDIANTE_LR).await;
    let alta = intento_lr::alta(&servidor, &cookie).await;
    let intento = alta.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor, intento);
    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    let revision = db.query_row("SELECT revision FROM intentos WHERE id=?1", [intento],
        |fila| fila.get::<_, i64>(0)).unwrap();
    let ruta = format!("/api/intentos/{intento}/turnos");
    let motor = Arc::new(Motor::default());
    let doble = Router::new()
        .route("/api/tags", get(|| async { Json(json!({
            "models":[{"name":MODELO,"digest":DIGEST_MODELO}]
        })) }))
        .route("/api/chat", post(chat))
        .with_state(motor.clone());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let http = tokio::spawn(async move { axum::serve(listener, doble).await.unwrap() });
    let supervisor = Supervisor::iniciar(Path::new(env!("CARGO_BIN_EXE_sircle")), &url).await.unwrap();
    servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap().con_trabajadores(supervisor.clone()));
    let texto = json!({"texto":"¿Desde cuándo te cuesta respirar?"});
    let enviar = |clave| servidor.peticion_con_revision(
        "POST", &ruta, Some(&cookie), Some(clave), Some(revision), Some(texto.clone()),
    );
    motor.liberar.notify_one();
    let primera = enviar("turno-primero").await;
    let repetida = enviar("turno-primero").await;
    let segunda = enviar("turno-segundo").await;
    let llamadas = motor.consultas.load(Ordering::SeqCst);
    let turnos = db.query_row("SELECT count(*) FROM turnos WHERE intento_id=?1", [intento],
        |fila| fila.get::<_, usize>(0)).unwrap();
    supervisor.apagar().await;
    http.abort();
    println!("EVIDENCIA_REVISION {}", json!({
        "inicial": primera.estado.as_u16(), "reenvio": repetida.estado.as_u16(),
        "segunda_clave": segunda.estado.as_u16(), "llamadas_doble": llamadas, "turnos": turnos,
    }));
    assert_eq!(primera.estado, StatusCode::CREATED);
    assert_eq!(repetida.estado, StatusCode::OK);
    assert_eq!(primera.cuerpo, repetida.cuerpo);
    assert_eq!(segunda.estado, StatusCode::CONFLICT);
    assert_eq!(segunda.cuerpo["codigo"], "revision_obsoleta");
    let operacion = format!("/api/intentos/{intento}/operacion");
    assert_eq!(servidor.peticion("GET", &operacion, Some(&cookie), Some("turno-segundo"), None)
        .await.estado, StatusCode::NOT_FOUND);
    assert_eq!((llamadas, turnos), (1, 1));
}

#[tokio::test]
async fn la_toma_vencida_sigue_incierta_hasta_el_fin_y_su_respuesta_no_se_confirma() {
    let mut servidor = Servidor::nuevo();
    let (cookie, _) = servidor.entrar(intento_lr::ESTUDIANTE_LR).await;
    let alta = intento_lr::alta(&servidor, &cookie).await;
    let intento = alta.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor, intento);
    let ruta = format!("/api/intentos/{intento}/turnos");
    let estado = format!("/api/intentos/{intento}/operacion");
    let motor = Arc::new(Motor::default());
    let doble = Router::new()
        .route("/api/tags", get(|| async { Json(json!({
            "models":[{"name":MODELO,"digest":DIGEST_MODELO}]
        })) }))
        .route("/api/chat", post(chat))
        .with_state(motor.clone());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let http = tokio::spawn(async move { axum::serve(listener, doble).await.unwrap() });
    let supervisor = Supervisor::iniciar(Path::new(env!("CARGO_BIN_EXE_sircle")), &url).await.unwrap();
    servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap().con_trabajadores(supervisor.clone()));
    let servidor = Arc::new(servidor);
    let cuerpo = json!({"texto":"¿Desde cuándo te cuesta respirar?"});
    let envio = {
        let (servidor, ruta, cookie, cuerpo) = (servidor.clone(), ruta.clone(), cookie.clone(), cuerpo.clone());
        tokio::spawn(async move {
            servidor.peticion("POST", &ruta, Some(&cookie), Some("toma-vencida"), Some(cuerpo)).await
        })
    };
    timeout(Duration::from_secs(10), motor.recibida.notified()).await.unwrap();
    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    assert_eq!(db.execute("UPDATE reservas_operaciones SET vence=unixepoch()-1 WHERE ambito=?1", [intento]).unwrap(), 1);
    sleep(Duration::from_secs(11)).await;
    assert!(!envio.is_finished(), "perder la renovación no acredita el fin en el motor");

    let pendiente = servidor.peticion("GET", &estado, Some(&cookie), Some("toma-vencida"), None).await;
    assert_eq!(pendiente.estado, StatusCode::ACCEPTED);
    assert_eq!(pendiente.cuerpo["estado"], "incierta");
    for clave in ["toma-vencida", "otra-clave"] {
        let repetida = servidor.peticion("POST", &ruta, Some(&cookie), Some(clave), Some(cuerpo.clone())).await;
        assert_eq!(repetida.estado, StatusCode::CONFLICT);
    }
    assert_eq!(motor.consultas.load(Ordering::SeqCst), 1);

    motor.liberar.notify_one();
    let respuesta = timeout(Duration::from_secs(10), envio).await.unwrap().unwrap();
    assert_eq!(respuesta.estado, StatusCode::SERVICE_UNAVAILABLE);
    let finalizada = servidor.peticion("GET", &estado, Some(&cookie), Some("toma-vencida"), None).await;
    assert_eq!(finalizada.estado, StatusCode::OK);
    assert_eq!(finalizada.cuerpo["estado"], "resuelta");
    assert_eq!(finalizada.cuerpo["operacion_id"], pendiente.cuerpo["operacion_id"]);
    let registro = db.query_row("SELECT estado,fin_ms IS NOT NULL FROM ejecuciones WHERE operacion_id=?1",
        [finalizada.cuerpo["operacion_id"].as_str().unwrap()],
        |fila| Ok((fila.get::<_, String>(0)?, fila.get::<_, bool>(1)?))).unwrap();
    assert_eq!(registro, ("resuelta".to_owned(), true));
    for tabla in ["turnos", "trazas_turno"] {
        let efectos: i64 = db.query_row(&format!("SELECT count(*) FROM {tabla}"), [], |fila| fila.get(0)).unwrap();
        assert_eq!(efectos, 0);
    }
    assert_eq!(motor.consultas.load(Ordering::SeqCst), 1);
    let por_id = servidor.consultar("GET", &format!("{estado}?operacion_id={}",
        pendiente.cuerpo["operacion_id"].as_str().unwrap()), Some(&cookie), None).await;
    assert_eq!(por_id.estado, StatusCode::OK);
    assert!(por_id.cuerpo.get("recuperacion_id").is_none());
    let recuperacion = finalizada.cuerpo["recuperacion_id"].as_str().unwrap();
    let revision: i64 = db.query_row("SELECT revision FROM intentos WHERE id=?1", [intento], |fila| fila.get(0)).unwrap();
    let sin_permiso = servidor.peticion_con_revision("POST", &ruta, Some(&cookie), Some("toma-vencida"),
        Some(revision), Some(cuerpo.clone())).await;
    assert_eq!(sin_permiso.estado, StatusCode::CONFLICT);
    let recuperar = |permiso: &str| {
        servidor.app.clone().oneshot(Request::post(&ruta).header(header::COOKIE, &cookie)
            .header(header::CONTENT_TYPE, "application/json").header("idempotency-key", "toma-vencida")
            .header("x-revision-esperada", revision.to_string()).header("x-recuperar-toma", permiso)
            .body(Body::from(cuerpo.to_string())).unwrap())
    };
    assert_eq!(recuperar(&"0".repeat(32)).await.unwrap().status(), StatusCode::CONFLICT);
    assert_eq!(recuperar(recuperacion).await.unwrap().status(), StatusCode::CREATED);
    assert_eq!(recuperar(recuperacion).await.unwrap().status(), StatusCode::OK);
    assert_eq!(motor.consultas.load(Ordering::SeqCst), 2);
    supervisor.apagar().await;
    http.abort();
}

#[tokio::test]
async fn un_rechazo_sin_envio_vencido_exige_recuperacion_expresa_y_conserva_la_llegada() {
    let mut servidor = Servidor::nuevo();
    servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap().con_catalogo_ensayo());
    let (cookie, _) = servidor.entrar(intento_lr::ESTUDIANTE_LR).await;
    let alta = intento_lr::alta(&servidor, &cookie).await;
    let intento = alta.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor, intento);

    let clave = "recuperacion-explicita-vencida";
    let ruta = format!("/api/intentos/{intento}/turnos");
    let operacion = format!("/api/intentos/{intento}/operacion");
    let cuerpo = json!({"texto":"¿Desde cuándo te cuesta respirar?"});
    let primera = servidor.peticion("POST", &ruta, Some(&cookie), Some(clave), Some(cuerpo.clone())).await;
    assert_eq!(primera.estado, StatusCode::SERVICE_UNAVAILABLE);

    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    let (llegada_original, motivo): (i64, String) = db.query_row(
        "SELECT r.llegada_ms,e.motivo FROM reservas_operaciones r
         JOIN ejecuciones e ON e.toma_id=r.toma_id WHERE r.ambito=?1 AND r.clave=?2",
        rusqlite::params![intento, clave], |fila| Ok((fila.get(0)?, fila.get(1)?)),
    ).unwrap();
    assert_eq!(motivo, "rechazo_sin_envio");

    let reintento_expreso_en_ventana = servidor.peticion(
        "POST", &ruta, Some(&cookie), Some(clave), Some(cuerpo.clone()),
    ).await;
    assert_eq!(reintento_expreso_en_ventana.estado, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(db.query_row("SELECT count(*) FROM ejecuciones WHERE intento_id=?1 AND operacion_id=(
        SELECT operacion_id FROM reservas_operaciones WHERE ambito=?1 AND clave=?2)",
        rusqlite::params![intento, clave], |fila| fila.get::<_, i64>(0)).unwrap(), 2,
        "el reintento expreso dentro de 40 s conserva el comportamiento existente");

    let dentro_del_plazo = servidor.peticion("GET", &operacion, Some(&cookie), Some(clave), None).await;
    assert_eq!(dentro_del_plazo.estado, StatusCode::OK);
    assert!(dentro_del_plazo.cuerpo["recuperacion_id"].is_null());

    db.execute("UPDATE reservas_operaciones SET llegada_ms=llegada_ms-40000 WHERE ambito=?1 AND clave=?2",
        rusqlite::params![intento, clave]).unwrap();
    db.execute("UPDATE ejecuciones SET llegada_ms=llegada_ms-40000,limite_ms=limite_ms-40000 WHERE intento_id=?1 AND operacion_id=(
        SELECT operacion_id FROM reservas_operaciones WHERE ambito=?1 AND clave=?2)",
        rusqlite::params![intento, clave]).unwrap();

    let vencida = servidor.peticion("GET", &operacion, Some(&cookie), Some(clave), None).await;
    assert_eq!(vencida.estado, StatusCode::OK);
    assert_eq!(vencida.cuerpo["motivo"], "rechazo_sin_envio");
    let recuperacion = vencida.cuerpo["recuperacion_id"].as_str().unwrap().to_owned();
    assert_eq!(recuperacion.len(), 32);

    let sin_token = servidor.app.clone().oneshot(Request::post(&ruta)
        .header(header::COOKIE, &cookie).header(header::CONTENT_TYPE, "application/json")
        .header("idempotency-key", clave).body(Body::from(cuerpo.to_string())).unwrap()).await.unwrap();
    assert_eq!(sin_token.status(), StatusCode::CONFLICT);

    let revision: i64 = db.query_row("SELECT revision FROM intentos WHERE id=?1", [intento], |fila| fila.get(0)).unwrap();
    let recuperar = servidor.app.clone().oneshot(Request::post(&ruta)
        .header(header::COOKIE, &cookie).header(header::CONTENT_TYPE, "application/json")
        .header("idempotency-key", clave).header("x-revision-esperada", revision.to_string())
        .header("x-recuperar-toma", &recuperacion).body(Body::from(cuerpo.to_string())).unwrap()).await.unwrap();
    assert_eq!(recuperar.status(), StatusCode::SERVICE_UNAVAILABLE);
    let reuso = servidor.app.clone().oneshot(Request::post(&ruta)
        .header(header::COOKIE, &cookie).header(header::CONTENT_TYPE, "application/json")
        .header("idempotency-key", clave).header("x-revision-esperada", revision.to_string())
        .header("x-recuperar-toma", recuperacion).body(Body::from(cuerpo.to_string())).unwrap()).await.unwrap();
    assert_eq!(reuso.status(), StatusCode::CONFLICT, "la autorización solo vale para una toma");

    let (llegada_nueva, limite_nuevo): (i64, i64) = db.query_row(
        "SELECT e.llegada_ms,e.limite_ms FROM ejecuciones e JOIN reservas_operaciones r ON r.toma_id=e.toma_id
         WHERE r.ambito=?1 AND r.clave=?2", rusqlite::params![intento, clave],
        |fila| Ok((fila.get(0)?, fila.get(1)?)),
    ).unwrap();
    assert_eq!(llegada_nueva, llegada_original - 40_000);
    assert!(limite_nuevo - sircle::shared::trazas::ahora_ms() as i64 > 39_000);
    assert!(limite_nuevo - sircle::shared::trazas::ahora_ms() as i64 <= 40_000);
}
