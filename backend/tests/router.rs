mod fixtures;

use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use serde_json::{Value, json};
use sircle::app::{estado::Estado, router::router};
use std::{sync::Arc, time::Duration};
use tower::ServiceExt;

#[tokio::test]
async fn el_router_responde_json_sin_frontend_ni_inferencia() {
    let peticion = Request::get("/api/estado").body(Body::empty()).unwrap();
    let respuesta = router(Estado::default()).oneshot(peticion).await.unwrap();

    assert_eq!(respuesta.status(), StatusCode::OK);
    assert_eq!(respuesta.headers()[header::CONTENT_TYPE], "application/json");
    let cuerpo = to_bytes(respuesta.into_body(), 1024).await.unwrap();
    let json: Value = serde_json::from_slice(&cuerpo).unwrap();
    assert_eq!(
        json,
        json!({
            "servicio": "sircle",
            "base": { "disponible": false },
            "modelo": { "disponible": false },
            "despacho": { "disponible": false, "motivo": "base_no_disponible" },
        }),
    );
}

#[tokio::test]
async fn estado_detecta_la_perdida_y_recuperacion_de_sqlite_sin_inferencia() {
    let servidor = fixtures::Servidor::nuevo();
    let respaldo = servidor.db.with_extension("respaldo.sqlite");
    for (esperado, cambio) in [
        (true, None),
        (false, Some((&servidor.db, &respaldo))),
        (true, Some((&respaldo, &servidor.db))),
    ] {
        if let Some((origen, destino)) = cambio {
            std::fs::rename(origen, destino).unwrap();
        }
        let respuesta = servidor.consultar("GET", "/api/estado", None, None).await;
        assert_eq!(respuesta.estado, StatusCode::OK);
        assert_eq!(respuesta.cuerpo["base"]["disponible"], esperado);
        assert_eq!(respuesta.cuerpo["modelo"]["disponible"], false);
        assert_eq!(respuesta.cuerpo["despacho"]["disponible"], false);
        assert_eq!(servidor.db.is_file(), esperado);
    }
}

