#![cfg(m02_sqlite_sondeos)]

use std::{sync::mpsc, thread, time::Duration};
use rusqlite::TransactionBehavior;
use sircle::sqlite;

unsafe extern "C" { fn m02_busy_take() -> u64; }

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
