#![cfg(m02_sqlite_sondeos)]

use std::{sync::mpsc, thread, time::Duration};
use rusqlite::TransactionBehavior;
use sircle::sqlite;

unsafe extern "C" {
    fn m02_busy_take() -> u64;
    fn m02_copias_take() -> u64;
}

#[test]
fn cuenta_copias_transitorias_de_texto_y_blob_sin_confundirlas_con_enteros() {
    let db = rusqlite::Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE TABLE datos (texto, bytes, numero)").unwrap();
    unsafe { m02_copias_take(); }
    db.execute("INSERT INTO datos VALUES (?1,?2,?3)",
        rusqlite::params!["á%", &[0_u8, 1, 2, 3][..], 19]).unwrap();
    assert_eq!(unsafe { m02_copias_take() }, 7);
    assert_eq!(unsafe { m02_copias_take() }, 0);
    let valor = db.query_row("SELECT texto FROM datos", [], |fila| fila.get::<_, String>(0)).unwrap();
    assert_eq!(valor, "á%");
    let mut solo_entero = db.prepare("SELECT 19").unwrap();
    unsafe { m02_copias_take(); }
    assert_eq!(solo_entero.query_row([], |fila| fila.get::<_, i64>(0)).unwrap(), 19);
    assert_eq!(unsafe { m02_copias_take() }, 0);
}

#[test]
fn callback_nativo_cuenta_por_hilo_y_conserva_espera() {
    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("prueba.sqlite");
    let mut titular = sqlite::abrir(&ruta).unwrap();
    titular.execute_batch("CREATE TABLE datos (n INTEGER)").unwrap();
    unsafe { m02_busy_take(); }
    titular.transaction_with_behavior(TransactionBehavior::Immediate).unwrap().commit().unwrap();
    assert_eq!(unsafe { m02_busy_take() }, 0);

    for agotar in [false, true] {
        let tx = titular.transaction_with_behavior(TransactionBehavior::Immediate).unwrap();
        let (enviar, recibir) = mpsc::channel();
        let ruta = ruta.clone();
        let hilo = thread::spawn(move || {
            let mut otra = sqlite::abrir_existente(ruta).unwrap();
            otra.busy_timeout(Duration::from_millis(if agotar { 100 } else { 1000 })).unwrap();
            unsafe { m02_busy_take(); }
            enviar.send(()).unwrap();
            let resultado = otra.transaction_with_behavior(TransactionBehavior::Immediate);
            let cuenta = unsafe { m02_busy_take() };
            match resultado {
                Ok(tx) => { tx.commit().unwrap(); assert!(!agotar); }
                Err(error) => { assert!(agotar); assert_eq!(error.sqlite_error_code(), Some(rusqlite::ErrorCode::DatabaseBusy)); }
            }
            assert!(cuenta > 0);
            assert_eq!(unsafe { m02_busy_take() }, 0);
        });
        recibir.recv().unwrap();
        thread::sleep(Duration::from_millis(if agotar { 200 } else { 40 }));
        tx.commit().unwrap();
        hilo.join().unwrap();
        assert_eq!(unsafe { m02_busy_take() }, 0, "contador aislado por hilo");
    }
}