#[tokio::test]
async fn arranque_sin_observador_preserva_la_ruta_segura_con_despacho_protegido() {
    let mut servidor=fixtures::Servidor::nuevo();
    let estado=Estado::con_base(servidor.db.clone()).unwrap().con_catalogo_ensayo().con_epoca_persistida().unwrap();
    let vigilancia=estado.vigilar_recursos();
    servidor.app=router(estado);
    let (cookie,_)=servidor.entrar("estudiante-lr").await;
    let alta=fixtures::intento_lr::alta(&servidor,&cookie).await;
    let intento=alta.cuerpo["intento_id"].as_str().unwrap();
    fixtures::intento_lr::resolver_pre(&servidor,intento);
    let ruta=format!("/api/intentos/{intento}/turnos");
    let contexto=servidor.peticion("POST",&ruta,Some(&cookie),Some("en-proteccion"),
        Some(json!({"texto":"¿Está peor que antes?"}))).await;
    assert_eq!(contexto.estado,StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(contexto.cuerpo["codigo"],"proteccion_activa");
    let rapida=servidor.peticion("POST",&ruta,Some(&cookie),Some("sigue-disponible"),
        Some(json!({"texto":"¿Cuándo empezó la disnea?"}))).await;
    assert_eq!(rapida.estado,StatusCode::CREATED,"{:?}",rapida.cuerpo);
    let salud=servidor.consultar("GET","/api/estado",None,None).await;
    assert_eq!(salud.cuerpo["base"]["disponible"],true);
    assert_eq!(salud.cuerpo["despacho"]["disponible"],false);
    vigilancia.abort();
}

#[cfg(feature = "dobles-m02")]
#[tokio::test]
async fn proteccion_http_precede_a_429_con_cola_llena_y_retenida_activa() {
    let mut servidor = fixtures::Servidor::nuevo();
    let estado = Estado::con_base(servidor.db.clone()).unwrap()
        .con_catalogo_ensayo()
        .con_epoca_persistida().unwrap();
    servidor.app = router(estado.clone());
    let servidor = Arc::new(servidor);
    let identidades = [
        "estudiante-t107-a", "estudiante-t107-b", "estudiante-t107-protegido", "estudiante-t107-rapido",
        "estudiante-t107-una-muestra", "estudiante-t107-recuperada-a", "estudiante-t107-recuperada-b",
        "estudiante-t107-sin-cupo",
    ];
    let db = rusqlite::Connection::open(&servidor.db).unwrap();
    for identidad in identidades {
        db.execute("INSERT INTO identidades VALUES (?1,'estudiante')", [identidad]).unwrap();
        db.execute("INSERT INTO asignaciones VALUES ('lr-ensayo',?1,'docente-demo')", [identidad]).unwrap();
    }
    drop(db);
    let mut cookies = Vec::new();
    for identidad in identidades {
        cookies.push(servidor.entrar(identidad).await.0);
    }
    let mut intentos = Vec::new();
    for clave in [
        "t107-intento-a", "t107-intento-b", "t107-intento-protegido", "t107-intento-rapido",
        "t107-intento-una-muestra", "t107-intento-recuperada-a", "t107-intento-recuperada-b",
        "t107-intento-sin-cupo",
    ] {
        intentos.push(intento_preparado(&servidor, &cookies[intentos.len()], clave).await);
    }
    let activo = estado.m02_doble_retener_activo().await.unwrap();

    let iniciar_contexto = |servidor: Arc<fixtures::Servidor>, cookie: String, intento: String, clave: &'static str| {
        tokio::spawn(async move {
            let ruta = format!("/api/intentos/{intento}/turnos");
            servidor.peticion("POST", &ruta, Some(&cookie), Some(clave),
                Some(json!({"texto":"¿Está peor que antes?"}))).await
        })
    };
    let primero = iniciar_contexto(Arc::clone(&servidor), cookies[0].clone(), intentos[0].clone(), "t107-cola-a");
    let segundo = iniciar_contexto(Arc::clone(&servidor), cookies[1].clone(), intentos[1].clone(), "t107-cola-b");
    tokio::time::timeout(Duration::from_secs(2), async {
        while estado.m02_doble_pendientes() != 2 {
            tokio::task::yield_now().await;
        }
    }).await.expect("las dos entradas deben ocupar la cola antes de activar protección");

    estado.m02_doble_sensor_perdido_sin_avanzar();
    assert_eq!(estado.m02_doble_pendientes(), 2,
        "la muestra inválida se instala sin drenar la cola para que la siguiente petición observe ambas condiciones");
    assert!(!estado.m02_doble_esperar_fin(Duration::from_millis(20)).await,
        "la protección no acredita ni libera el permiso activo");
    let ruta_protegida = format!("/api/intentos/{}/turnos", intentos[2]);
    let protegida = servidor.peticion("POST", &ruta_protegida, Some(&cookies[2]), Some("t107-protegida"),
        Some(json!({"texto":"¿Está peor que antes?"}))).await;
    assert_eq!(protegida.estado, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(protegida.cuerpo["codigo"], "proteccion_activa");
    assert_eq!(estado.m02_doble_pendientes(), 0,
        "la admisión protegida drena las dos solicitudes anteriores antes de responder 503");
    let (pendiente_a, pendiente_b) = tokio::join!(primero, segundo);
    for pendiente in [pendiente_a.unwrap(), pendiente_b.unwrap()] {
        assert_eq!(pendiente.estado, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(pendiente.cuerpo["codigo"], "proteccion_activa");
    }

    let ruta_rapida = format!("/api/intentos/{}/turnos", intentos[3]);
    let rapida = servidor.peticion("POST", &ruta_rapida, Some(&cookies[3]), Some("t107-segura"),
        Some(json!({"texto":"¿Cuándo empezó la disnea?"}))).await;
    assert_eq!(rapida.estado, StatusCode::CREATED, "la ruta rápida sigue disponible bajo protección");
    assert_eq!(estado.m02_doble_pendientes(), 0);

    estado.m02_doble_observar_recursos(true);
    let ruta_una_muestra = format!("/api/intentos/{}/turnos", intentos[4]);
    let muestra_unica = servidor.peticion("POST", &ruta_una_muestra, Some(&cookies[4]), Some("t107-una-muestra"),
        Some(json!({"texto":"¿Está peor que antes?"}))).await;
    assert_eq!(muestra_unica.estado, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(muestra_unica.cuerpo["codigo"], "proteccion_activa");
    estado.m02_doble_observar_recursos(true);

    let recuperada_a = iniciar_contexto(Arc::clone(&servidor), cookies[5].clone(), intentos[5].clone(), "t107-recuperada-a");
    let recuperada_b = iniciar_contexto(Arc::clone(&servidor), cookies[6].clone(), intentos[6].clone(), "t107-recuperada-b");
    tokio::time::timeout(Duration::from_secs(2), async {
        while estado.m02_doble_pendientes() != 2 {
            tokio::task::yield_now().await;
        }
    }).await.expect("la guarda debe reabrir después de dos lecturas nuevas");
    let ruta_sin_cupo = format!("/api/intentos/{}/turnos", intentos[7]);
    let sin_cupo = servidor.peticion("POST", &ruta_sin_cupo, Some(&cookies[7]), Some("t107-sin-cupo"),
        Some(json!({"texto":"¿Está peor que antes?"}))).await;
    assert_eq!(sin_cupo.estado, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(sin_cupo.cuerpo["codigo"], "cola_saturada");

    assert!(estado.m02_doble_terminar_activo(activo), "solo el fin acreditado libera el permiso sintético");
    let (recuperada_a, recuperada_b) = tokio::join!(recuperada_a, recuperada_b);
    for recuperada in [recuperada_a.unwrap(), recuperada_b.unwrap()] {
        assert_eq!(recuperada.estado, StatusCode::SERVICE_UNAVAILABLE);
        assert_ne!(recuperada.cuerpo["codigo"], "proteccion_activa");
    }
    assert!(estado.m02_doble_esperar_fin(Duration::from_millis(20)).await);

    // La instancia no tiene Supervisor ni Ollama. Las respuestas protegidas y
    // rápidas anteriores no pudieron ejecutar inferencia ni siquiera por doble.
}

#[cfg(feature = "dobles-m02")]
async fn intento_preparado(servidor: &fixtures::Servidor, cookie: &str, clave: &str) -> String {
    let alta = servidor.peticion("POST", "/api/intentos", Some(cookie), Some(clave),
        Some(json!({"actividad_id":"lr-ensayo"}))).await;
    assert_eq!(alta.estado, StatusCode::CREATED, "{:?}", alta.cuerpo);
    let intento = alta.cuerpo["intento_id"].as_str().unwrap().to_owned();
    fixtures::intento_lr::resolver_pre(servidor, &intento);
    intento
}
