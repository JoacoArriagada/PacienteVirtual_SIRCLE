mod fixtures;

use std::path::Path;

use axum::http::StatusCode;
use fixtures::{Servidor, intento_lr};
use serde_json::json;
use sircle::{modules::escenarios::importacion, sqlite};

fn proyectar_v26_en_copia(db: &mut rusqlite::Connection) -> rusqlite::Result<bool> {
    let tx = db.transaction()?;
    let datos_no_representables: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM ejecuciones) OR
                EXISTS(SELECT 1 FROM epoca_inferencia WHERE generacion<>0) OR
                EXISTS(SELECT 1 FROM reservas_operaciones WHERE vence>0 OR revision IS NOT NULL OR llegada_ms IS NOT NULL)",
        [], |fila| fila.get(0),
    )?;
    if datos_no_representables {
        return Ok(false);
    }
    fixtures::proyectar_trabajos_v30(&tx);
    tx.execute_batch("DROP TABLE referencias_turno; DROP TABLE intenciones_hechos;
        DROP TABLE catalogo_intento; DROP TABLE intenciones; DROP TABLE catalogos; DROP TABLE fichas_lr_verificadas;
        DROP TABLE ejecuciones; DROP TABLE epoca_inferencia;
        DROP INDEX reservas_un_activo_por_intento;
        DROP INDEX reservas_operacion_publica; ALTER TABLE hechos DROP COLUMN variantes; ALTER TABLE hechos DROP COLUMN tema;
        ALTER TABLE reservas_operaciones DROP COLUMN operacion_id;
        ALTER TABLE reservas_operaciones DROP COLUMN llegada_ms;
        ALTER TABLE reservas_operaciones DROP COLUMN revision;")?;
    tx.pragma_update(None, "user_version", 26)?;
    tx.commit()?;
    Ok(true)
}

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
async fn la_migracion_exige_conciliar_las_tomas_heredadas_antes_de_hacerlas_exclusivas() {
    let servidor = Servidor::nuevo();
    let (cookie, _) = servidor.entrar(intento_lr::ESTUDIANTE_LR).await;
    let alta = intento_lr::alta(&servidor, &cookie).await;
    let intento = alta.cuerpo["intento_id"].as_str().unwrap();
    let mut db = sqlite::abrir_existente(&servidor.db).unwrap();
    assert!(proyectar_v26_en_copia(&mut db).unwrap());
    let huella = "b".repeat(64);
    for clave in ["a", "b"] {
        db.execute("INSERT INTO reservas_operaciones (identidad_id,ambito,clave,huella,toma_id,vence)
            VALUES (?1,?2,?3,?4,?3,unixepoch()-1)",
            rusqlite::params![intento_lr::ESTUDIANTE_LR,intento,clave,huella]).unwrap();
    }
    let error = sqlite::migrar(&mut db).unwrap_err();
    assert!(error.to_string().contains("conciliar las reservas heredadas"));
    let version = |db: &rusqlite::Connection| db.pragma_query_value(None, "user_version", |fila| fila.get::<_, i64>(0)).unwrap();
    assert_eq!(version(&db), 26);
    assert_eq!(db.query_row("SELECT count(*) FROM reservas_operaciones WHERE vence>0 AND huella=?1", [&huella],
        |fila| fila.get::<_, i64>(0)).unwrap(), 2);
    assert!(db.prepare("SELECT operacion_id FROM reservas_operaciones").is_err());

    // El ensayo acredita el fin de una de las dos antes de liberar su reserva.
    db.execute("UPDATE reservas_operaciones SET vence=0 WHERE clave='a'", []).unwrap();
    sqlite::migrar(&mut db).unwrap();
    assert_eq!(version(&db), 31);
    assert_eq!(db.query_row("SELECT count(*) FROM reservas_operaciones WHERE vence>0 AND huella=?1", [&huella],
        |fila| fila.get::<_, i64>(0)).unwrap(), 1);
    assert_eq!(db.query_row("SELECT generacion FROM epoca_inferencia WHERE id=1", [],
        |fila| fila.get::<_, i64>(0)).unwrap(), 0);
    assert_eq!(db.query_row("SELECT count(DISTINCT operacion_id) FROM reservas_operaciones", [],
        |fila| fila.get::<_, i64>(0)).unwrap(), 2);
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
    // Representa la base anterior al registro de ejecuciones, solo en la fixture inicial.
    db.execute("DELETE FROM ejecuciones", []).unwrap();
    assert!(proyectar_v26_en_copia(&mut db).unwrap());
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
        assert_eq!(version, 31);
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
    let mut respaldo = sqlite::abrir_existente(&posterior).unwrap();
    assert_eq!(leer_acuse(&respaldo), acuse);
    let contenido = |db: &rusqlite::Connection| -> (String, String) {
        let acuses = db.query_row(
            "SELECT json_group_array(json_array(clave,huella,respuesta)) FROM
             (SELECT clave,huella,respuesta FROM operaciones WHERE ambito=?1 ORDER BY clave)",
            [intento], |fila| fila.get(0),
        ).unwrap();
        let vinculos = db.query_row(
            "SELECT json_group_array(json_array(id,turno_id,operacion_id)) FROM
             (SELECT t.id,tr.turno_id,tr.operacion_id FROM turnos t JOIN trazas_turno tr ON tr.turno_id=t.id
              WHERE t.intento_id=?1 ORDER BY t.orden)",
            [intento], |fila| fila.get(0),
        ).unwrap();
        (acuses, vinculos)
    };
    let tras_escrituras = contenido(&respaldo);
    assert_eq!(serde_json::from_str::<serde_json::Value>(&tras_escrituras.1).unwrap().as_array().unwrap().len(), 2);
    assert!(!proyectar_v26_en_copia(&mut respaldo).unwrap(), "la escritura posterior creó una ejecución que v26 no representa");
    assert_eq!(contenido(&respaldo), tras_escrituras);
    assert_eq!(respaldo.query_row("SELECT count(*) FROM ejecuciones WHERE estado='confirmada'", [],
        |fila| fila.get::<_, i64>(0)).unwrap(), 1);
    sqlite::migrar(&mut respaldo).unwrap();
    assert_eq!(contenido(&respaldo), tras_escrituras);
    assert_eq!(respaldo.query_row("SELECT count(*) FROM pragma_foreign_key_check", [],
        |fila| fila.get::<_, i64>(0)).unwrap(), 0);

    respaldo.execute("UPDATE reservas_operaciones SET revision=1,llegada_ms=1 WHERE clave='legada'", []).unwrap();
    assert!(!proyectar_v26_en_copia(&mut respaldo).unwrap());
    assert_eq!(contenido(&respaldo), tras_escrituras);
    assert_eq!(respaldo.query_row("SELECT revision FROM reservas_operaciones WHERE clave='legada'", [],
        |fila| fila.get::<_, i64>(0)).unwrap(), 1);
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
    let fuentes = Path::new(env!("CARGO_MANIFEST_DIR")).join("../dataset");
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
