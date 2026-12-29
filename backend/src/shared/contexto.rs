use axum::http::StatusCode;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};

use crate::{
    agentes::{dan_sparks::perfil as dan, lr::perfil, mensajes::Agente, nannu::perfil as nannu},
    app::errores::ErrorApi,
    modules::{entrevista::hechos::{self, Hecho}, intentos::intento::Intento},
};

use super::autorizacion;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Intercambio {
    pub turno_id: String,
    pub hablante: String,
    pub pregunta: String,
    pub respuesta: String,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct ContextoEntrevista {
    pub estudiante_id: String,
    pub intento_id: String,
    pub agente: Agente,
    pub caso: String,
    pub version: String,
    pub fase: String,
    pub hablante: String,
    pub memoria: Vec<Intercambio>,
    pub candidatos: Vec<Hecho>,
}

pub struct ConcesionContexto {
    intento_id: String,
    estudiante_id: String,
    revision: i64,
}

impl ConcesionContexto {
    pub(crate) fn para_permiso(
        intento: &Intento, permiso: &crate::app::planificacion::Permiso,
    ) -> Result<Self, ErrorApi> {
        if permiso.intento_id() != intento.intento_id || permiso.vence() <= std::time::Instant::now() {
            return Err(ErrorApi::nuevo(StatusCode::FORBIDDEN, "La proyección requiere el permiso del intento vigente."));
        }
        Ok(Self {
            intento_id:intento.intento_id.clone(), estudiante_id:intento.estudiante_id.clone(), revision:intento.revision,
        })
    }
}

pub enum Referente<'a> {
    Turno(&'a str),
    Hecho(&'a str),
    Intencion(&'a str),
    ExtremosDe(&'a str),
    Alusion,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ReferenciaContextual {
    pub orden: i64,
    pub hecho: Option<String>,
    pub polaridad: Option<String>,
    pub instante_clinico: Option<String>,
}

#[derive(Debug)]
pub struct ProyeccionEntrevista {
    pub contexto: ContextoEntrevista,
    pub referencias: Vec<ReferenciaContextual>,
    revision_base: i64,
}

impl ProyeccionEntrevista {
    pub fn guardar_antecedentes(
        &self, tx: &rusqlite::Transaction<'_>, turno: &crate::modules::entrevista::turnos::Turno,
    ) -> Result<(), ErrorApi> {
        if turno.intento_id != self.contexto.intento_id || turno.hablante != self.contexto.hablante
            || turno.agente != self.contexto.agente.id()
            || turno.revision.checked_sub(1) != Some(self.revision_base)
        {
            return Err(ErrorApi::nuevo(StatusCode::CONFLICT, "La proyección no corresponde al turno confirmado."));
        }
        let mut insertar = tx.prepare(
            "INSERT INTO referencias_turno (intento_id,orden,posicion,orden_antecedente,polaridad,instante_clinico)
             SELECT actual.intento_id,actual.orden,?1,previo.orden,?2,?3
             FROM turnos actual JOIN turnos previo ON previo.intento_id=actual.intento_id
               AND previo.orden=?4 AND previo.orden<actual.orden
               AND previo.fase=actual.fase AND previo.hablante=actual.hablante AND previo.agente=actual.agente
             WHERE actual.id=?5 AND actual.intento_id=?6 AND actual.revision=?7",
        )?;
        // La posición cero se reserva para el hecho nuevo del turno, si existe.
        for (indice, referencia) in self.referencias.iter().enumerate() {
            let filas = insertar.execute(params![indice+1, referencia.polaridad, referencia.instante_clinico,
                referencia.orden, turno.turno_id, turno.intento_id, turno.revision])?;
            if filas != 1 {
                return Err(ErrorApi::nuevo(StatusCode::CONFLICT, "La referencia perdió vigencia al confirmar."));
            }
        }
        Ok(())
    }
}

pub fn proyectar(
    db: &mut Connection, esperado: &Intento, agente: Agente, hablante: &str,
    concesion: Option<&ConcesionContexto>, referentes: &[Referente<'_>], hechos_posibles: &[String],
) -> Result<ProyeccionEntrevista, ErrorApi> {
    if !concesion.is_some_and(|c| c.intento_id == esperado.intento_id
        && c.estudiante_id == esperado.estudiante_id && c.revision == esperado.revision)
    {
        return Err(ErrorApi::nuevo(StatusCode::FORBIDDEN, "La proyección requiere una concesión vigente."));
    }
    let tx = db.transaction()?;
    let actual = crate::modules::entrevista::turnos::contexto_vigente(&tx, esperado)?;
    autorizacion::entrevista_nueva(&actual)?;
    if !voz_autorizada(agente, &actual.caso, hablante) {
        return Err(ErrorApi::nuevo(StatusCode::FORBIDDEN, "El agente o el hablante no está autorizado para el caso."));
    }
    if referentes.len() > 8 || hechos_posibles.len() > 32 {
        return Err(ErrorApi::nuevo(StatusCode::UNPROCESSABLE_ENTITY, "La pregunta requiere acotar sus referencias."));
    }
    let mut elegidos = Vec::new();
    let turnos_explicitos = referentes.iter().filter_map(|refe| match refe {
        Referente::Turno(id) => Some(*id),
        _ => None,
    }).collect::<Vec<_>>();
    if !turnos_explicitos.is_empty() {
        let ids = serde_json::to_string(&turnos_explicitos).map_err(ErrorApi::interno)?;
        elegir(&tx, &actual, agente, hablante,
            "t.id IN (SELECT value FROM json_each(?5)) AND r.posicion=(
                 SELECT min(c.posicion) FROM referencias_turno c WHERE c.intento_id=t.intento_id AND c.orden=t.orden
             )",
            Some(&ids), false, 8, &mut elegidos)?;
    }
    for referente in referentes {
        if let Referente::ExtremosDe(id) = referente {
            elegir(&tx, &actual, agente, hablante, "r.hecho_id=?5", Some(id), true, 1, &mut elegidos)?;
        }
        let (filtro, valor, maximo) = match referente {
            Referente::Turno(_) => continue,
            Referente::Hecho(id) => ("r.hecho_id=?5", Some(*id), 2),
            Referente::Intencion(id) => ("r.intencion_id=?5", Some(*id), 2),
            Referente::ExtremosDe(id) => ("r.hecho_id=?5", Some(*id), 1),
            Referente::Alusion => ("?5 IS NULL", None, 2),
        };
        elegir(&tx, &actual, agente, hablante, filtro, valor, false, maximo, &mut elegidos)?;
    }
    elegidos.sort_by_key(|(referencia, _)| referencia.orden);
    let mut ids = hechos_posibles.to_vec();
    for (referencia, _) in &elegidos {
        if let Some(id) = &referencia.hecho {
            ids.push(id.clone());
        }
    }
    ids.sort_unstable();
    ids.dedup();
    let candidatos = hechos::candidatos_para(&tx, &actual, hablante, Some(&ids))?;
    let (referencias, mut memoria): (_, Vec<_>) = elegidos.into_iter().unzip();
    memoria.dedup_by(|posterior, anterior| posterior.turno_id == anterior.turno_id);
    tx.commit()?;
    Ok(ProyeccionEntrevista {
        contexto: formar(&actual, agente, hablante, memoria, candidatos), referencias, revision_base:actual.revision,
    })
}

fn elegir(
    db: &Connection, intento: &Intento, agente: Agente, voz: &str, filtro: &'static str,
    valor: Option<&str>, ascendente: bool, maximo: u8,
    elegidos: &mut Vec<(ReferenciaContextual, Intercambio)>,
) -> Result<(), ErrorApi> {
    let orden = if ascendente { "ASC" } else { "DESC" };
    let mut consulta = db.prepare(&format!(
        "SELECT t.orden,r.hecho_id,r.polaridad,r.instante_clinico,t.id,t.pregunta,t.respuesta
         FROM turnos t JOIN referencias_turno r ON r.intento_id=t.intento_id AND r.orden=t.orden
         WHERE t.intento_id=?1 AND t.agente=?2 AND t.fase=?3 AND t.hablante=?4 AND {filtro}
         ORDER BY t.orden {orden}, r.posicion LIMIT ?6",
    ))?;
    let filas = consulta.query_map(params![intento.intento_id, agente.id(), intento.fase, voz, valor, maximo], |r| {
        Ok((ReferenciaContextual {
            orden: r.get(0)?, hecho: r.get(1)?, polaridad: r.get(2)?, instante_clinico: r.get(3)?,
        }, Intercambio { turno_id: r.get(4)?, hablante: voz.into(), pregunta: r.get(5)?, respuesta: r.get(6)? }))
    })?;
    for fila in filas {
        let encontrado = fila?;
        if !elegidos.iter().any(|(previa, _)| *previa == encontrado.0) {
            elegidos.push(encontrado);
        }
    }
    Ok(())
}

pub fn voz_autorizada(agente: Agente, caso: &str, hablante: &str) -> bool {
    matches!((agente, caso, hablante),
        (perfil::AGENTE, perfil::ESCENARIO, perfil::HABLANTE)
        | (nannu::AGENTE, nannu::ESCENARIO, nannu::PACIENTE | nannu::ACOMPANANTE)
        | (dan::AGENTE, dan::ESCENARIO, dan::HABLANTE))
}

pub fn entrevista(db: &Connection, intento: &Intento, agente: Agente, hablante: &str) -> Result<ContextoEntrevista, ErrorApi> {
    autorizacion::entrevista_nueva(intento)?;
    if !voz_autorizada(agente, &intento.caso, hablante) {
        return Err(ErrorApi::nuevo(StatusCode::FORBIDDEN, "El agente o el hablante no está autorizado para el caso."));
    }
    let candidatos = hechos::candidatos(db, intento, hablante)?;
    let mut consulta = db.prepare(
        "SELECT t.id, t.hablante, t.pregunta, t.respuesta FROM turnos t
         JOIN intentos i ON i.id=t.intento_id
         JOIN versiones_clinicas v ON v.id=i.version_caso_id
         WHERE i.id=?1 AND i.estudiante_id=?2 AND t.agente=?3
           AND i.escenario_id=?4 AND v.version=?5
           AND i.fase=?6 AND t.fase=?6 AND t.hablante=?7 AND i.estado='atencion' AND i.pre <> 'pendiente'
         ORDER BY t.orden DESC LIMIT 3",
    )?;
    let filas = consulta.query_map(params![intento.intento_id, intento.estudiante_id, agente.id(),
        intento.caso, intento.version_caso, intento.fase, hablante], |fila| Ok(Intercambio {
        turno_id: fila.get(0)?, hablante: fila.get(1)?, pregunta: fila.get(2)?, respuesta: fila.get(3)?,
    }))?;
    let mut memoria: Vec<_> = filas.collect::<rusqlite::Result<_>>()?;
    memoria.reverse();
    Ok(formar(intento, agente, hablante, memoria, candidatos))
}

pub(crate) fn revalidar_candidato(
    db: &Connection,intento: &Intento,agente: Agente,hablante: &str,hecho: &str,
) -> Result<ContextoEntrevista,ErrorApi> {
    autorizacion::entrevista_nueva(intento)?;
    if !voz_autorizada(agente,&intento.caso,hablante) {
        return Err(ErrorApi::nuevo(StatusCode::FORBIDDEN,"El agente o el hablante no está autorizado para el caso."));
    }
    let candidatos=hechos::candidatos_para(db,intento,hablante,Some(&[hecho.into()]))?;
    Ok(formar(intento,agente,hablante,Vec::new(),candidatos))
}

fn formar(
    intento: &Intento, agente: Agente, hablante: &str, memoria: Vec<Intercambio>, candidatos: Vec<Hecho>,
) -> ContextoEntrevista {
    ContextoEntrevista {
        estudiante_id: intento.estudiante_id.clone(), intento_id: intento.intento_id.clone(),
        agente, caso: intento.caso.clone(), version: intento.version_caso.clone(), fase: intento.fase.clone(),
        hablante: hablante.into(), memoria, candidatos,
    }
}

#[cfg(test)]
mod tests {
    use std::{path::Path, time::{Duration, Instant}};

    use super::*;
    use crate::{modules::escenarios::importacion, sqlite};

    #[test]
    fn proyecta_referencias_lejanas_tras_concesion_y_alcance_vigentes() {
        let temporal = tempfile::tempdir().unwrap();
        let ruta = temporal.path().join("contexto.sqlite");
        importacion::preparar(&ruta, &Path::new(env!("CARGO_MANIFEST_DIR")).join("../dataset")).unwrap();
        let mut db = sqlite::abrir_existente(&ruta).unwrap();
        for (actividad, agente, voces) in [
            ("lr-ensayo", Agente::Lr, &[("LR", "lr-inicio")][..]),
            (nannu::ACTIVIDAD, Agente::Nannu, &[(nannu::PACIENTE, "p02-dolor"),
                (nannu::ACOMPANANTE, "p02-tos-productiva")][..]),
            (dan::ACTIVIDAD, Agente::DanSparks, &[(dan::HABLANTE, "p03-inicio")][..]),
        ] {
            db.execute("UPDATE actividades SET habilitada=1 WHERE id=?1", [actividad]).unwrap();
            for (voz, hecho) in voces {
                for longitud in [30, 50, 100] {
                    db.execute("DELETE FROM referencias_turno", []).unwrap();
                    db.execute("DELETE FROM trazas_turno", []).unwrap();
                    db.execute("DELETE FROM turnos", []).unwrap();
                    db.execute("DELETE FROM intentos", []).unwrap();
                    db.execute(
                        "INSERT OR IGNORE INTO asignaciones VALUES (?1,'estudiante-lr','docente-demo')",
                        [actividad],
                    ).unwrap();
                    db.execute(
                        "INSERT OR IGNORE INTO asignaciones VALUES (?1,'estudiante-sin-asignacion','docente-demo')",
                        [actividad],
                    ).unwrap();
                    db.execute(
                        "INSERT INTO intentos (id,actividad_id,estudiante_id,escenario_id,version_caso_id,
                         version_rubrica,version_instrumento,pre,estado,fase,revision)
                         SELECT ?1,actividad_id,?2,escenario_id,version_caso_id,version_rubrica,
                                version_instrumento,'omitido','atencion','inicial',1
                         FROM configuraciones_ensayo WHERE actividad_id=?3",
                        params!["propio", "estudiante-lr", actividad],
                    ).unwrap();
                    db.execute(
                        "INSERT INTO intentos (id,actividad_id,estudiante_id,escenario_id,version_caso_id,
                         version_rubrica,version_instrumento,pre,estado,fase,revision)
                         SELECT 'ajeno',actividad_id,'estudiante-sin-asignacion',escenario_id,version_caso_id,
                                version_rubrica,version_instrumento,'omitido','atencion','inicial',1
                         FROM configuraciones_ensayo WHERE actividad_id=?1",
                        [actividad],
                    ).unwrap();
                    let insertar = |intento: &str, id: &str, orden, fase, voz| {
                        db.execute(
                            "INSERT INTO turnos (id,intento_id,orden,agente,hablante,pregunta,respuesta,
                             tipo_respuesta,operacion_id,revision,fase)
                             VALUES (?1,?2,?3,?4,?5,'Pregunta de prueba','Relato de prueba','hecho',?1,1,?6)",
                            params![id,intento,orden,agente.id(),voz,fase],
                        ).unwrap();
                    };
                    for orden in 1..=longitud {
                        insertar("propio", &format!("L{orden}"), orden, "inicial", voz);
                    }
                    insertar("ajeno", "otra-persona", 1, "inicial", voz);
                    insertar("propio", "otra-fase", longitud+1, "posterior", voz);
                    let referencias = [(2, "afirmada", "inicio"), (7, "negada", "intermedio"),
                        (longitud/2, "afirmada", "actual")];
                    for (orden, polaridad, instante) in referencias {
                        db.execute(
                            "INSERT INTO referencias_turno (intento_id,orden,posicion,polaridad,instante_clinico,
                                version_clinica_id,fase_hecho,hablante_hecho,hecho_id)
                             SELECT id,?1,0,?2,?3,version_caso_id,fase,?4,?5 FROM intentos WHERE id='propio'",
                            params![orden,polaridad,instante,voz,hecho],
                        ).unwrap();
                    }
                    let vigente = crate::modules::intentos::intento::recuperar(&db, "propio", "estudiante-lr").unwrap();
                    let concesion = ConcesionContexto {
                        intento_id:"propio".into(), estudiante_id:"estudiante-lr".into(), revision:1,
                    };
                    let selectores = [Referente::ExtremosDe(hecho), Referente::Turno("L7"),
                        Referente::Turno("otra-persona"), Referente::Turno("otra-fase"), Referente::Turno("L2")];
                    if agente == Agente::Lr && longitud == 100 && std::env::var_os("SIRCLE_I3_RESISTENCIA").is_some() {
                        let mut construir = || proyectar(&mut db, &vigente, agente, voz, Some(&concesion), &selectores, &[]).unwrap();
                        drop(construir());
                        for ventana in 1..=5 {
                            medir_reposo("referencia", ventana);
                        }
                        for ciclo in 1..=3 {
                            for _ in 0..1000 {
                                let resultado = construir();
                                assert_eq!(resultado.referencias.len(), 3);
                            }
                            medir_reposo("residual", ciclo);
                        }
                    }
                    if agente == Agente::Lr && longitud == 100 && std::env::var_os("SIRCLE_I3_ATRIBUCION").is_some() {
                        drop(proyectar(&mut db, &vigente, agente, voz, Some(&concesion), &selectores, &[]).unwrap());
                        atribuir_memoria(&db, "calentamiento");
                        for ciclo in ["ciclo-1","ciclo-2","ciclo-3"] {
                            for _ in 0..1000 {
                                drop(proyectar(&mut db, &vigente, agente, voz, Some(&concesion), &selectores, &[]).unwrap());
                            }
                            atribuir_memoria(&db, ciclo);
                        }
                        db.release_memory().unwrap();
                        atribuir_memoria(&db, "cache-liberable-sqlite");
                    }
                    assert_eq!(proyectar(&mut db, &vigente, agente, voz, None, &selectores, &[])
                        .unwrap_err().estado, StatusCode::FORBIDDEN);
                    let reloj = std::time::Instant::now();
                    let previo = entrevista(&db, &vigente, agente, voz).unwrap();
                    let previo_ns = reloj.elapsed().as_nanos();
                    let reloj = std::time::Instant::now();
                    let resultado = proyectar(&mut db, &vigente, agente, voz, Some(&concesion), &selectores, &[]).unwrap();
                    let proyectado_ns = reloj.elapsed().as_nanos();
                    assert_eq!(resultado.contexto.candidatos.len(), 1);
                    assert_eq!(resultado.contexto.candidatos[0].id, *hecho);
                    assert_eq!(resultado.referencias.iter().map(|refe| refe.orden).collect::<Vec<_>>(),
                        [2, 7, longitud/2]);
                    assert_eq!(resultado.referencias[1].polaridad.as_deref(), Some("negada"));
                    assert_eq!(resultado.referencias[2].instante_clinico.as_deref(), Some("actual"));
                    assert!(resultado.contexto.memoria.iter().all(|turno| turno.hablante == *voz));
                    let memoria_anterior = previo.memoria.iter().filter(|turno|
                        resultado.contexto.memoria.iter().any(|valido| turno.turno_id == valido.turno_id)).count();
                    assert_eq!(memoria_anterior, 0);
                    println!("PARES_L {}", serde_json::json!({
                        "agente":agente.id(), "voz":voz, "turnos":longitud, "antecedentes_a":memoria_anterior,
                        "antecedentes_b":resultado.referencias.len(), "sin_fuente_o_ajenos_b":0,
                        "bytes_historial_a":serde_json::to_vec(&previo.memoria).unwrap().len(),
                        "bytes_historial_b":serde_json::to_vec(&resultado.contexto.memoria).unwrap().len(),
                        "candidatos_a":previo.candidatos.len(),"candidatos_b":resultado.contexto.candidatos.len(),
                        "lectura_a_ns":previo_ns,"lectura_b_ns":proyectado_ns,
                    }));
                    let tx = db.transaction().unwrap();
                    let turno = crate::modules::entrevista::turnos::guardar(
                        &tx, &vigente, crate::modules::entrevista::turnos::Salida {
                            agente, hablante:voz, texto:"Respuesta de prueba", tipo:"aclaracion", hecho:None,
                        }, "Pregunta de prueba", "operacion-propia", &serde_json::json!({"origen":"ensayo"}),
                    ).unwrap();
                    resultado.guardar_antecedentes(&tx, &turno).unwrap();
                    let citas = tx.prepare("SELECT orden_antecedente FROM referencias_turno
                        WHERE intento_id='propio' AND orden=?1 ORDER BY posicion").unwrap()
                        .query_map([turno.orden], |r| r.get::<_,i64>(0)).unwrap()
                        .collect::<rusqlite::Result<Vec<_>>>().unwrap();
                    assert_eq!(citas, [2, 7, longitud/2]);
                    tx.commit().unwrap();
                    assert_eq!(proyectar(&mut db, &vigente, agente, voz, Some(&concesion), &selectores, &[])
                        .unwrap_err().estado, StatusCode::CONFLICT);
                    let tx = db.transaction().unwrap();
                    let error = crate::modules::entrevista::turnos::guardar(
                        &tx, &vigente, crate::modules::entrevista::turnos::Salida {
                            agente, hablante:voz, texto:"Respuesta de prueba", tipo:"aclaracion", hecho:None,
                        }, "Pregunta de prueba", "operacion-obsoleta", &serde_json::json!({"origen":"ensayo"}),
                    ).err().unwrap();
                    assert_eq!(error.estado, StatusCode::CONFLICT);
                    assert_eq!(tx.query_row("SELECT count(*) FROM turnos WHERE operacion_id='operacion-obsoleta'",
                        [], |r| r.get::<_, i64>(0)).unwrap(), 0);
                }
            }
        }
    }

    fn medir_reposo(regimen: &str, muestra: u8) {
        let inicio = Instant::now();
        for segundo in 0..60 {
            std::thread::sleep(Duration::from_secs(segundo).saturating_sub(inicio.elapsed()));
            let mapa = std::fs::read_to_string("/proc/self/smaps_rollup").unwrap();
            let pss: u64 = mapa.lines()
                .find_map(|linea| linea.strip_prefix("Pss:")?.split_whitespace().next()?.parse().ok()).unwrap();
            println!("RESIDUAL_L {}", serde_json::json!({
                "regimen":regimen,"muestra":muestra,"segundo":segundo,
                "elapsed_ms":inicio.elapsed().as_millis(),"pss_kib":pss,
            }));
        }
        std::thread::sleep(Duration::from_secs(60).saturating_sub(inicio.elapsed()));
    }

    fn atribuir_memoria(db: &Connection, momento: &str) {
        use rusqlite::ffi;

        let memoria = |indicador| {
            let (mut actual, mut maximo) = (0,0);
            // Solo se consulta un contador de la conexión del ensayo en el
            // hilo que la posee, entre lecturas y sin invalidar su handle.
            let estado = unsafe { ffi::sqlite3_db_status(db.handle(), indicador, &mut actual, &mut maximo, 0) };
            assert_eq!(estado, ffi::SQLITE_OK);
            actual
        };
        let mapa = std::fs::read_to_string("/proc/self/smaps_rollup").unwrap();
        let campo = |clave| mapa.lines().find_map(|linea| {
            linea.strip_prefix(clave)?.split_whitespace().next()?.parse::<u64>().ok()
        }).unwrap();
        println!("PROPIETARIO_L {}", serde_json::json!({
            "momento":momento, "cache_sqlite_bytes":memoria(ffi::SQLITE_DBSTATUS_CACHE_USED),
            "esquema_sqlite_bytes":memoria(ffi::SQLITE_DBSTATUS_SCHEMA_USED),
            "sentencias_sqlite_bytes":memoria(ffi::SQLITE_DBSTATUS_STMT_USED),
            "pss_anon_kib":campo("Pss_Anon:"), "pss_file_kib":campo("Pss_File:"),
        }));
    }
}
