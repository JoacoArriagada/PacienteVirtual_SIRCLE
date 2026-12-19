mod fixtures;

use std::{path::Path, sync::{Arc, Mutex}};

use axum::{Json, Router, extract::State, http::{HeaderMap, StatusCode}, routing::{get, post}};
use fixtures::{Servidor, intento_lr};
use serde_json::{Value, json};
use sircle::{
    agentes::supervisor::Supervisor,
    app::{estado::Estado, router::router},
    modules::entrevista::ollama::{DIGEST_MODELO, MODELO},
    sqlite,
};
use tokio::net::TcpListener;

const PREGUNTA: &str = "¿Desde cuándo te cuesta respirar?";
const CLAVE: &str = "t041-turno-propio";
type Invocaciones = Arc<Mutex<Vec<(String, Value)>>>;

async fn inventario() -> Json<Value> {
    Json(json!({ "models": [{ "name": MODELO, "digest": DIGEST_MODELO }] }))
}

async fn completar(State(invocaciones): State<Invocaciones>, cabeceras: HeaderMap, Json(contenido): Json<Value>) -> Json<Value> {
    let operacion = cabeceras["X-Sircle-Operacion"].to_str().unwrap().to_owned();
    invocaciones.lock().unwrap().push((operacion, contenido));
    Json(json!({ "model": MODELO, "done": true, "message": { "content": r#"{"hecho_id":"lr-inicio"}"# } }))
}

#[tokio::test]
async fn una_actividad_deshabilitada_no_permite_reenviar_ni_iniciar_una_rapida() {
    let mut servidor = Servidor::nuevo();
    servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap().con_catalogo_ensayo());
    let (cookie, _) = servidor.entrar(intento_lr::ESTUDIANTE_LR).await;
    let alta = intento_lr::alta(&servidor, &cookie).await;
    let intento = alta.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor, intento);
    let ruta = format!("/api/intentos/{intento}/turnos");
    let cuerpo = json!({"texto":"¿Cuándo empezó la disnea?"});
    let enviar = |clave| servidor.peticion("POST", &ruta, Some(&cookie), Some(clave), Some(cuerpo.clone()));
    let creado = enviar("t067-propia").await;
    assert_eq!(creado.estado, StatusCode::CREATED);
    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    db.execute("UPDATE actividades SET habilitada=0 WHERE id='lr-ensayo'", []).unwrap();
    assert_eq!(enviar("t067-propia").await.estado, StatusCode::FORBIDDEN);
    assert_eq!(enviar("t067-nueva").await.estado, StatusCode::FORBIDDEN);
    let contextual = servidor.peticion("POST", &ruta, Some(&cookie), Some("t067-contextual"),
        Some(json!({"texto":"¿Cuándo empezaste a notar que te faltaba el aire?"}))).await;
    assert_eq!(contextual.estado, StatusCode::FORBIDDEN);
    db.execute("UPDATE actividades SET habilitada=1 WHERE id='lr-ensayo'", []).unwrap();
    let reenvio = enviar("t067-propia").await;
    assert_eq!(reenvio.estado, StatusCode::OK);
    assert_eq!(reenvio.cuerpo, creado.cuerpo);
    let turnos: i64 = db.query_row("SELECT count(*) FROM turnos WHERE intento_id=?1", [intento], |r| r.get(0)).unwrap();
    let envios: i64 = db.query_row("SELECT count(*) FROM ejecuciones WHERE generacion_canal IS NOT NULL", [], |r| r.get(0)).unwrap();
    assert_eq!((turnos, envios), (1, 0));
}

#[tokio::test]
async fn cinco_titulares_solo_pueden_conciliar_y_leer_sus_propios_turnos() {
    let mut servidor = Servidor::nuevo();
    let invocaciones = Invocaciones::default();
    let escucha = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let direccion = format!("http://{}", escucha.local_addr().unwrap());
    let motor = Router::new().route("/api/tags", get(inventario)).route("/api/chat", post(completar))
        .with_state(invocaciones.clone());
    let tarea = tokio::spawn(async move { axum::serve(escucha, motor).await.unwrap() });
    let trabajadores = Supervisor::iniciar(Path::new(env!("CARGO_BIN_EXE_sircle")), &direccion).await.unwrap();
    servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap().con_trabajadores(trabajadores.clone()));
    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    let mut titulares = Vec::new();
    for numero in 0..5 {
        let alumno = format!("estudiante-aislamiento-{numero}");
        db.execute("INSERT INTO identidades VALUES (?1,'estudiante')", [&alumno]).unwrap();
        db.execute("INSERT INTO asignaciones VALUES ('lr-ensayo',?1,'docente-demo')", [&alumno]).unwrap();
        let (cookie, _) = servidor.entrar(&alumno).await;
        let alta = intento_lr::alta(&servidor, &cookie).await;
        assert_eq!(alta.estado, StatusCode::CREATED);
        let id = alta.cuerpo["intento_id"].as_str().unwrap();
        intento_lr::resolver_pre(&servidor, id);
        let ruta = format!("/api/intentos/{id}");
        let marcador = format!("control-privado-{numero}-i2");
        let respuesta = servidor.peticion("POST", &format!("{ruta}/turnos"), Some(&cookie),
            Some(CLAVE), Some(json!({"texto":format!("{PREGUNTA} {marcador}")}))).await;
        assert_eq!(respuesta.estado, StatusCode::CREATED);
        let consulta = format!("{ruta}/operacion?operacion_id={}", respuesta.cuerpo["operacion_id"].as_str().unwrap());
        let operacion = format!("{ruta}/operacion");
        let turno = respuesta.cuerpo["turno_id"].as_str().unwrap();
        let traza = format!("{ruta}/turnos/{turno}/traza");
        titulares.push((cookie, consulta, traza, respuesta.cuerpo, marcador, operacion));
    }
    assert_eq!(titulares.iter().map(|(_, _, _, cuerpo, _, _)| cuerpo["operacion_id"].as_str().unwrap())
        .collect::<std::collections::HashSet<_>>().len(), 5);

    db.execute("INSERT INTO identidades VALUES ('docente-sin-asignacion','docente')", []).unwrap();
    let (docente_ajeno, _) = servidor.entrar("docente-sin-asignacion").await;
    let (docente_asignado, _) = servidor.entrar("docente-demo").await;
    let mut cruces = 0;
    let comprobar_marcadores = |contenido: &str, propietario: usize| {
        for (indice, (_, _, _, _, marcador, _)) in titulares.iter().enumerate() {
            assert_eq!(contenido.contains(marcador), indice == propietario);
        }
    };
    for (origen, (cookie, _, _, _, _, _)) in titulares.iter().enumerate() {
        for (destino, (_, consulta, traza, cuerpo, _, operacion)) in titulares.iter().enumerate() {
            let lectura = servidor.consultar("GET", consulta, Some(cookie), None).await;
            if origen == destino {
                assert_eq!(lectura.estado, StatusCode::OK);
                assert_eq!(&lectura.cuerpo, cuerpo);
                let con_clave = servidor.peticion("GET", operacion, Some(cookie), Some(CLAVE), None).await;
                assert_eq!(&con_clave.cuerpo, cuerpo);
                let traza_propia = servidor.consultar("GET", traza, Some(&docente_asignado), None).await;
                assert_eq!(traza_propia.estado, StatusCode::OK);
                comprobar_marcadores(&lectura.cuerpo.to_string(), destino);
                comprobar_marcadores(&traza_propia.cuerpo.to_string(), destino);
                let (pregunta, detalle) = db.query_row(
                    "SELECT t.pregunta,tr.detalle FROM turnos t JOIN trazas_turno tr ON tr.turno_id=t.id
                     WHERE t.id=?1", [cuerpo["turno_id"].as_str().unwrap()],
                    |fila| Ok((fila.get::<_, String>(0)?, fila.get::<_, String>(1)?)),
                ).unwrap();
                comprobar_marcadores(&pregunta, destino);
                comprobar_marcadores(&detalle, destino);
                assert_eq!(servidor.consultar("GET", traza, Some(&docente_ajeno), None).await.estado,
                    StatusCode::FORBIDDEN);
            } else {
                assert_eq!(lectura.estado, StatusCode::FORBIDDEN);
                let cuerpo_denegado = lectura.cuerpo.to_string();
                for (_, _, _, respuesta, marcador, _) in &titulares {
                    assert!(!cuerpo_denegado.contains(respuesta["operacion_id"].as_str().unwrap()));
                    assert!(!cuerpo_denegado.contains(marcador));
                }
                cruces += 1;
            }
        }
    }
    assert_eq!(cruces, 20);
    let efectos: i64 = db.query_row("SELECT count(*) FROM turnos", [], |fila| fila.get(0)).unwrap();
    assert_eq!(efectos, 5);
    {
        let invocadas = invocaciones.lock().unwrap();
        assert_eq!(invocadas.len(), 5);
        for (destino, (_, _, _, cuerpo, _, _)) in titulares.iter().enumerate() {
            let (_, entrada) = invocadas.iter().find(|(id, _)| Some(id.as_str()) == cuerpo["operacion_id"].as_str()).unwrap();
            comprobar_marcadores(&entrada.to_string(), destino);
        }
    }
    trabajadores.apagar().await;
    tarea.abort();
}

#[tokio::test]
async fn impide_lectura_reenvio_e_inferencia_ajenos_antes_de_enrutar() {
    let mut servidor = Servidor::nuevo();
    let invocaciones = Invocaciones::default();
    let escucha = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let direccion = format!("http://{}", escucha.local_addr().unwrap());
    let motor = Router::new().route("/api/tags", get(inventario)).route("/api/chat", post(completar))
        .with_state(invocaciones.clone());
    let tarea = tokio::spawn(async move { axum::serve(escucha, motor).await.unwrap() });
    let trabajadores = Supervisor::iniciar(Path::new(env!("CARGO_BIN_EXE_sircle")), &direccion).await.unwrap();
    servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap().con_trabajadores(trabajadores.clone()));

    let (titular, _) = servidor.entrar(intento_lr::ESTUDIANTE_LR).await;
    let (ajena, _) = servidor.entrar("estudiante-sin-asignacion").await;
    let (docente, _) = servidor.entrar("docente-demo").await;
    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    db.execute("INSERT INTO identidades VALUES ('otro-docente', 'docente')", []).unwrap();
    let (docente_ajeno, _) = servidor.entrar("otro-docente").await;

    let alta = intento_lr::alta(&servidor, &titular).await;
    let id = alta.cuerpo["intento_id"].as_str().unwrap();
    let vista = format!("/api/intentos/{id}");
    let turnos = format!("{vista}/turnos");
    let peticion = json!({"texto":PREGUNTA});
    let enviar = |cookie, clave| servidor.peticion("POST", &turnos, cookie, Some(clave), Some(peticion.clone()));
    let recuentos = || {
        let total: i64 = db.query_row("SELECT count(*) FROM turnos WHERE intento_id=?1", [id], |fila| fila.get(0)).unwrap();
        json!({ "llamadas_chat": invocaciones.lock().unwrap().len(), "turnos": total })
    };
    let pre = enviar(Some(&titular), CLAVE).await;
    assert_eq!(pre.estado, StatusCode::CONFLICT);
    let previo = recuentos();
    assert_eq!(previo, json!({ "llamadas_chat": 0, "turnos": 0 }));
    intento_lr::resolver_pre(&servidor, id);
    let propio = enviar(Some(&titular), CLAVE).await;
    assert_eq!(propio.estado, StatusCode::CREATED);
    let antes = recuentos();
    assert_eq!(antes, json!({ "llamadas_chat": 1, "turnos": 1 }));
    assert_eq!(invocaciones.lock().unwrap().iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(),
        [propio.cuerpo["operacion_id"].as_str().unwrap()]);

    let traza = format!("{turnos}/{}/traza", propio.cuerpo["turno_id"].as_str().unwrap());
    let mut matriz = Vec::new();
    let marcadores = ["intento_id", "turno_id", "operacion_id", "pregunta", "respuesta"]
        .map(|campo| propio.cuerpo[campo].as_str().expect("marcador confirmado"));
    let mut denegaciones = 0;
    let mut comprobar_denegacion = |respuesta: &fixtures::Respuesta| {
        if respuesta.estado.is_client_error() {
            let cuerpo = respuesta.cuerpo.to_string();
            for marcador in marcadores {
                assert!(!cuerpo.contains(marcador), "la respuesta denegada expuso un dato propio");
            }
            denegaciones += 1;
        }
    };
    comprobar_denegacion(&pre);
    for (actor, sesion, lectura, reenvio, nueva, lectura_traza) in [
        ("titular", Some(titular.as_str()), 200, 200, None, 403),
        ("estudiante ajeno", Some(ajena.as_str()), 403, 403, Some(403), 403),
        ("docente asignado", Some(docente.as_str()), 403, 403, Some(403), 200),
        ("docente ajeno", Some(docente_ajeno.as_str()), 403, 403, Some(403), 403),
        ("sin sesion", None, 401, 401, Some(401), 401),
    ] {
        let obtenida = servidor.consultar("GET", &vista, sesion, None).await;
        let repetida = enviar(sesion, CLAVE).await;
        let detalle = servidor.consultar("GET", &traza, sesion, None).await;
        assert_eq!(obtenida.estado.as_u16(), lectura);
        assert_eq!(repetida.estado.as_u16(), reenvio);
        assert_eq!(detalle.estado.as_u16(), lectura_traza);
        comprobar_denegacion(&obtenida);
        comprobar_denegacion(&repetida);
        comprobar_denegacion(&detalle);
        if lectura == 200 {
            assert_eq!(obtenida.cuerpo["version_caso"], alta.cuerpo["version_caso"]);
            assert_eq!(obtenida.cuerpo["turnos"], json!([propio.cuerpo]));
            assert_eq!(repetida.cuerpo, propio.cuerpo);
        } else {
            for cuerpo in [&obtenida.cuerpo, &repetida.cuerpo] {
                assert!(cuerpo.get("turno_id").is_none() && cuerpo.get("intento_id").is_none());
            }
        }
        if let Some(estado) = nueva {
            let resultado = enviar(sesion, "t041-clave-nueva").await;
            assert_eq!(resultado.estado.as_u16(), estado);
            comprobar_denegacion(&resultado);
        }
        assert_eq!(recuentos(), antes);
        matriz.push(json!({ "actor": actor, "leer": lectura, "reenviar": reenvio,
            "operacion_nueva": nueva, "leer_traza": lectura_traza, "recuentos": recuentos() }));
    }

    db.execute("UPDATE actividades SET habilitada=0 WHERE id='lr-ensayo'", []).unwrap();
    let inhabilitada = enviar(Some(&titular), CLAVE).await;
    assert_eq!(inhabilitada.estado, StatusCode::FORBIDDEN);
    comprobar_denegacion(&inhabilitada);
    assert_eq!(servidor.consultar("GET", &traza, Some(&docente), None).await.estado, StatusCode::FORBIDDEN);
    db.execute("UPDATE actividades SET habilitada=1 WHERE id='lr-ensayo'", []).unwrap();
    db.execute("UPDATE identidades SET rol='docente' WHERE id='estudiante-lr'", []).unwrap();
    let rol_cambiado = enviar(Some(&titular), CLAVE).await;
    assert_eq!(rol_cambiado.estado, StatusCode::FORBIDDEN);
    comprobar_denegacion(&rol_cambiado);
    db.execute("UPDATE identidades SET rol='estudiante' WHERE id='estudiante-lr'", []).unwrap();
    db.execute("UPDATE intentos SET estado='entregado' WHERE id=?1", [id]).unwrap();
    let tardia = enviar(Some(&titular), "t041-tardia").await;
    assert_eq!(tardia.estado, StatusCode::CONFLICT);
    comprobar_denegacion(&tardia);
    assert_eq!(denegaciones, 20);
    assert_eq!(enviar(Some(&titular), CLAVE).await.cuerpo, propio.cuerpo);
    db.execute("UPDATE intentos SET estado='atencion', fase='otra-fase' WHERE id=?1", [id]).unwrap();
    assert_eq!(enviar(Some(&titular), "t041-fase").await.estado, StatusCode::CONFLICT);
    let version_otro_caso = db.query_row(
        "SELECT id FROM versiones_clinicas WHERE escenario_id<>'P01' LIMIT 1", [],
        |fila| fila.get::<_, i64>(0),
    ).unwrap();
    assert!(db.execute("UPDATE intentos SET version_caso_id=?1 WHERE id=?2",
        rusqlite::params![version_otro_caso,id]).is_err());
    assert_eq!(recuentos(), antes);
    trabajadores.apagar().await;
    tarea.abort();

    println!("EVIDENCIA {}", json!({
        "intento": id, "turno_propio": propio.cuerpo, "pre_http": pre.estado.as_u16(),
        "antes_de_confirmar": previo, "matriz": matriz, "antes_de_pruebas_de_acceso": antes,
        "despues_de_pruebas_de_acceso": recuentos(), "actividad_inhabilitada_http": inhabilitada.estado.as_u16(),
        "rol_cambiado_http": rol_cambiado.estado.as_u16(), "operacion_tardia_http": tardia.estado.as_u16(),
        "motor": "doble HTTP con contador de peticiones efectivas a /api/chat",
        "denegaciones": denegaciones, "marcadores_protegidos": marcadores.len(),
    }));
}

