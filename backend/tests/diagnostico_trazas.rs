#![cfg(feature = "dobles-m02")]

mod fixtures;

use std::{path::Path, sync::{Arc, atomic::{AtomicUsize, Ordering}}};

use axum::{Json, Router, extract::State, http::StatusCode, routing::{get, post}};
use fixtures::{Servidor, intento_lr};
use serde_json::json;
use sircle::{
    agentes::{dan_sparks::perfil as dan, lr::perfil as lr, mensajes::Agente, nannu::perfil as nannu, supervisor::Supervisor},
    app::{estado::Estado, router::router},
    modules::entrevista::ollama::{DIGEST_MODELO, MODELO, Ollama},
    sqlite,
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

#[tokio::test]
async fn correlaciona_referencias_opacas_con_replay_aislado_sin_exportar_conversacion() {
    #[derive(Debug)]
    struct Diagnostico {
        referencia: String,
        dimension: String,
        decision: String,
        hecho: String,
        familia: String,
        fuente_sha256: String,
        motivo_codigo: String,
        revision_origen_sha256: String,
    }

    let csv = include_str!("../../specs/002-optimizacion-recursos/evidencias/I8/20261219-T139-preparacion/datos/diagnosticos.csv");
    let mut filas = csv.lines();
    assert_eq!(filas.next(), Some("referencia_opaca,dimension_diagnostico,decision_reutilizacion,hecho_candidato,familia,fuente_sha256,motivo_codigo,revision_origen_sha256"));
    let diagnosticos = filas.map(|linea| {
        let campos = linea.split(',').collect::<Vec<_>>();
        assert_eq!(campos.len(), 8, "El CSV sanitizado debe tener ocho columnas");
        Diagnostico {
            referencia: campos[0].into(), dimension: campos[1].into(), decision: campos[2].into(),
            hecho: campos[3].into(), familia: campos[4].into(), fuente_sha256: campos[5].into(),
            motivo_codigo: campos[6].into(), revision_origen_sha256: campos[7].into(),
        }
    }).collect::<Vec<_>>();
    assert_eq!(diagnosticos.len(), 17);
    assert_eq!(diagnosticos.iter().map(|d| d.referencia.as_str()).collect::<std::collections::BTreeSet<_>>().len(), 17);

    let revisiones: serde_json::Value = serde_json::from_str(include_str!("../src/modules/entrevista/catalogo/revisiones.json")).unwrap();
    let mut servidor = Servidor::nuevo();
    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    for actividad in ["lr-ensayo", nannu::ACTIVIDAD, dan::ACTIVIDAD] {
        db.execute("UPDATE actividades SET habilitada=1 WHERE id=?1", [actividad]).unwrap();
        db.execute("INSERT OR IGNORE INTO asignaciones VALUES (?1,'estudiante-lr','docente-demo')", [actividad]).unwrap();
    }
    drop(db);

    let llamadas_motor = Arc::new(AtomicUsize::new(0));
    let motor = Router::new()
        .route("/api/tags", get(|| async { Json(json!({"models":[{"name":MODELO,"digest":DIGEST_MODELO}]})) }))
        .route("/sircle/motor/preparado", get(|| async { Json(json!({"modelo":MODELO,"digest":DIGEST_MODELO,
            "generacion":"67bae062-17d1-44c5-90ba-ff31262edb99","carga_sin_generacion":true})) }))
        .route("/api/chat", post(|State(cuenta): State<Arc<AtomicUsize>>| async move {
            cuenta.fetch_add(1, Ordering::SeqCst);
            StatusCode::INTERNAL_SERVER_ERROR
        }))
        .with_state(llamadas_motor.clone());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let tarea_motor = tokio::spawn(async move { axum::serve(listener, motor).await.unwrap() });
    let supervisor = Supervisor::iniciar_controlado(Path::new(env!("CARGO_BIN_EXE_sircle")), &url).await.unwrap();
    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    let (docente, _) = servidor.entrar("docente-demo").await;

    for caso in &diagnosticos {
        let (actividad, hablante, pregunta, motivo_traza) = match (caso.decision.as_str(), caso.motivo_codigo.as_str()) {
            ("aceptar", _) => match caso.hecho.as_str() {
                "lr-inicio" => ("lr-ensayo", lr::HABLANTE, "¿Desde cuándo le falta el aire?", None),
                "lr-antecedentes-familiares" => ("lr-ensayo", lr::HABLANTE, "¿Qué antecedentes médicos hay en su familia biológica?", None),
                "p02-dolor" => (nannu::ACTIVIDAD, nannu::PACIENTE, "¿Te duele el pecho al respirar?", None),
                "p02-tos-productiva" => (nannu::ACTIVIDAD, nannu::ACOMPANANTE, "¿Ha tenido tos con flema?", None),
                "p03-inicio" => (dan::ACTIVIDAD, dan::HABLANTE, "¿Cuándo empezó la disnea?", None),
                otro => panic!("Hecho fuera del catálogo de ensayo: {otro}"),
            },
            ("descartar", "referente_temporal_ambiguo") => (nannu::ACTIVIDAD, nannu::ACOMPANANTE, "¿Eso fue antes?", Some("contexto_sin_candidatos")),
            ("descartar", "referente_no_unico") => (dan::ACTIVIDAD, dan::HABLANTE, "¿Y lo anterior?", Some("referente_sin_resolver")),
            ("descartar", "cronologia_no_respaldada") => ("lr-ensayo", lr::HABLANTE, "¿Eso cambió después?", Some("contexto_sin_candidatos")),
            ("descartar", "sin_fuente_para_el_dato") => ("lr-ensayo", lr::HABLANTE, "¿Cuál es el grupo sanguíneo?", Some("contexto_sin_candidatos")),
            ("descartar", "referente_no_identificado") => (dan::ACTIVIDAD, dan::HABLANTE, "¿Y eso?", Some("referente_sin_resolver")),
            ("descartar", "estado_no_respaldado") => (nannu::ACTIVIDAD, nannu::PACIENTE, "¿Ahora ya no?", Some("contexto_sin_candidatos")),
            // La tos se dirige a la voz de paciente. Su proyección no contiene el hecho de la voz acompañante.
            ("descartar", "voz_no_autorizada") => (nannu::ACTIVIDAD, nannu::PACIENTE, "¿Tiene tos productiva?", Some("contexto_sin_candidatos")),
            (_, motivo) => panic!("Decisión/motivo no preparado: {}/{motivo}", caso.decision),
        };

        let estado = if motivo_traza.is_some() {
            let agente = match actividad {
                "lr-ensayo" => Agente::Lr,
                actividad if actividad == nannu::ACTIVIDAD => Agente::Nannu,
                actividad if actividad == dan::ACTIVIDAD => Agente::DanSparks,
                otro => panic!("Actividad fuera del replay: {otro}"),
            };
            let estado = Estado::con_base(servidor.db.clone()).unwrap().con_epoca_persistida().unwrap()
                .con_catalogo_ensayo().con_trabajadores(supervisor.clone()).con_ollama(Ollama::nueva(&url).unwrap());
            estado.autorizar_vector_de_doble(agente, &json!({"control":"t139_replay_sin_envio"}), 80).await.unwrap();
            estado
        } else {
            Estado::con_base(servidor.db.clone()).unwrap().con_catalogo_ensayo()
        };
        servidor.app = router(estado);

        let familia_catalogo = revisiones.as_array().unwrap().iter().find(|r| r["hecho"] == caso.hecho).unwrap();
        assert_eq!(familia_catalogo["familia"], caso.familia, "{}", caso.referencia);
        let fuente_catalogo: String = db.query_row(
            "SELECT r.sha256 FROM hechos h JOIN revisiones_fuente r ON r.id=h.revision_fuente_id WHERE h.id=?1 LIMIT 1",
            [&caso.hecho], |fila| fila.get(0),
        ).unwrap();
        assert_eq!(fuente_catalogo, caso.fuente_sha256, "{}", caso.referencia);

        let identidad = format!("estudiante-t139-{}", caso.referencia.to_lowercase());
        db.execute("INSERT OR IGNORE INTO identidades(id,rol) VALUES (?1,'estudiante')", [&identidad]).unwrap();
        db.execute("INSERT OR IGNORE INTO asignaciones VALUES (?1,?2,'docente-demo')", [actividad, identidad.as_str()]).unwrap();
        let (estudiante, _) = servidor.entrar(&identidad).await;
        let clave = format!("t139-replay-{}", caso.referencia);
        let alta = servidor.peticion("POST", "/api/intentos", Some(&estudiante), Some(&format!("alta-{clave}")),
            Some(json!({"actividad_id":actividad}))).await;
        assert_eq!(alta.estado, StatusCode::CREATED, "{}", alta.cuerpo);
        let intento = alta.cuerpo["intento_id"].as_str().unwrap();
        intento_lr::resolver_pre(&servidor, intento);
        let raiz = format!("/api/intentos/{intento}");
        let mut cuerpo = json!({"texto":pregunta, "destinatario":hablante});
        // Keep the documented selection path active for a family query in LR.
        if caso.hecho == "lr-antecedentes-familiares" { cuerpo["sugerencia_id"] = json!("inicio"); }
        let respuesta = servidor.peticion("POST", &format!("{raiz}/turnos"), Some(&estudiante), Some(&clave), Some(cuerpo)).await;

        let operacion_id;
        let clase_traza;
        let sha_en_traza;
        let motivo_observado;
        if caso.decision == "aceptar" {
            assert_eq!(respuesta.estado, StatusCode::CREATED, "{}: {}", caso.referencia, respuesta.cuerpo);
            let turno = respuesta.cuerpo["turno_id"].as_str().unwrap();
            let traza = servidor.consultar("GET", &format!("{raiz}/turnos/{turno}/traza"), Some(&docente), None).await;
            assert_eq!(traza.estado, StatusCode::OK);
            assert_eq!(traza.cuerpo["hecho"]["id"], caso.hecho);
            assert_eq!(traza.cuerpo["origen"], "catalogo");
            let id_revision = traza.cuerpo["hecho"]["revision_fuente_id"].as_i64().unwrap();
            let hash: String = db.query_row("SELECT sha256 FROM revisiones_fuente WHERE id=?1", [id_revision], |fila| fila.get(0)).unwrap();
            assert_eq!(hash, caso.fuente_sha256);
            assert_eq!(traza.cuerpo["operacion_id"], respuesta.cuerpo["operacion_id"]);
            assert_eq!(traza.cuerpo["catalogo"]["version"], "entrevista-m02-ensayo-v1");
            operacion_id = respuesta.cuerpo["operacion_id"].as_str().unwrap().to_owned();
            clase_traza = "seleccion_catalogo";
            sha_en_traza = Some(hash);
            motivo_observado = "seleccion_respaldada_por_pasaje".to_owned();
        } else {
            assert_eq!(respuesta.estado, StatusCode::UNPROCESSABLE_ENTITY, "{}: {}", caso.referencia, respuesta.cuerpo);
            assert_eq!(respuesta.cuerpo["codigo"], "reformular_entrevista");
            let estado = servidor.peticion("GET", &format!("{raiz}/operacion"), Some(&estudiante), Some(&clave), None).await;
            assert_eq!(estado.estado, StatusCode::OK);
            operacion_id = estado.cuerpo["operacion_id"].as_str().unwrap().to_owned();
            let lista = servidor.consultar("GET", &format!("{raiz}/trazas-rechazadas"), Some(&docente), None).await;
            assert_eq!(lista.estado, StatusCode::OK);
            let traza = lista.cuerpo["rechazos"].as_array().unwrap().iter()
                .find(|r| r["operacion_id"] == operacion_id).expect("Debe persistirse la traza rechazada correlacionada");
            assert_eq!(traza["motivo"], motivo_traza.unwrap());
            assert_eq!(traza["detalle"]["evidencia"]["envio"], false);
            assert!(!traza.to_string().contains(pregunta), "La traza no debe exportar texto de conversación");
            let acceso_estudiante = servidor.consultar("GET", &format!("{raiz}/trazas-rechazadas"), Some(&estudiante), None).await;
            assert_eq!(acceso_estudiante.estado, StatusCode::FORBIDDEN);
            clase_traza = "rechazo_sin_despacho";
            sha_en_traza = None;
            motivo_observado = traza["motivo"].as_str().unwrap().to_owned();
        }

        println!("T139_REPLAY {}", json!({
            "referencia_opaca":caso.referencia,
            "operacion_id_nueva":operacion_id,
            "clase_traza":clase_traza,
            "decision_revision_original":caso.decision,
            "dimension_diagnostico":caso.dimension,
            "hecho_candidato":caso.hecho,
            "familia":caso.familia,
            "fuente_sha256":caso.fuente_sha256,
            "fuente_sha256_verificada_en_traza":sha_en_traza,
            "motivo_codigo_original":caso.motivo_codigo,
            "motivo_traza_nueva":motivo_observado,
            "revision_origen_sha256":caso.revision_origen_sha256,
            "contenido_conversacional_exportado":false,
        }));
    }
    assert_eq!(llamadas_motor.load(Ordering::SeqCst), 0, "El replay no debe despachar inferencias");
    supervisor.apagar().await;
    tarea_motor.abort();
}
