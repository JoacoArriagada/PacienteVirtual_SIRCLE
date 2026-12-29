use std::{fs, path::Path, time::{Duration, Instant}};

use rusqlite::{Connection, Error, OpenFlags, Result, Transaction, TransactionBehavior};

use crate::shared::trazas::{self, Observacion};

pub(crate) fn escritura<'a>(db: &'a mut Connection, observacion: Option<&Observacion>) -> Result<Transaction<'a>> {
    let inicio = observacion.map(|_| Instant::now());
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate);
    if let (Some(observacion), Some(inicio)) = (observacion, inicio) {
        observacion.registrar("sqlite_escritura", serde_json::json!({
            "espera_ns": trazas::nanos(inicio.elapsed()), "exito": tx.is_ok(),
        }));
    }
    tx
}

pub(crate) fn commit(tx: Transaction<'_>, observacion: Option<&Observacion>) -> Result<()> {
    let inicio = observacion.map(|_| Instant::now());
    let resultado = tx.commit();
    if let (Some(observacion), Some(inicio)) = (observacion, inicio) {
        observacion.registrar("sqlite_commit", serde_json::json!({
            "duracion_ns": trazas::nanos(inicio.elapsed()), "exito": resultado.is_ok(),
        }));
    }
    resultado
}

const MIGRACIONES: &[&str] = &[
    include_str!("../migrations/0001_fuentes.sql"),
    include_str!("../migrations/0002_asignaciones.sql"),
    include_str!("../migrations/0003_intentos.sql"),
    include_str!("../migrations/0004_mediciones.sql"),
    include_str!("../migrations/0004a_operaciones.sql"),
    include_str!("../migrations/0005_hechos.sql"),
    include_str!("../migrations/0006_turnos.sql"),
    include_str!("../migrations/0007_trazas.sql"),
    include_str!("../migrations/0007a_procedencia_ensayo.sql"),
    include_str!("../migrations/0007b_exploraciones.sql"),
    include_str!("../migrations/0008_ordenes.sql"),
    include_str!("../migrations/0009_razonamiento.sql"),
    include_str!("../migrations/0010_hipotesis.sql"),
    include_str!("../migrations/0010a_mensajes.sql"),
    include_str!("../migrations/0010b_memoria.sql"),
    include_str!("../migrations/0010c_medios_examen.sql"),
    include_str!("../migrations/0010_rubricas.sql"),
    include_str!("../migrations/0010d_rubrica_intento.sql"),
    include_str!("../migrations/0011_entregas.sql"),
    include_str!("../migrations/0012_evaluacion.sql"),
    include_str!("../migrations/0013_revisiones.sql"),
    include_str!("../migrations/0013a_publicacion.sql"),
    include_str!("../migrations/0014_encuestas.sql"),
    include_str!("../migrations/0015_actividad_formal.sql"),
    include_str!("../migrations/0016_trazas_rechazos.sql"),
    include_str!("../migrations/0017_reservas_operaciones.sql"),
    include_str!("../migrations/0018_dialogo.sql"),
    include_str!("../migrations/0019_procedencia_prototipo.sql"),
    include_str!("../migrations/0020_ejecuciones.sql"),
    include_str!("../migrations/0021_contexto.sql"),
    include_str!("../migrations/0022_evaluacion.sql"),
];
const VERSION_REVISIONES: usize = 21;
const VERSION_ENCUESTAS: usize = 23;
const VERSION_DIALOGO: usize = 27;
const VERSION_EJECUCIONES: usize = 29;
const VERSION_CONTEXTO: usize = 30;
const VERSION_EVALUACION: usize = 31;

pub fn abrir(ruta: impl AsRef<Path>) -> Result<Connection> {
    configurar(Connection::open(ruta)?)
}

pub fn abrir_existente(ruta: impl AsRef<Path>) -> Result<Connection> {
    configurar(Connection::open_with_flags(ruta, OpenFlags::SQLITE_OPEN_READ_WRITE)?)
}

fn configurar(conexion: Connection) -> Result<Connection> {
    conexion.busy_timeout(Duration::from_secs(5))?;
    conexion.pragma_update(None, "foreign_keys", true)?;
    Ok(conexion)
}

pub(crate) fn version_compatible(db: &Connection) -> Result<bool> {
    let version: usize = db.pragma_query_value(None, "user_version", |fila| fila.get(0))?;
    Ok(version == MIGRACIONES.len() && esquema_esperado(db, version)?)
}

fn esquema_esperado(db: &Connection, version: usize) -> Result<bool> {
    let firma: (bool, bool, bool, bool) = db.query_row(
        "SELECT
             (SELECT count(*) FROM pragma_table_info('hechos')
              WHERE name IN ('tema', 'variantes')) = 2,
             EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='ejecuciones'),
             EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='referencias_turno'),
             EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='ciclos_evaluacion')",
        [],
        |fila| Ok((fila.get(0)?, fila.get(1)?, fila.get(2)?, fila.get(3)?)),
    )?;
    Ok(firma == (version >= VERSION_DIALOGO, version >= VERSION_EJECUCIONES,
                 version >= VERSION_CONTEXTO, version >= VERSION_EVALUACION))
}

