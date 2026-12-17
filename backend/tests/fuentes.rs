use rusqlite::{Error, ffi::SQLITE_CONSTRAINT_FOREIGNKEY};
use sircle::sqlite::{abrir, migrar};

mod fixtures;

#[tokio::test]
async fn la_ficha_solo_se_proyecta_con_la_revision_clinica_y_huella_verificadas() {
    use axum::http::StatusCode;

    let servidor = fixtures::Servidor::nuevo();
    let (cookie, _) = servidor.entrar(fixtures::intento_lr::ESTUDIANTE_LR).await;
    let alta = fixtures::intento_lr::alta(&servidor, &cookie).await;
    let id = alta.cuerpo["intento_id"].as_str().unwrap();
    fixtures::intento_lr::resolver_pre(&servidor, id);
    let url = format!("/api/intentos/{id}");
    let antes = servidor.consultar("GET", &url, Some(&cookie), None).await;
    assert_eq!(antes.estado, StatusCode::OK);
    assert!(antes.cuerpo.get("ficha").is_some());

    let db = abrir(&servidor.db).unwrap();
    let (revision, huella): (i64, String) = db.query_row(
        "SELECT revision_fuente_id,sha256 FROM fichas_lr_verificadas",
        [], |r| Ok((r.get(0)?,r.get(1)?)),
    ).unwrap();
    let lectura = "SELECT l.valor, l.unidad FROM intentos i
        JOIN versiones_clinicas v ON v.id=i.version_caso_id AND v.estado IN ('ensayo','aprobada')
        JOIN lecturas_versionadas l ON l.version_caso_id=v.id AND l.fase=i.fase
        JOIN revisiones_fuente r ON r.id=l.revision_fuente_id";
    let condiciones = "WHERE i.id=?1 AND l.instrumento='presion'";
    let pasada = format!("{lectura} {condiciones}
        AND instr(CAST(r.contenido AS TEXT),'LR is a 34-year-old female')>0
        AND instr(CAST(r.contenido AS TEXT),'Chief Complaint: Shortness of breath.')>0");
    let actual = format!("{lectura} JOIN fichas_lr_verificadas p
        ON p.revision_fuente_id=r.id AND p.sha256=r.sha256 {condiciones}");
    let inspeccionar = |sql: &str| {
        let plan = db.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap()
            .query_map([id], |r| r.get::<_, String>(3)).unwrap()
            .collect::<rusqlite::Result<Vec<_>>>().unwrap();
        let mut consulta = db.prepare(sql).unwrap();
        let mut filas = consulta.query_map([id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))).unwrap();
        let lectura = filas.next().unwrap().unwrap();
        assert!(filas.next().is_none());
        drop(filas);
        (lectura, plan, consulta.get_status(rusqlite::StatementStatus::VmStep))
    };
    let (anterior, plan_anterior, pasos_anteriores) = inspeccionar(&pasada);
    let (vigente, plan_vigente, pasos_vigentes) = inspeccionar(&actual);
    assert_eq!(anterior, vigente);
    assert!(plan_vigente.iter().any(|paso| paso.contains("SEARCH p USING INTEGER PRIMARY KEY")));
    println!("EVIDENCIA_T047 {}", serde_json::json!({
        "anterior":{"plan":plan_anterior,"pasos_vm":pasos_anteriores,"filas":1},
        "vigente":{"plan":plan_vigente,"pasos_vm":pasos_vigentes,"filas":1},
        "escrituras_adicionales_material_por_cambio_revision":1,
    }));
    // Alterar el justificante, sin tocar el original ni las lecturas versionadas.
    db.execute("UPDATE fichas_lr_verificadas SET sha256=?1 WHERE revision_fuente_id=?2",
        rusqlite::params!["0".repeat(64), revision]).unwrap();
    let protegida = servidor.consultar("GET", &url, Some(&cookie), None).await;
    assert_eq!(protegida.estado, StatusCode::OK);
    assert!(protegida.cuerpo.get("ficha").is_none());
    db.execute("UPDATE fichas_lr_verificadas SET sha256=?1 WHERE revision_fuente_id=?2",
        rusqlite::params![huella, revision]).unwrap();
    let despues = servidor.consultar("GET", &url, Some(&cookie), None).await;
    assert_eq!(antes.cuerpo, despues.cuerpo);
}

#[test]
fn aplica_la_migracion_una_vez_y_enlaza_una_version_con_su_fuente() {
    let mut db = abrir(":memory:").unwrap();
    let version = |db: &rusqlite::Connection| {
        db.pragma_query_value(None, "user_version", |fila| fila.get::<_, i64>(0))
            .unwrap()
    };
    assert_eq!(version(&db), 0);
    migrar(&mut db).unwrap();
    let preparada = version(&db);
    assert!(preparada >= 1);
    assert_eq!(
        db.pragma_query_value(None, "foreign_keys", |fila| fila.get::<_, i64>(0))
            .unwrap(),
        1
    );

    db.execute_batch(
        "INSERT INTO escenarios VALUES ('P01', 'LR'), ('P02', 'Nannu');
         INSERT INTO fuentes VALUES (10, 'P01', 'sp_actor', 'caso.md');
         INSERT INTO revisiones_fuente VALUES (20, 10, printf('%064d', 1), X'4c52');
         INSERT INTO versiones_clinicas (id, escenario_id, version, estado)
           VALUES (30, 'P01', 'v1', 'pendiente'), (31, 'P02', 'v1', 'pendiente');
         INSERT INTO versiones_fuentes VALUES ('P01', 30, 10, 20);",
    )
    .unwrap();
    migrar(&mut db).unwrap();
    assert_eq!(version(&db), preparada);

    let cadena: (String, i64, i64, i64) = db
        .query_row(
            "SELECT e.id, f.id, r.id, v.id
             FROM escenarios e JOIN fuentes f ON f.escenario_id = e.id
             JOIN revisiones_fuente r ON r.fuente_id = f.id
             JOIN versiones_fuentes vf ON vf.revision_fuente_id = r.id
             JOIN versiones_clinicas v ON v.id = vf.version_clinica_id",
            [],
            |fila| Ok((fila.get(0)?, fila.get(1)?, fila.get(2)?, fila.get(3)?)),
        )
        .unwrap();
    assert_eq!(cadena, ("P01".into(), 10, 20, 30));
    println!("user_version 0 → {preparada} → {preparada} · foreign_keys=1 · cadena={cadena:?}");

    for sql in [
        "INSERT INTO revisiones_fuente VALUES (21, 999, printf('%064d', 1), X'4c52');",
        "INSERT INTO versiones_fuentes VALUES ('P02', 31, 10, 20);",
    ] {
        let error = db.execute(sql, []).unwrap_err();
        assert!(matches!(error, Error::SqliteFailure(causa, _) if causa.extended_code == SQLITE_CONSTRAINT_FOREIGNKEY));
        println!("{sql} → {error}");
    }
}
