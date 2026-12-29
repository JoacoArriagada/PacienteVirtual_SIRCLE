mod fixtures;

use std::{fs, path::Path};

use axum::http::StatusCode;
use fixtures::Servidor;
use serde_json::json;
use sircle::{app::{estado::Estado,router::router},modules::escenarios::{formal, importacion}, sqlite};

#[tokio::test]
async fn habilita_lr_solo_con_tres_constancias_y_material_coincidente() {
    let mut inicial = Servidor::nuevo();
    let (cookie, _) = inicial.entrar("estudiante-lr").await;
    let alta = json!({"actividad_id":"lr-formal"});
    let sin_aprobacion = inicial.peticion("POST", "/api/intentos", Some(&cookie), Some("alta"), Some(alta.clone())).await;
    assert_eq!(sin_aprobacion.estado, StatusCode::FORBIDDEN);

    let base = sqlite::abrir_existente(&inicial.db).unwrap();
    let material = formal::borrador(&base, "lr-formal-prueba".into(), "instrumento-formal-prueba".into(), "1".into()).unwrap();
    drop(base);
    let carpeta = tempfile::tempdir().unwrap();
    let archivo = carpeta.path().join("actividad.json");
    let rubrica = carpeta.path().join("rubricas/1.json");
    fs::create_dir(rubrica.parent().unwrap()).unwrap();
    let mut actividad = material["actividad"].clone();
    let mut criterios = material["rubrica"].clone();
    fs::write(&archivo, actividad.to_string()).unwrap();
    fs::write(&rubrica, criterios.to_string()).unwrap();
    let fuentes = Path::new(env!("CARGO_MANIFEST_DIR")).join("../dataset");
    assert!(importacion::preparar_con_material(&inicial.db, &fuentes, false, Some(&archivo)).is_err());

    let huellas = formal::huellas(&archivo).unwrap();
    let constancia = |tipo: &str| {
        let campos = &huellas[tipo];
        json!({"tipo":"formal","docente_id":"docente-demo","fecha":"2026-11-25T00:00:00Z",
            "motivo":"Fixture de validación de las tres constancias",
            "codigo":campos["codigo"],"version":campos["version"],"sha256":campos["sha256"]})
    };
    actividad["clinica"]["aprobacion"] = constancia("clinica");
    actividad["instrumento"]["aprobacion"] = constancia("instrumento");
    criterios["aprobacion"] = constancia("rubrica");
    fs::write(&rubrica, criterios.to_string()).unwrap();
    actividad["instrumento"]["aprobacion"]["sha256"] = json!("incorrecta");
    fs::write(&archivo, actividad.to_string()).unwrap();
    assert!(importacion::preparar_con_material(&inicial.db, &fuentes, false, Some(&archivo)).is_err());
    actividad["instrumento"]["aprobacion"] = constancia("instrumento");
    fs::write(&archivo, actividad.to_string()).unwrap();
    for _ in 0..2 {
        importacion::preparar_con_material(&inicial.db, &fuentes, false, Some(&archivo)).unwrap();
    }

    inicial.app=router(Estado::con_base(inicial.db.clone()).unwrap().con_catalogo_ensayo());
    let intento = inicial.peticion("POST", "/api/intentos", Some(&cookie), Some("alta"), Some(alta)).await;
    assert_eq!(intento.estado, StatusCode::CREATED, "{}", intento.cuerpo);
    assert_eq!(intento.cuerpo["tipo"], "formal");
    assert_eq!(intento.cuerpo["version_caso"], "lr-formal-prueba");
    assert_eq!(intento.cuerpo["rubrica_sha256"], huellas["rubrica"]["sha256"]);
    assert_eq!(intento.cuerpo["version_instrumento"], "instrumento-formal-prueba");
    let db=sqlite::abrir_existente(&inicial.db).unwrap();
    let version:String=db.query_row("SELECT catalogo_version FROM catalogo_intento WHERE intento_id=?1",
        [intento.cuerpo["intento_id"].as_str().unwrap()],|r|r.get(0)).unwrap();
    assert_eq!(version,sircle::modules::entrevista::catalogo::VERSION_LEGADA);
    let ruta = format!("/api/intentos/{}", intento.cuerpo["intento_id"].as_str().unwrap());
    let pre = inicial.peticion("PUT", &format!("{ruta}/encuestas/pre"), Some(&cookie), Some("omitir"),
        Some(json!({"estado":"omitido"}))).await;
    assert_eq!(pre.estado, StatusCode::OK);
    let vista = inicial.consultar("GET", &ruta, Some(&cookie), None).await;
    assert_eq!(vista.cuerpo["ficha"]["datos"][0]["valor"], "148/85 mmHg");
    assert_eq!(vista.cuerpo["ficha"]["fuente"], "Triaje inicial de LR");
    let pulso = inicial.peticion("POST", &format!("{ruta}/mediciones"), Some(&cookie), Some("pulso"),
        Some(json!({"instrumento":"pulso","accion":"toma_completa"}))).await;
    assert_eq!(pulso.estado, StatusCode::CREATED);
    assert_eq!(pulso.cuerpo["valor"]["frecuencia"], 102);
}