pub fn migrar(conexion: &mut Connection) -> Result<()> {
    let transaccion = conexion.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actual: usize = transaccion.pragma_query_value(None, "user_version", |fila| fila.get(0))?;
    let pendientes = MIGRACIONES.get(actual..).ok_or_else(|| {
        Error::InvalidParameterName(format!("versión de SQLite no reconocida: {actual}"))
    })?;
    if !esquema_esperado(&transaccion, actual)? {
        return Err(Error::InvalidParameterName(format!(
            "El esquema SQLite v{actual} no corresponde al historial de develop. \
             Conserva el respaldo y verifica qué rama creó el volumen antes de reintentar."
        )));
    }

    for (version, migracion) in (actual + 1..).zip(pendientes) {
        if version == VERSION_EJECUCIONES {
            let hay_conflictos: bool = transaccion.query_row(
                "SELECT EXISTS(SELECT 1 FROM reservas_operaciones WHERE vence>0
                 GROUP BY ambito HAVING count(*)>1)",
                [], |fila| fila.get(0),
            )?;
            if hay_conflictos {
                return Err(Error::SqliteFailure(
                    rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_CONSTRAINT),
                    Some("Se deben conciliar las reservas heredadas del mismo intento antes de migrar.".into()),
                ));
            }
        }
        transaccion.execute_batch(migracion)?;
    }
    if actual < VERSION_EJECUCIONES {
        // Se usa exactamente la misma derivación que el HTTP de M01.
        let mut lectura = transaccion.prepare(
            "SELECT rowid,identidad_id,ambito,clave,huella FROM reservas_operaciones WHERE operacion_id IS NULL",
        )?;
        let mut filas = lectura.query([])?;
        let mut escritura = transaccion.prepare(
            "UPDATE reservas_operaciones SET operacion_id=?1 WHERE rowid=?2",
        )?;
        while let Some(fila) = filas.next()? {
            let identidad: String = fila.get(1)?;
            let ambito: String = fila.get(2)?;
            let clave: String = fila.get(3)?;
            let huella: String = fila.get(4)?;
            let id = crate::shared::operaciones::id_publico(&identidad, &ambito, &clave, &huella);
            escritura.execute(rusqlite::params![id, fila.get::<_, i64>(0)?])?;
        }
    }
    if actual < VERSION_REVISIONES {
        crate::modules::evaluacion::revisiones::inicializar_existentes(&transaccion)
            .map_err(|error| Error::ToSqlConversionFailure(error.into()))?;
    }
    if actual < VERSION_ENCUESTAS {
        use crate::modules::encuestas::instrumento::{Instrumento, guardar};
        Instrumento::ensayo().and_then(|instrumento| guardar(&transaccion, &instrumento, None))
            .map_err(|error| Error::ToSqlConversionFailure(error.into()))?;
    }
    if actual < VERSION_CONTEXTO {
        crate::shared::ficha_aprobada::verificar_lr_legado(&transaccion)?;
    }
    transaccion.pragma_update(None, "user_version", MIGRACIONES.len())?;
    transaccion.commit()
}

pub fn respaldar(db: &Path, destino: &Path) -> anyhow::Result<()> {
    let conexion = abrir_existente(db)?;
    let ruta = destino.to_str().ok_or_else(|| anyhow::anyhow!("La ruta de destino debe ser UTF-8"))?;
    fs::OpenOptions::new().write(true).create_new(true).open(destino)?;
    if let Err(error) = conexion.execute("VACUUM INTO ?1", [ruta]) {
        let _ = fs::remove_file(destino);
        return Err(error.into());
    }
    Ok(())
}

#[cfg(test)]
mod pruebas_migracion {
    use super::*;

    #[test]
    fn amplía_el_historial_de_develop_y_admite_un_segundo_arranque() {
        let mut db = configurar(Connection::open_in_memory().unwrap()).unwrap();
        for migracion in &MIGRACIONES[..VERSION_EJECUCIONES - 1] {
            db.execute_batch(migracion).unwrap();
        }
        db.pragma_update(None, "user_version", VERSION_EJECUCIONES - 1).unwrap();
        assert!(!version_compatible(&db).unwrap());
        migrar(&mut db).unwrap();
        migrar(&mut db).unwrap();
        assert!(version_compatible(&db).unwrap());
        assert_eq!(db.query_row("PRAGMA integrity_check", [], |f| f.get::<_, String>(0)).unwrap(), "ok");
        assert_eq!(db.query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |f| f.get::<_, i64>(0)).unwrap(), 0);
    }

    #[test]
    fn rechaza_el_esquema_del_prototipo_con_el_mismo_numero() {
        let mut db = configurar(Connection::open_in_memory().unwrap()).unwrap();
        for migracion in &MIGRACIONES[..VERSION_DIALOGO - 1] {
            db.execute_batch(migracion).unwrap();
        }
        db.execute_batch(MIGRACIONES[VERSION_EJECUCIONES - 1]).unwrap();
        db.execute_batch(MIGRACIONES[VERSION_CONTEXTO - 1]).unwrap();
        let version_prototipo = VERSION_EJECUCIONES - 1;
        db.pragma_update(None, "user_version", version_prototipo).unwrap();
        assert!(migrar(&mut db).unwrap_err().to_string().contains("historial de develop"));
        assert_eq!(db.pragma_query_value(None, "user_version", |f| f.get::<_, usize>(0)).unwrap(), version_prototipo);
    }
}
