mod fixtures;

use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use serde_json::{Value, json};
use sircle::app::{estado::Estado, router::router};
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