#[tokio::test]
async fn el_literal_legado_no_invoca_y_la_variante_contextual_invoca_una_vez() {
    let mut servidor = Servidor::nuevo();
    let invocaciones = Invocaciones::default();
    let escucha = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let direccion = format!("http://{}", escucha.local_addr().unwrap());
    let motor = Router::new()
        .route("/api/tags", get(inventario))
        .route("/api/chat", post(completar))
        .with_state(invocaciones.clone());
    let tarea = tokio::spawn(async move { axum::serve(escucha, motor).await.unwrap() });
    let trabajadores = Supervisor::iniciar(Path::new(env!("CARGO_BIN_EXE_sircle")), &direccion)
        .await.unwrap();
    servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap().con_trabajadores(trabajadores.clone()));
    let (cookie, _) = servidor.entrar(intento_lr::ESTUDIANTE_LR).await;
    let alta = intento_lr::alta(&servidor, &cookie).await;
    let intento = alta.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor, intento);
    let ruta = format!("/api/intentos/{intento}/turnos");

    let literal = servidor.peticion("POST", &ruta, Some(&cookie), Some("t056-literal"),
        Some(json!({"sugerencia_id":"inicio","texto":"¿Desde cuándo comenzó?"}))).await;
    assert_eq!(literal.estado, StatusCode::CREATED);
    assert_eq!(literal.cuerpo["hablante"], "LR");
    assert!(invocaciones.lock().unwrap().is_empty());

    let enviar = || servidor.peticion("POST", &ruta, Some(&cookie), Some("t056-contextual"),
        Some(json!({"texto":PREGUNTA})));
    let contextual = enviar().await;
    assert_eq!(contextual.estado, StatusCode::CREATED);
    assert_eq!(contextual.cuerpo["respuesta"], literal.cuerpo["respuesta"]);
    let reenvio = enviar().await;
    assert_eq!(reenvio.estado, StatusCode::OK);
    assert_eq!(reenvio.cuerpo, contextual.cuerpo);
    let llamadas = invocaciones.lock().unwrap();
    assert_eq!(llamadas.len(), 1);
    assert_eq!(llamadas[0].0, contextual.cuerpo["operacion_id"].as_str().unwrap());
    drop(llamadas);
    let material = json!({"texto":"CUÁNDO EMPEZÓ LA   DISNEA"});
    let anterior = servidor.peticion("POST", &ruta, Some(&cookie), Some("t068-legado"),
        Some(material.clone())).await;
    assert_eq!(anterior.estado, StatusCode::CREATED);
    assert_eq!(invocaciones.lock().unwrap().len(), 2);

    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    db.execute("INSERT INTO asignaciones VALUES ('lr-ensayo','estudiante-sin-asignacion','docente-demo')", []).unwrap();
    servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap()
        .con_catalogo_ensayo().con_trabajadores(trabajadores));
    let (sesion, _) = servidor.entrar("estudiante-sin-asignacion").await;
    let alta_ensayo = intento_lr::alta(&servidor, &sesion).await;
    let id_ensayo = alta_ensayo.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor, id_ensayo);
    let ensayo = servidor.peticion("POST", &format!("/api/intentos/{id_ensayo}/turnos"), Some(&sesion),
        Some("t068-ensayo"), Some(material)).await;
    assert_eq!(ensayo.estado, StatusCode::CREATED);
    assert_eq!(ensayo.cuerpo["respuesta"], anterior.cuerpo["respuesta"]);
    assert_eq!(ensayo.cuerpo["hablante"], "LR");
    assert_eq!(invocaciones.lock().unwrap().len(), 2);
    println!("T068_PAR {}", json!({"voz":"LR","llamadas_legado":1,"llamadas_ensayo":0,
        "respuesta_legado":anterior.cuerpo["respuesta"],"respuesta_ensayo":ensayo.cuerpo["respuesta"]}));
    tarea.abort();
}

