mod fixtures;

use axum::http::StatusCode;
use fixtures::{Servidor, intento_lr};
use serde_json::json;
use sircle::app::{estado::Estado, router::router};

#[tokio::test]
async fn un_apunte_sin_orden_no_crea_un_hallazgo_y_no_puede_citar_una_medicion_ajena() {
    let servidor = Servidor::nuevo();
    let db = sircle::sqlite::abrir_existente(&servidor.db).unwrap();
    fixtures::versiones_rubrica::asignar_segundo_estudiante(&db);
    let (ajena, _) = servidor.entrar(fixtures::versiones_rubrica::ESTUDIANTE_B).await;
    let alta_ajena = intento_lr::alta(&servidor, &ajena).await;
    let id_ajeno = alta_ajena.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor, id_ajeno);
    let medicion = servidor.peticion("POST", &format!("/api/intentos/{id_ajeno}/mediciones"), Some(&ajena),
        Some("medicion-ajena"), Some(json!({"instrumento":"presion","accion":"toma_completa"}))).await;
    assert_eq!(medicion.estado, StatusCode::CREATED);

    let (titular, _) = servidor.entrar(intento_lr::ESTUDIANTE_LR).await;
    let alta = intento_lr::alta(&servidor, &titular).await;
    let id = alta.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor, id);
    let ruta = format!("/api/intentos/{id}");
    let razonamiento = format!("{ruta}/razonamiento");
    let apunte = servidor.peticion("PUT", &razonamiento, Some(&titular), Some("apunte"),
        Some(json!({"revision_esperada":1,"apunte":"Quiero consultar un ECG; todavía no está ordenado."}))).await;
    assert_eq!(apunte.estado, StatusCode::OK);
    let ajena = servidor.peticion("PUT", &razonamiento, Some(&titular), Some("cita-ajena"), Some(json!({
        "revision_esperada":apunte.cuerpo["revision"],
        "hipotesis":[{"rol":"principal","titulo":"Hipótesis de ensayo","explicacion":"",
            "evidencias":[{"tipo":"medicion","origen_id":medicion.cuerpo["medicion_id"]}]}]
    }))).await;
    assert!(ajena.estado.is_client_error());
    assert!(!ajena.cuerpo.to_string().contains(medicion.cuerpo["medicion_id"].as_str().unwrap()));
    let vista = servidor.consultar("GET", &ruta, Some(&titular), None).await;
    for lista in ["ordenes","mediciones","exploraciones","turnos"] {
        assert_eq!(vista.cuerpo[lista], json!([]));
    }
    assert!(vista.cuerpo.get("borrador").is_none());
    assert_eq!(vista.cuerpo["revision"], apunte.cuerpo["revision"]);
    assert_eq!(vista.cuerpo["apuntes"], json!([apunte.cuerpo]));

    let discordante = servidor.peticion_con_revision("PUT", &razonamiento, Some(&titular), Some("revision-doble"),
        Some(1), Some(json!({"revision_esperada":2,"apunte":"No se puede guardar con dos revisiones distintas."}))).await;
    assert_eq!(discordante.estado, StatusCode::UNPROCESSABLE_ENTITY);
    let turno = servidor.peticion("POST", &format!("{ruta}/turnos"), Some(&titular), Some("inicio"),
        Some(json!({"texto":"¿Desde cuándo comenzó?","sugerencia_id":"inicio"}))).await;
    assert_eq!(turno.estado, StatusCode::CREATED);
    let presion = servidor.peticion("POST", &format!("{ruta}/mediciones"), Some(&titular), Some("presion-propia"),
        Some(json!({"instrumento":"presion","accion":"toma_completa"}))).await;
    assert_eq!(presion.estado, StatusCode::CREATED);
    let orden = servidor.peticion("POST", &format!("{ruta}/ordenes"), Some(&titular), Some("ecg-propio"),
        Some(json!({"examen":"ecg-inicial","accion":"confirmar"}))).await;
    assert_eq!(orden.estado, StatusCode::CREATED);
    let ecg = format!("{ruta}/ordenes/{}", orden.cuerpo["orden_id"].as_str().unwrap());
    let informe = servidor.consultar("GET", &ecg, Some(&titular), None).await;
    assert_eq!(informe.estado, StatusCode::OK);
    let revision = orden.cuerpo["revision"].as_i64().unwrap() + 1;
    let hipotesis = json!([
        {"rol":"principal","titulo":"Hipótesis de ensayo","explicacion":"","evidencias":[
            {"tipo":"turno","origen_id":turno.cuerpo["turno_id"]},
            {"tipo":"medicion","origen_id":presion.cuerpo["medicion_id"]}
        ]},
        {"rol":"alternativa","titulo":"Alternativa de ensayo","explicacion":"","evidencias":[
            {"tipo":"informe","origen_id":informe.cuerpo["informe_id"]}
        ]}
    ]);
    let borrador = servidor.peticion("PUT", &razonamiento, Some(&titular), Some("borrador-propio"),
        Some(json!({"revision_esperada":revision,"hipotesis":hipotesis}))).await;
    assert_eq!(borrador.estado, StatusCode::OK);
    assert_eq!(servidor.consultar("DELETE", "/api/sesiones", Some(&titular), None).await.estado, StatusCode::NO_CONTENT);
    let (sesion_nueva, _) = servidor.entrar(intento_lr::ESTUDIANTE_LR).await;
    let recuperada = servidor.consultar("GET", &ruta, Some(&sesion_nueva), None).await;
    assert_eq!(recuperada.cuerpo["borrador"], borrador.cuerpo);
    assert_eq!(recuperada.cuerpo["borrador"]["hipotesis"], hipotesis);
}

