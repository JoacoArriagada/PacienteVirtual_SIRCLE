use std::collections::HashSet;

use anyhow::Result;
use rusqlite::{Connection, params};
use serde_json::Value;

use crate::agentes::evaluador::perfil::{AcuseSinEvento, TipoEvidencia};
use crate::shared::trazas::Observacion;

use super::entregas::Instantanea;

pub fn detectar(db: &Connection, intento_id: &str, revision: i64, instantanea: &Instantanea) -> Result<Vec<AcuseSinEvento>> {
    detectar_observado(db, intento_id, revision, instantanea, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    use crate::shared::trazas::Observador;

    #[test]
    fn cuenta_las_copias_de_identificadores_de_acuses_sin_evento() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE intentos (id TEXT, estudiante_id TEXT);
            CREATE TABLE operaciones (clave TEXT, respuesta TEXT, ambito TEXT, identidad_id TEXT);
            INSERT INTO intentos VALUES ('intento', 'alumno');
            INSERT INTO operaciones VALUES ('clave', '{\"intento_id\":\"intento\",\"revision\":1,\"medicion_id\":\"dato\"}', 'intento', 'alumno');").unwrap();
        let instantanea = Instantanea { borrador: None, evidencias: vec![], turnos: vec![],
            exploraciones: vec![], ordenes: vec![], acuses_sin_evento: None };
        let eventos = Arc::new(Mutex::new(Vec::new()));
        let destino = eventos.clone();
        let observador = Observador::nuevo(move |e| destino.lock().unwrap().push(e));
        let observacion = observador.peticion();
        let resultado = detectar_observado(&db, "intento", 1, &instantanea, Some(&observacion)).unwrap();
        assert_eq!(resultado.len(), 1);
        assert_eq!(eventos.lock().unwrap()[0]["bytes_copiados"], 13);
        assert_eq!(detectar(&db, "intento", 1, &instantanea).unwrap().len(), 1);
        db.execute("DELETE FROM operaciones", []).unwrap();
        assert!(detectar_observado(&db, "intento", 1, &instantanea, Some(&observacion)).unwrap().is_empty());
        assert_eq!(eventos.lock().unwrap()[1]["bytes_copiados"], 0);
    }
}

pub(crate) fn detectar_observado(db: &Connection, intento_id: &str, revision: i64, instantanea: &Instantanea, observacion: Option<&Observacion>) -> Result<Vec<AcuseSinEvento>> {
    use TipoEvidencia::{Apunte, Hallazgo, Medicion, Orden, Turno};
    let eventos: HashSet<_> = instantanea.turnos.iter().map(|e| (Turno, e.turno_id.as_str()))
        .chain(instantanea.ordenes.iter().map(|e| (Orden, e.orden_id.as_str())))
        .chain(instantanea.exploraciones.iter().map(|e| (Hallazgo, e.exploracion_id.as_str())))
        .chain(instantanea.evidencias.iter().filter_map(|e| match e.tipo.as_str() {
            "medicion" => Some((Medicion, e.origen_id.as_str())),
            "apunte" => Some((Apunte, e.origen_id.as_str())),
            _ => None,
        })).collect();
    let mut consulta = db.prepare(
        "SELECT o.clave,o.respuesta FROM operaciones o JOIN intentos i ON i.id=o.ambito AND i.estudiante_id=o.identidad_id
         WHERE i.id=?1 AND json_extract(o.respuesta,'$.intento_id')=i.id
           AND json_type(o.respuesta,'$.revision')='integer' AND json_extract(o.respuesta,'$.revision')<=?2
         ORDER BY o.clave",
    )?;
    let acuses = consulta.query_map(params![intento_id, revision], |fila|
        Ok((fila.get::<_, String>(0)?, fila.get::<_, String>(1)?)))?;
    let tipos = [(Turno, "turno_id"), (Medicion, "medicion_id"), (Hallazgo, "exploracion_id"),
        (Orden, "orden_id"), (Apunte, "apunte_id")];
    let mut incidencias = Vec::new();
    let mut referencias = HashSet::new();
    let mut bytes_copiados = 0usize;
    for fila in acuses {
        let (clave, respuesta) = fila?;
        let respuesta: Value = serde_json::from_str(&respuesta)?;
        for (tipo, campo) in tipos {
            let Some(id) = respuesta[campo].as_str() else { continue };
            if !eventos.contains(&(tipo, id)) {
                bytes_copiados += id.len();
                if referencias.insert((tipo, id.to_owned())) {
                    bytes_copiados += id.len() + clave.len();
                    incidencias.push(AcuseSinEvento { tipo, referencia: id.to_owned(), clave: clave.clone() });
                }
            }
        }
    }
    if let Some(observacion) = observacion {
        observacion.registrar("copias_integridad_entrega", serde_json::json!({"bytes_copiados": bytes_copiados, "cobertura": "ids_y_claves_de_acuses_sin_evento"}));
    }
    Ok(incidencias)
}
