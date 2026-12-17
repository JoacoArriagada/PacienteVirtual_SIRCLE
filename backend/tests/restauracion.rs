mod fixtures;

use std::path::Path;

use axum::http::StatusCode;
use fixtures::{Servidor, intento_lr};
use serde_json::json;
use sircle::{modules::escenarios::importacion, sqlite};

#[test]
fn el_estado_rechaza_una_base_ausente_y_no_la_crea() {
    let directorio = tempfile::tempdir().unwrap();
    let ruta = directorio.path().join("ausente.sqlite");
    assert!(sircle::app::estado::Estado::con_base(ruta.clone()).is_err());
    assert!(!ruta.exists());
}

#[test]
fn el_estado_rechaza_una_version_desconocida() {
    let servidor = Servidor::nuevo();
    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    db.pragma_update(None, "user_version", 999).unwrap();
    assert!(sircle::app::estado::Estado::con_base(servidor.db.clone()).is_err());
}

#[tokio::test]
async fn migrar_desde_v26_conserva_huellas_y_acuses_al_repetir() {
    let servidor = Servidor::nuevo();
    let (cookie, _) = servidor.entrar(intento_lr::ESTUDIANTE_LR).await;
    let alta = intento_lr::alta(&servidor, &cookie).await;
    let intento = alta.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor, intento);
    let turno = servidor.peticion("POST", &format!("/api/intentos/{intento}/turnos"),
        Some(&cookie), Some("confirmada"),
        Some(json!({"texto":"¿Desde cuándo comenzó?","sugerencia_id":"inicio"}))).await;
    assert_eq!(turno.estado, StatusCode::CREATED);

    let directorio = tempfile::tempdir().unwrap();
    let copia = directorio.path().join("legada.sqlite");
    sqlite::respaldar(&servidor.db, &copia).unwrap();
    let mut db = sqlite::abrir_existente(&copia).unwrap();
    if db.pragma_query_value(None, "user_version", |fila| fila.get::<_, i64>(0)).unwrap() >= 27 {
        db.execute_batch("DROP TABLE ejecuciones; DROP TABLE epoca_inferencia;
            DROP INDEX reservas_un_activo_por_intento;
            DROP INDEX reservas_operacion_publica;
            ALTER TABLE reservas_operaciones DROP COLUMN operacion_id;
            ALTER TABLE reservas_operaciones DROP COLUMN llegada_ms;
            ALTER TABLE reservas_operaciones DROP COLUMN revision;").unwrap();
    }
    db.pragma_update(None, "user_version", 26).unwrap();
    let identidad = intento_lr::ESTUDIANTE_LR;
    let huella = "a".repeat(64);
    db.execute("INSERT INTO reservas_operaciones (identidad_id,ambito,clave,huella,toma_id,vence)
        VALUES (?1,?2,'legada',?3,'toma-legada',0)", rusqlite::params![identidad,intento,huella]).unwrap();
    let leer_acuse = |db: &rusqlite::Connection| -> (String, String) {
        db.query_row("SELECT huella,respuesta FROM operaciones WHERE identidad_id=?1 AND ambito=?2
            AND clave='confirmada'", [identidad,intento], |fila| Ok((fila.get(0)?,fila.get(1)?))).unwrap()
    };
    let acuse = leer_acuse(&db);
    for _ in 0..2 {
        sqlite::migrar(&mut db).unwrap();
        let version: i64 = db.pragma_query_value(None, "user_version", |fila| fila.get(0)).unwrap();
        assert!(version >= 27);
        assert_eq!(leer_acuse(&db), acuse);
        let (legada, id_publico): (String, String) = db.query_row("SELECT huella,operacion_id
            FROM reservas_operaciones WHERE toma_id='toma-legada'", [],
            |fila| Ok((fila.get(0)?, fila.get(1)?))).unwrap();
        assert_eq!(legada, huella);
        assert_eq!(id_publico.len(), 32);
        let integridad: String = db.query_row("PRAGMA integrity_check", [], |fila| fila.get(0)).unwrap();
        assert_eq!(integridad, "ok");
        let problemas: i64 = db.query_row("SELECT count(*) FROM pragma_foreign_key_check", [],
            |fila| fila.get(0)).unwrap();
        assert_eq!(problemas, 0);
    }

    drop(db);
    let restaurada = Servidor::copiar(&copia);
    let nueva = restaurada.peticion("POST", &format!("/api/intentos/{intento}/turnos"),
        Some(&cookie), Some("despues-de-migrar"),
        Some(json!({"texto":"¿Desde cuándo comenzó?","sugerencia_id":"inicio"}))).await;
    assert_eq!(nueva.estado, StatusCode::CREATED);

    let posterior = directorio.path().join("con-escrituras-posteriores.sqlite");
    sqlite::respaldar(&restaurada.db, &posterior).unwrap();
    let respaldo = sqlite::abrir_existente(&posterior).unwrap();
    assert_eq!(leer_acuse(&respaldo), acuse);
    let turnos = respaldo.query_row("SELECT count(*) FROM turnos WHERE intento_id=?1",
        [intento], |fila| fila.get::<_, usize>(0)).unwrap();
    assert_eq!(turnos, 2);
}

#[tokio::test]
async fn respalda_y_reabre_el_mismo_intento_en_otra_base() {
    let servidor = Servidor::nuevo();
    let (cookie, _) = servidor.entrar(intento_lr::ESTUDIANTE_LR).await;
    let alta = intento_lr::alta(&servidor, &cookie).await;
    let id = alta.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor, id);
    let ruta = format!("/api/intentos/{id}");
    let turno = servidor.peticion("POST", &format!("{ruta}/turnos"), Some(&cookie), Some("turno"),
        Some(json!({"texto":"¿Desde cuándo comenzó?","sugerencia_id":"inicio"}))).await;
    assert_eq!(turno.estado, StatusCode::CREATED);
    let medicion = servidor.peticion("POST", &format!("{ruta}/mediciones"), Some(&cookie), Some("presion"),
        Some(json!({"instrumento":"presion","accion":"toma_completa"}))).await;
    assert_eq!(medicion.estado, StatusCode::CREATED);
    let original = servidor.consultar("GET", &ruta, Some(&cookie), None).await.cuerpo;
    let fuentes = Path::new(env!("CARGO_MANIFEST_DIR")).join("../datos");
    let inventario = |db: &Path| importacion::preparar(db, &fuentes).unwrap().into_iter()
        .map(|fila| (fila.fuente_id, fila.revision_id, fila.version_id, fila.sha256)).collect::<Vec<_>>();
    let antes = inventario(&servidor.db);
    assert_eq!(antes.len(), 14);
    assert_eq!(inventario(&servidor.db), antes);
    let restaurada = Servidor::copiar(&servidor.db);
    assert!(sqlite::respaldar(&servidor.db, &restaurada.db).is_err());
    assert_eq!(inventario(&restaurada.db), antes);
    let vista = restaurada.consultar("GET", &ruta, Some(&cookie), None).await;
    assert_eq!(vista.estado, StatusCode::OK);
    assert_eq!(vista.cuerpo, original);
    assert_eq!(vista.cuerpo["turnos"][0]["turno_id"], turno.cuerpo["turno_id"]);
    assert_eq!(vista.cuerpo["mediciones"][0]["medicion_id"], medicion.cuerpo["medicion_id"]);
    let db = sqlite::abrir_existente(&restaurada.db).unwrap();
    let integridad: String = db.query_row("PRAGMA integrity_check", [], |fila| fila.get(0)).unwrap();
    assert_eq!(integridad, "ok");
}
