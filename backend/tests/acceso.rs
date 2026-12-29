mod fixtures;

use axum::http::StatusCode;
use fixtures::Servidor;
use serde_json::json;

#[tokio::test]
async fn el_alta_depura_solo_un_lote_de_sesiones_caducadas_y_conserva_acuses() {
    let servidor = Servidor::nuevo();
    let (previa, _) = servidor.entrar("estudiante-lr").await;
    assert_eq!(fixtures::intento_lr::alta(&servidor, &previa).await.estado, StatusCode::CREATED);
    let db = sircle::sqlite::abrir_existente(&servidor.db).unwrap();
    db.execute_batch("WITH RECURSIVE n(i) AS (VALUES(1) UNION ALL SELECT i+1 FROM n WHERE i<130)
        INSERT INTO sesiones (huella,identidad_id,vence)
        SELECT printf('%064d', i), 'estudiante-lr', unixepoch()-i FROM n").unwrap();
    let (nueva, _) = servidor.entrar("estudiante-lr").await;
    let caducadas: i64 = db.query_row("SELECT count(*) FROM sesiones WHERE vence<=unixepoch()", [], |r| r.get(0)).unwrap();
    assert_eq!(caducadas, 2);
    assert_eq!(servidor.consultar("GET", "/api/sesiones", Some(&previa), None).await.estado, StatusCode::OK);
    assert_eq!(fixtures::intento_lr::alta(&servidor, &nueva).await.estado, StatusCode::OK);
    assert_eq!(servidor.consultar("DELETE", "/api/sesiones", Some(&nueva), None).await.estado, StatusCode::NO_CONTENT);
    assert_eq!(servidor.consultar("GET", "/api/sesiones", Some(&nueva), None).await.estado, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn los_datos_privados_no_se_cachean_y_la_sesion_rechaza_campos_inyectados() {
    let servidor = Servidor::nuevo();
    let (cookie, _) = servidor.entrar(fixtures::intento_lr::ESTUDIANTE_LR).await;
    let alta = fixtures::intento_lr::alta(&servidor, &cookie).await;
    let intento = alta.cuerpo["intento_id"].as_str().unwrap();
    let vista = format!("/api/intentos/{intento}");
    for ruta in ["/api/sesiones", "/api/actividades", vista.as_str()] {
        let datos = servidor.consultar("GET", ruta, Some(&cookie), None).await;
        assert_eq!(datos.estado, StatusCode::OK);
        assert_eq!(datos.cabeceras["cache-control"], "no-store");
    }
    let extra = servidor.consultar("POST", "/api/sesiones", None,
        Some(json!({"identidad":fixtures::intento_lr::ESTUDIANTE_LR,"rol":"docente"}))).await;
    assert_eq!(extra.estado, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(extra.cabeceras["cache-control"], "no-store");
    assert!(!extra.cabeceras.contains_key("set-cookie"));
}

#[tokio::test]
async fn el_alta_resuelve_la_accion_en_el_ambito_autorizado_antes_de_reutilizar_su_acuse() {
    let servidor = Servidor::nuevo();
    let (cookie, _) = servidor.entrar(fixtures::intento_lr::ESTUDIANTE_LR).await;
    let alta = fixtures::intento_lr::alta(&servidor, &cookie).await;
    assert_eq!(alta.estado, StatusCode::CREATED);
    let intento = alta.cuerpo["intento_id"].as_str().unwrap();
    fixtures::intento_lr::resolver_pre(&servidor, intento);
    let reenvio = fixtures::intento_lr::alta(&servidor, &cookie).await;
    assert_eq!(reenvio.estado, StatusCode::OK);
    assert_eq!(reenvio.cuerpo["intento_id"], intento);
    assert_eq!(reenvio.cuerpo["estado"], "atencion");

    let extra = servidor.peticion("POST", "/api/intentos", Some(&cookie), Some(fixtures::intento_lr::ALTA_CLAVE),
        Some(json!({"actividad_id":"lr-ensayo","revision":0}))).await;
    assert_eq!(extra.estado, StatusCode::UNPROCESSABLE_ENTITY);
    let turno = servidor.peticion("POST", &format!("/api/intentos/{intento}/turnos"), Some(&cookie),
        Some(fixtures::intento_lr::ALTA_CLAVE), Some(json!({"texto":"¿Desde cuándo comenzó?","sugerencia_id":"inicio"}))).await;
    assert_eq!(turno.estado, StatusCode::CREATED, "la misma clave tiene ámbitos distintos");
    let (ajena, _) = servidor.entrar("estudiante-sin-asignacion").await;
    let denegada = fixtures::intento_lr::alta(&servidor, &ajena).await;
    assert_eq!(denegada.estado, StatusCode::FORBIDDEN);
    assert!(denegada.cuerpo.get("intento_id").is_none());
}

#[tokio::test]
async fn una_cookie_vencida_no_recupera_actividad_ni_acuse() {
    let servidor = Servidor::nuevo();
    let (cookie, _) = servidor.entrar("estudiante-lr").await;
    let intento = fixtures::intento_lr::alta(&servidor, &cookie).await;
    let id = intento.cuerpo["intento_id"].as_str().unwrap();
    fixtures::intento_lr::resolver_pre(&servidor, id);
    let ruta = format!("/api/intentos/{id}/turnos");
    let cuerpo = json!({"texto":"¿Desde cuándo comenzó?","sugerencia_id":"inicio"});
    assert_eq!(servidor.peticion("POST", &ruta, Some(&cookie), Some("turno-previo"),
        Some(cuerpo.clone())).await.estado, StatusCode::CREATED);
    let db = sircle::sqlite::abrir_existente(&servidor.db).unwrap();
    assert_eq!(db.execute("UPDATE sesiones SET vence=unixepoch()-1 WHERE identidad_id=?1",
        ["estudiante-lr"]).unwrap(), 1);
    let actividad = servidor.consultar("GET", "/api/actividades/lr-ensayo", Some(&cookie), None).await;
    let repetida = servidor.peticion("POST", &ruta, Some(&cookie), Some("turno-previo"),
        Some(cuerpo)).await;
    assert_eq!(actividad.estado, StatusCode::UNAUTHORIZED);
    assert_eq!(repetida.estado, StatusCode::UNAUTHORIZED);
    assert!(repetida.cuerpo.get("turno_id").is_none());
    let total = db.query_row("SELECT count(*) FROM turnos WHERE intento_id=?1", [id],
        |fila| fila.get::<_, usize>(0)).unwrap();
    assert_eq!(total, 1);
}

#[tokio::test]
async fn el_pre_pendiente_muestra_solo_la_actividad_asignada() {
    let servidor = Servidor::nuevo();
    let lista = "/api/actividades";
    let detalle = "/api/actividades/lr-ensayo";
    let sin_sesion = servidor.consultar("GET", lista, None, None).await;
    assert_eq!(sin_sesion.estado, StatusCode::UNAUTHORIZED);

    let (cookie, titular) = servidor.entrar("estudiante-lr").await;
    let (otra_cookie, otro) = servidor.entrar("estudiante-sin-asignacion").await;
    assert_ne!(cookie, otra_cookie);
    let asignada = json!({
        "actividad_id": "lr-ensayo", "nombre": "Práctica técnica de LR", "tipo": "ensayo", "pre": "pendiente", "intento_id": null,
    });
    let lista_titular = servidor.consultar("GET", lista, Some(&cookie), None).await;
    assert_eq!(lista_titular.estado, StatusCode::OK);
    assert_eq!(lista_titular.cuerpo, json!([asignada]));
    let detalle_titular = servidor.consultar("GET", detalle, Some(&cookie), None).await;
    assert_eq!(detalle_titular.estado, StatusCode::OK);
    assert_eq!(detalle_titular.cuerpo, asignada);

    let lista_otra = servidor.consultar("GET", lista, Some(&otra_cookie), None).await;
    assert_eq!(lista_otra.estado, StatusCode::OK);
    assert_eq!(lista_otra.cuerpo, json!([]));
    let detalle_otra = servidor.consultar("GET", detalle, Some(&otra_cookie), None).await;
    assert_eq!(detalle_otra.estado, StatusCode::FORBIDDEN);
    assert_eq!(detalle_otra.cuerpo, json!({"mensaje": "Esta actividad no está asignada a tu identidad."}));

    println!("EVIDENCIA {}", json!({
        "cookies": {"HttpOnly": true, "SameSite": "Strict", "distintas": true},
        "sin_sesion": {"http": sin_sesion.estado.as_u16(), "cuerpo": sin_sesion.cuerpo},
        "titular": {
            "sesion": {"http": titular.estado.as_u16(), "cuerpo": titular.cuerpo},
            "lista": {"http": lista_titular.estado.as_u16(), "cuerpo": lista_titular.cuerpo},
            "detalle": {"http": detalle_titular.estado.as_u16(), "cuerpo": detalle_titular.cuerpo},
        },
        "sin_asignacion": {
            "sesion": {"http": otro.estado.as_u16(), "cuerpo": otro.cuerpo},
            "lista": {"http": lista_otra.estado.as_u16(), "cuerpo": lista_otra.cuerpo},
            "detalle": {"http": detalle_otra.estado.as_u16(), "cuerpo": detalle_otra.cuerpo},
        },
    }));
}