#[tokio::test]
async fn la_segunda_actividad_responde_por_catalogo_sin_modelo_ni_aprendizaje() {
    let mut servidor = Servidor::nuevo();
    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    db.execute("UPDATE actividades SET habilitada=1 WHERE id='nannu-ensayo'", []).unwrap();
    db.execute("INSERT INTO asignaciones VALUES ('nannu-ensayo','estudiante-lr','docente-demo')", []).unwrap();
    drop(db);
    servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap().con_catalogo_ensayo());
    let leer_catalogo = || {
        let db = sqlite::abrir_existente(&servidor.db).unwrap();
        let mut consulta = db.prepare("SELECT version,huella FROM catalogos ORDER BY version").unwrap();
        consulta.query_map([], |fila| Ok((fila.get::<_, String>(0)?, fila.get::<_, String>(1)?)))
            .unwrap().collect::<rusqlite::Result<Vec<_>>>().unwrap()
    };
    let catalogo_antes = leer_catalogo();

    let (estudiante, _) = servidor.entrar("estudiante-lr").await;
    let alta = servidor.peticion("POST", "/api/intentos", Some(&estudiante), Some("alta-nannu-segundo"),
        Some(json!({"actividad_id":"nannu-ensayo"}))).await;
    assert_eq!(alta.estado, StatusCode::CREATED, "{}", alta.cuerpo);
    let intento = alta.cuerpo["intento_id"].as_str().unwrap();
    crate::fixtures::intento_lr::resolver_pre(&servidor, intento);

    // El router no tiene Ollama ni trabajadores configurados. Que Nannu responda
    // demuestra que esta salida usa el catálogo versionado y su hecho de P02.
    let ruta = format!("/api/intentos/{intento}/turnos");
    let turno = servidor.peticion("POST", &ruta, Some(&estudiante), Some("pregunta-p02-determinista"),
        Some(json!({"texto":"¿Te duele el pecho al respirar?","destinatario":"Nannu"}))).await;
    assert_eq!(turno.estado, StatusCode::CREATED, "{}", turno.cuerpo);
    assert_eq!(turno.cuerpo["agente"], "nannu");
    assert_eq!(turno.cuerpo["hablante"], "Nannu");

    let (docente, _) = servidor.entrar("docente-demo").await;
    let traza = servidor.consultar("GET", &format!("{ruta}/{}/traza", turno.cuerpo["turno_id"].as_str().unwrap()),
        Some(&docente), None).await;
    assert_eq!(traza.estado, StatusCode::OK);
    assert_eq!(traza.cuerpo["origen"], "catalogo");
    assert_eq!(traza.cuerpo["catalogo"]["intencion_id"], "dolor-pleuritico");
    assert_eq!(traza.cuerpo["hecho"]["id"], "p02-dolor");
    assert!(traza.cuerpo["invocacion"].is_null());
    assert_eq!(leer_catalogo(), catalogo_antes, "una respuesta en P02 no entrena ni modifica el catálogo");
}