#[tokio::test]
async fn compara_llamadas_por_voz_en_catalogo_legado_y_de_ensayo() {
    use sircle::agentes::{dan_sparks::perfil as dan, nannu::perfil as nannu};

    for (actividad, voz, texto, hecho) in [
        ("lr-ensayo", "LR", "QUÉ ANTECEDENTES MÉDICOS HAY EN SU   FAMILIA BIOLÓGICA.", "lr-antecedentes-familiares"),
        (nannu::ACTIVIDAD, nannu::PACIENTE, "LE DUELE EL PECHO CUANDO RESPIRA.", "p02-dolor"),
        (nannu::ACTIVIDAD, nannu::ACOMPANANTE, "LA HA VISTO EXPULSAR FLEMA AL TOSER.", "p02-tos-productiva"),
        (dan::ACTIVIDAD, dan::HABLANTE, "CUÁNDO EMPEZÓ LA   FALTA DE AIRE.", "p03-inicio"),
    ] {
        let llamadas = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let contador = llamadas.clone();
        let escucha = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let direccion = format!("http://{}", escucha.local_addr().unwrap());
        let motor = Router::new().route("/api/tags", get(inventario)).route("/api/chat", post(move || {
            let contador = contador.clone();
            async move {
                contador.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                Json(json!({"model":MODELO,"done":true,"message":{"content":json!({"hecho_id":hecho}).to_string()}}))
            }
        }));
        let tarea = tokio::spawn(async move { axum::serve(escucha, motor).await.unwrap() });
        let trabajadores = Supervisor::iniciar(Path::new(env!("CARGO_BIN_EXE_sircle")), &direccion).await.unwrap();
        let mut respuestas = Vec::new();
        for ensayo in [false, true] {
            let mut servidor = Servidor::nuevo();
            let estado = Estado::con_base(servidor.db.clone()).unwrap().con_trabajadores(trabajadores.clone());
            servidor.app = router(if ensayo { estado.con_catalogo_ensayo() } else { estado });
            let db = sqlite::abrir_existente(&servidor.db).unwrap();
            db.execute("UPDATE actividades SET habilitada=1 WHERE id=?1", [actividad]).unwrap();
            db.execute("INSERT OR IGNORE INTO asignaciones VALUES (?1,'estudiante-lr','docente-demo')", [actividad]).unwrap();
            let (cookie, _) = servidor.entrar(intento_lr::ESTUDIANTE_LR).await;
            let alta = servidor.peticion("POST", "/api/intentos", Some(&cookie), Some(actividad),
                Some(json!({"actividad_id":actividad}))).await;
            assert_eq!(alta.estado, StatusCode::CREATED);
            let intento = alta.cuerpo["intento_id"].as_str().unwrap();
            intento_lr::resolver_pre(&servidor, intento);
            let turno = servidor.peticion("POST", &format!("/api/intentos/{intento}/turnos"), Some(&cookie),
                Some("t068-par-voz"), Some(json!({"texto":texto,"destinatario":voz}))).await;
            assert_eq!(turno.estado, StatusCode::CREATED, "{voz}: {}", turno.cuerpo);
            assert_eq!(turno.cuerpo["hablante"], voz);
            assert_eq!(llamadas.load(std::sync::atomic::Ordering::Relaxed), 1);
            respuestas.push(turno.cuerpo["respuesta"].clone());
        }
        assert_eq!(respuestas[0], respuestas[1]);
        println!("T068_PAR {}", json!({"voz":voz,"llamadas_legado":1,"llamadas_ensayo":0,
            "respuesta_legado":respuestas[0],"respuesta_ensayo":respuestas[1]}));
        tarea.abort();
    }
}