#[tokio::test]
async fn reabre_y_reenvia_el_mismo_intento_tecnico_con_pre_resuelto() {
    let mut servidor = Servidor::nuevo();
    let (cookie, _) = servidor.entrar(intento_lr::ESTUDIANTE_LR).await;
    let alta = intento_lr::alta(&servidor, &cookie).await;
    assert_eq!(alta.estado, StatusCode::CREATED);
    assert_eq!(alta.cuerpo["pre"], "pendiente");
    let id = alta.cuerpo["intento_id"].as_str().unwrap();
    let ruta = format!("/api/intentos/{id}");
    let antes_del_pre = servidor.consultar("GET", &ruta, Some(&cookie), None).await;
    for reservado in ["introduccion", "ficha", "indicaciones", "ayuda", "sugerencias", "respiraciones_simuladas", "turnos", "mediciones"] {
        assert!(antes_del_pre.cuerpo.get(reservado).is_none());
    }
    intento_lr::resolver_pre(&servidor, id);
    intento_lr::resolver_pre(&servidor, id);

    let vista = servidor.consultar("GET", &ruta, Some(&cookie), None).await;
    assert_eq!(vista.estado, StatusCode::OK);
    assert_eq!(vista.cuerpo["tipo"], "ensayo");
    assert_eq!(vista.cuerpo["caso"], "P01");
    assert_eq!(vista.cuerpo["estudiante_id"], intento_lr::ESTUDIANTE_LR);
    assert_eq!(vista.cuerpo["actividad_id"], "lr-ensayo");
    assert_eq!(vista.cuerpo["pre"], "omitido");
    assert_eq!(vista.cuerpo["fase"], "inicial");
    assert_eq!(vista.cuerpo["estado"], "atencion");
    assert_eq!(vista.cuerpo["introduccion"]["paciente"], "LR");
    assert_eq!(vista.cuerpo["ficha"]["datos"][0]["valor"], "148/85 mmHg");
    assert_eq!(vista.cuerpo["ayuda"]["origen"], "docente");
    assert!(!vista.cuerpo["indicaciones"].as_array().unwrap().is_empty());
    assert_eq!(vista.cuerpo["revision"], 1);
    assert!(vista.cuerpo["version_caso"].as_str().unwrap().starts_with("ensayo-originales-"));
    assert_eq!(vista.cuerpo["version_rubrica"], "rubrica-ensayo-v1");
    assert_eq!(vista.cuerpo["version_instrumento"], "instrumento-ensayo-v1");

    let salida = servidor.consultar("DELETE", "/api/sesiones", Some(&cookie), None).await;
    assert_eq!(salida.estado, StatusCode::NO_CONTENT);
    servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap());
    let expirada = servidor.consultar("GET", &ruta, Some(&cookie), None).await;
    assert_eq!(expirada.estado, StatusCode::UNAUTHORIZED);
    let (cookie_nueva, _) = servidor.entrar(intento_lr::ESTUDIANTE_LR).await;
    let lista = servidor.consultar("GET", "/api/actividades", Some(&cookie_nueva), None).await;
    assert_eq!(lista.cuerpo[0]["intento_id"], id);
    assert_eq!(lista.cuerpo[0]["pre"], "omitido");
    let recuperado = servidor.consultar("GET", &ruta, Some(&cookie_nueva), None).await;
    let reenvio = intento_lr::alta(&servidor, &cookie_nueva).await;
    assert_eq!(recuperado.estado, StatusCode::OK);
    assert_eq!(recuperado.cuerpo, vista.cuerpo);
    assert_eq!(reenvio.estado, StatusCode::OK);
    let mut vista_base = vista.cuerpo.clone();
    assert_eq!(vista_base.as_object_mut().unwrap().remove("mediciones"), Some(json!([])));
    assert_eq!(vista_base.as_object_mut().unwrap().remove("turnos"), Some(json!([])));
    assert_eq!(vista_base.as_object_mut().unwrap().remove("exploraciones"), Some(json!([])));
    assert_eq!(vista_base.as_object_mut().unwrap().remove("ordenes"), Some(json!([])));
    assert_eq!(vista_base.as_object_mut().unwrap().remove("apuntes"), Some(json!([])));
    let disponibles = vista_base.as_object_mut().unwrap().remove("evidencias").unwrap();
    assert_eq!(disponibles.as_array().unwrap().len(), 1);
    assert_eq!(disponibles[0]["categoria"], "orientacion");
    for seccion in ["introduccion", "ficha", "indicaciones", "ayuda", "sugerencias", "respiraciones_simuladas"] {
        vista_base.as_object_mut().unwrap().remove(seccion).unwrap();
    }
    assert_eq!(reenvio.cuerpo, vista_base);

    let (otra, _) = servidor.entrar("estudiante-sin-asignacion").await;
    let ajena = servidor.consultar("GET", &ruta, Some(&otra), None).await;
    assert_eq!(ajena.estado, StatusCode::FORBIDDEN);
    let otro_alta = intento_lr::alta(&servidor, &otra).await;
    assert_eq!(otro_alta.estado, StatusCode::FORBIDDEN);

    println!("EVIDENCIA {}", json!({
        "alta": {"http": alta.estado.as_u16(), "clave": intento_lr::ALTA_CLAVE, "cuerpo": alta.cuerpo},
        "antes_de_salir": vista.cuerpo,
        "tras_reabrir": recuperado.cuerpo,
        "tras_reenviar": {"http": reenvio.estado.as_u16(), "cuerpo": reenvio.cuerpo},
        "actividad_reabierta": lista.cuerpo[0],
        "sesion_cerrada_http": expirada.estado.as_u16(),
        "vista_ajena_http": ajena.estado.as_u16(),
    }));
}
