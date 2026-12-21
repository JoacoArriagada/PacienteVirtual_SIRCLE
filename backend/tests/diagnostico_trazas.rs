#![cfg(feature = "dobles-m02")]

mod fixtures;

use std::{path::Path, sync::{Arc, atomic::{AtomicUsize, Ordering}}};

use axum::{Json, Router, extract::State, http::StatusCode, routing::{get, post}};
use fixtures::{Servidor, intento_lr};
use serde_json::json;
use sircle::{
    agentes::{mensajes::Agente, supervisor::Supervisor},
    app::{estado::Estado, router::router},
    modules::entrevista::ollama::{DIGEST_MODELO, MODELO, Ollama},
};
use tokio::net::TcpListener;

#[tokio::test]
async fn distingue_contexto_y_referente_en_traza_restringida_sin_despachar() {
    let llamadas = Arc::new(AtomicUsize::new(0));
    let motor = Router::new()
        .route("/api/tags", get(|| async { Json(json!({"models":[{"name":MODELO,"digest":DIGEST_MODELO}]})) }))
        .route("/sircle/motor/preparado", get(|| async { Json(json!({"modelo":MODELO,"digest":DIGEST_MODELO,
            "generacion":"67bae062-17d1-44c5-90ba-ff31262edb99","carga_sin_generacion":true})) }))
        .route("/api/chat", post(|State(cuenta): State<Arc<AtomicUsize>>| async move {
            cuenta.fetch_add(1, Ordering::SeqCst);
            StatusCode::INTERNAL_SERVER_ERROR
        }))
        .with_state(llamadas.clone());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let tarea_motor = tokio::spawn(async move { axum::serve(listener, motor).await.unwrap() });
    let supervisor = Supervisor::iniciar_controlado(Path::new(env!("CARGO_BIN_EXE_sircle")), &url).await.unwrap();

    let mut servidor = Servidor::nuevo();
    let estado = Estado::con_base(servidor.db.clone()).unwrap().con_epoca_persistida().unwrap()
        .con_catalogo_ensayo().con_trabajadores(supervisor.clone()).con_ollama(Ollama::nueva(&url).unwrap());
    // El doble reserva el permiso sin requerir acceso a la proyección, que queda vacía.
    estado.autorizar_vector_de_doble(Agente::Lr, &json!({"control":"diagnostico_sin_envio"}), 80).await.unwrap();
    servidor.app = router(estado);

    let (estudiante, _) = servidor.entrar(intento_lr::ESTUDIANTE_LR).await;
    let (docente, _) = servidor.entrar("docente-demo").await;
    let alta = intento_lr::alta(&servidor, &estudiante).await;
    assert_eq!(alta.estado, StatusCode::CREATED);
    let intento = alta.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor, intento);
    let raiz = format!("/api/intentos/{intento}");
    let ruta_traza = format!("{raiz}/trazas-rechazadas");

    for (clave, texto, motivo, forma) in [
        ("sin-referente", "¿Y eso?", "referente_sin_resolver", "alusion"),
        ("sin-contexto", "¿Cuál es su grupo sanguíneo?", "contexto_sin_candidatos", "sin_regla"),
    ] {
        let rechazo = servidor.peticion("POST", &format!("{raiz}/turnos"), Some(&estudiante),
            Some(clave), Some(json!({"texto": texto}))).await;
        assert_eq!(rechazo.estado, StatusCode::UNPROCESSABLE_ENTITY, "{}", rechazo.cuerpo);
        assert_eq!(rechazo.cuerpo["codigo"], "reformular_entrevista");
        assert!(rechazo.cuerpo.get("detalle").is_none());

        let operacion = servidor.peticion("GET", &format!("{raiz}/operacion"), Some(&estudiante), Some(clave), None).await;
        assert_eq!(operacion.estado, StatusCode::OK);
        assert_eq!(operacion.cuerpo["estado"], "resuelta");
        let trazas = servidor.consultar("GET", &ruta_traza, Some(&docente), None).await;
        assert_eq!(trazas.estado, StatusCode::OK);
        let traza = &trazas.cuerpo["rechazos"][0];
        assert_eq!(traza["operacion_id"], operacion.cuerpo["operacion_id"]);
        assert_eq!(traza["motivo"], motivo);
        assert_eq!(traza["detalle"]["evidencia"], json!({"forma_contextual":forma,"candidatos":0,"envio":false}));
        assert!(!traza.to_string().contains(texto));
        println!("T139 {}", json!({"referencia":clave,"operacion_id":traza["operacion_id"],"motivo":motivo,
            "envio":false,"http":rechazo.estado.as_u16()}));
    }

    let acceso = servidor.consultar("GET", &ruta_traza, Some(&estudiante), None).await;
    assert_eq!(acceso.estado, StatusCode::FORBIDDEN);
    let vista = servidor.consultar("GET", &raiz, Some(&estudiante), None).await;
    assert_eq!(vista.cuerpo["turnos"], json!([]));
    assert_eq!(llamadas.load(Ordering::SeqCst), 0);
    supervisor.apagar().await;
    tarea_motor.abort();
}
