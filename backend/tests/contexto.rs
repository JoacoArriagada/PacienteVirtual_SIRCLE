mod fixtures;

use axum::http::{HeaderMap, HeaderValue, StatusCode};
use fixtures::{Servidor, intento_lr};
use rusqlite::{Connection, params};
use serde_json::json;
use sircle::{
    agentes::mensajes::Agente,
    app::{estado::Estado, router::router},
    modules::intentos::intento,
    shared::{contexto::{self, ContextoEntrevista}, operaciones::Operacion},
    sqlite,
};

fn turno(db: &Connection, id: &str, intento: &str, agente: &str, fase: &str, hablante: &str) {
    db.execute(
        "INSERT INTO turnos (id,intento_id,orden,agente,hablante,pregunta,respuesta,tipo_respuesta,operacion_id,revision,fase)
         VALUES (?1, ?2, (SELECT coalesce(max(orden),0)+1 FROM turnos WHERE intento_id=?2),
                 ?3,?4,'Pregunta de ensayo','Respuesta de ensayo','hecho',?1,1,?5)",
        params![id, intento, agente, hablante, fase],
    ).unwrap();
}

fn version_p02(db: &Connection, nombre: &str) -> i64 {
    let id: i64 = db.query_row(
        "INSERT INTO versiones_clinicas (escenario_id, version, estado) VALUES ('P02',?1,'ensayo') RETURNING id",
        [nombre], |fila| fila.get(0),
    ).unwrap();
    db.execute(
        "INSERT INTO versiones_fuentes
         SELECT vf.escenario_id, ?1, vf.fuente_id, vf.revision_fuente_id
         FROM versiones_fuentes vf JOIN versiones_clinicas v ON v.id=vf.version_clinica_id
         WHERE vf.escenario_id='P02' AND v.version LIKE 'originales-%'",
        [id],
    ).unwrap();
    id
}

fn hecho(db: &Connection, version: i64, id: &str, fase: &str, hablante: &str, pasaje: &str) {
    let (fuente, revision, texto): (i64, i64, Vec<u8>) = db.query_row(
        "SELECT f.id, r.id, r.contenido FROM versiones_fuentes vf
         JOIN fuentes f ON f.id=vf.fuente_id JOIN revisiones_fuente r ON r.id=vf.revision_fuente_id
         WHERE vf.version_clinica_id=?1 AND f.rol='sp_actor'",
        [version], |fila| Ok((fila.get(0)?, fila.get(1)?, fila.get(2)?)),
    ).unwrap();
    let linea = std::str::from_utf8(&texto).unwrap().lines().position(|linea| linea.contains(pasaje)).unwrap() + 1;
    db.execute(
        "INSERT INTO hechos (id,escenario_id,version_clinica_id,fase,hablante,condicion,respuesta,fuente_id,revision_fuente_id,linea,pasaje) VALUES (?1,'P02',?2,?3,?4,'Condición de ensayo','Respuesta de ensayo',?5,?6,?7,?8)",
        params![id, version, fase, hablante, fuente, revision, linea, pasaje],
    ).unwrap();
}

fn reconstruir(db: &Connection, id: &str, estudiante: &str, agente: Agente, hablante: &str) -> ContextoEntrevista {
    let intento = intento::recuperar(db, id, estudiante).unwrap();
    contexto::entrevista(db, &intento, agente, hablante).unwrap()
}

#[tokio::test]
async fn reconstruye_memoria_por_estudiante_intento_agente_y_voz() {
    let mut servidor = Servidor::nuevo();
    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    db.execute("INSERT INTO asignaciones VALUES ('lr-ensayo','estudiante-sin-asignacion','docente-demo')", []).unwrap();
    let (sesion_a, _) = servidor.entrar(intento_lr::ESTUDIANTE_LR).await;
    let (sesion_b, _) = servidor.entrar("estudiante-sin-asignacion").await;
    let mut ids = Vec::new();
    let mut turnos_lr = Vec::new();
    for cookie in [&sesion_a, &sesion_b] {
        let alta = intento_lr::alta(&servidor, cookie).await;
        assert_eq!(alta.estado, StatusCode::CREATED);
        let id = alta.cuerpo["intento_id"].as_str().unwrap();
        intento_lr::resolver_pre(&servidor, id);
        let turno = servidor.peticion("POST", &format!("/api/intentos/{id}/turnos"), Some(cookie), Some("misma-clave"),
            Some(json!({"sugerencia_id":"inicio","texto":"¿Desde cuándo comenzó?"}))).await;
        assert_eq!(turno.estado, StatusCode::CREATED);
        ids.push(id.to_owned());
        turnos_lr.push(turno.cuerpo);
    }
    assert_ne!(turnos_lr[0]["operacion_id"], turnos_lr[1]["operacion_id"]);

    let autorizada = version_p02(&db, "ensayo-contexto-p02-v1");
    let otra = version_p02(&db, "ensayo-contexto-p02-v2");
    db.execute_batch(
        "INSERT INTO actividades VALUES ('p02-t042','P02','Ensayo de contexto de Nannu','ensayo',1);
         INSERT INTO asignaciones VALUES ('p02-t042','estudiante-lr','docente-demo');",
    ).unwrap();
    db.execute(
        "INSERT INTO configuraciones_ensayo VALUES ('p02-t042','P02',?1,'rubrica-ensayo-v1','instrumento-ensayo-v1')",
        [autorizada],
    ).unwrap();
    let alta = servidor.peticion("POST", "/api/intentos", Some(&sesion_a), Some("t042-p02"),
        Some(json!({"actividad_id":"p02-t042"}))).await;
    assert_eq!(alta.estado, StatusCode::CREATED);
    let nannu = alta.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor, nannu);
    let dolor = "R sided chest pain when breathing.";
    let tos = "Family will say she has had a productive cough.";
    hecho(&db, autorizada, "p02-dolor-t042", "inicial", "Nannu", dolor);
    hecho(&db, autorizada, "p02-tos-t042", "inicial", "Acompañante", tos);
    hecho(&db, autorizada, "p02-fase-ajena", "posterior", "Nannu", dolor);
    hecho(&db, otra, "p02-version-ajena", "inicial", "Nannu", dolor);
    turno(&db, "p02-habla-nannu", nannu, "nannu", "inicial", "Nannu");
    turno(&db, "p02-habla-acompanante", nannu, "nannu", "inicial", "Acompañante");
    turno(&db, "p02-fase-posterior", nannu, "nannu", "posterior", "Nannu");
    turno(&db, "p02-agente-ajeno", nannu, "lr", "inicial", "Nannu");

    let matriz = [
        (ids[0].as_str(), "estudiante-lr", Agente::Lr, "LR", turnos_lr[0]["turno_id"].as_str().unwrap(),
            vec!["lr-antecedentes-familiares", "lr-inicio"]),
        (ids[1].as_str(), "estudiante-sin-asignacion", Agente::Lr, "LR", turnos_lr[1]["turno_id"].as_str().unwrap(),
            vec!["lr-antecedentes-familiares", "lr-inicio"]),
        (nannu, "estudiante-lr", Agente::Nannu, "Nannu", "p02-habla-nannu", vec!["p02-dolor-t042"]),
        (nannu, "estudiante-lr", Agente::Nannu, "Acompañante", "p02-habla-acompanante", vec!["p02-tos-t042"]),
    ];
    let mut contextos = Vec::new();
    for (intento, estudiante, agente, voz, turno, hechos) in &matriz {
        let contexto = reconstruir(&db, intento, estudiante, *agente, voz);
        assert_eq!(contexto.memoria.iter().map(|t| t.turno_id.as_str()).collect::<Vec<_>>(), [*turno]);
        assert_eq!(contexto.candidatos.iter().map(|h| h.id.as_str()).collect::<Vec<_>>(), *hechos);
        assert!(contexto.candidatos.iter().all(|h|
            h.escenario == contexto.caso && h.version == contexto.version && h.fase == contexto.fase && h.hablante == *voz));
        contextos.push(contexto);
    }
    let propia = intento::recuperar(&db, nannu, "estudiante-lr").unwrap();
    assert_eq!(contexto::entrevista(&db, &propia, Agente::Lr, "LR").unwrap_err().estado, StatusCode::FORBIDDEN);
    assert_eq!(contexto::entrevista(&db, &propia, Agente::Nannu, "LR").unwrap_err().estado, StatusCode::FORBIDDEN);
    assert!(intento::recuperar(&db, nannu, "estudiante-sin-asignacion").is_err());
    let mut cabeceras = HeaderMap::new();
    cabeceras.insert("idempotency-key", HeaderValue::from_static("misma"));
    let operacion = |actor, alcance| Operacion::nueva(actor, alcance, &cabeceras, "POST turno", &"pregunta").unwrap().id();
    assert_eq!(operacion("A", "1"), operacion("A", "1"));
    assert_ne!(operacion("A", "1"), operacion("B", "1"));
    assert_ne!(operacion("A", "1"), operacion("A", "2"));
    drop(db);

    servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap());
    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    for (fila, esperado) in matriz.iter().zip(&contextos) {
        let (id, estudiante, agente, voz, _, _) = fila;
        assert_eq!(reconstruir(&db, id, estudiante, *agente, voz), *esperado);
        let cookie = if *estudiante == "estudiante-lr" { &sesion_a } else { &sesion_b };
        assert_eq!(servidor.consultar("GET", &format!("/api/intentos/{id}"), Some(cookie), None).await.estado, StatusCode::OK);
    }
    println!("EVIDENCIA {}", json!({ "contextos_antes_y_despues": contextos,
        "rechazados": ["p02-fase-ajena","p02-version-ajena","p02-fase-posterior","p02-agente-ajeno"],
        "reinicio_iguales": true, "origen_p02": "material identificable de ensayo, perfiles clínicos en T044" }));
}

#[tokio::test]
async fn referencia_de_dialogos_prolongados() {
    use std::time::Instant;
    use sircle::agentes::{dan_sparks::perfil as dan, nannu::perfil as nannu};

    let servidor = Servidor::nuevo();
    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    let estudiante = intento_lr::ESTUDIANTE_LR;
    let (cookie, _) = servidor.entrar(estudiante).await;
    for (actividad, agente, voces) in [
        ("lr-ensayo", Agente::Lr, &["LR"][..]),
        (nannu::ACTIVIDAD, Agente::Nannu, &[nannu::PACIENTE, nannu::ACOMPANANTE][..]),
        (dan::ACTIVIDAD, Agente::DanSparks, &[dan::HABLANTE][..]),
    ] {
        db.execute("UPDATE actividades SET habilitada=1 WHERE id=?1", [actividad]).unwrap();
        db.execute("INSERT OR IGNORE INTO asignaciones VALUES (?1,?2,'docente-demo')",
            params![actividad, estudiante]).unwrap();
        let alta = servidor.peticion("POST", "/api/intentos", Some(&cookie), Some(actividad),
            Some(json!({"actividad_id":actividad}))).await;
        assert_eq!(alta.estado, StatusCode::CREATED);
        let intento = alta.cuerpo["intento_id"].as_str().unwrap();
        intento_lr::resolver_pre(&servidor, intento);
        let mut anterior = 0;
        for total in [30, 50, 100] {
            let escritura = Instant::now();
            for orden in anterior + 1..=total {
                for (indice, voz) in voces.iter().enumerate() {
                    let id = format!("referencia-{}-{indice}-{orden}", agente.id());
                    turno(&db, &id, intento, agente.id(), "inicial", voz);
                }
            }
            let escritura_ns = escritura.elapsed().as_nanos();
            for voz in voces {
                let inicio_cpu = cpu_hilo_ns();
                let inicio = Instant::now();
                db.trace_v2(rusqlite::trace::TraceEventCodes::SQLITE_TRACE_PROFILE, Some(contar_consulta));
                let resultado = reconstruir(&db, intento, estudiante, agente, voz);
                db.trace_v2(rusqlite::trace::TraceEventCodes::empty(), None);
                let lectura_ns = inicio.elapsed().as_nanos();
                let cpu_ns = inicio_cpu.zip(cpu_hilo_ns()).map(|(antes, despues)| despues - antes);
                assert!(resultado.memoria.iter().all(|turno| &turno.hablante == voz));
                let bytes = serde_json::to_vec(&resultado.memoria).unwrap().len();
                let bytes_contexto = tamano_contexto(&resultado);
                let consultas = CONSULTAS.take();
                for (sql, _, _) in &consultas {
                    let mut plan = db.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap();
                    let parametros = vec![rusqlite::types::Null; plan.parameter_count()];
                    let pasos = plan.query_map(rusqlite::params_from_iter(parametros), |fila| {
                        fila.get::<_, String>(3)
                    }).unwrap().collect::<rusqlite::Result<Vec<_>>>().unwrap();
                    println!("PLAN_I3 {}", json!({ "agente":agente.id(), "voz":voz,
                        "turnos_por_voz":total,"sql":sql,"pasos":pasos }));
                }
                println!("EVIDENCIA_I3 {}", json!({
                    "agente":agente.id(), "voz":voz, "turnos_por_voz":total,
                    "turnos_proyectados":resultado.memoria.len(), "candidatos":resultado.candidatos.len(),
                    "bytes_historial_serializado":bytes, "bytes_contexto_vivo":bytes_contexto,
                    "copias_identificadores":4, "lectura_ns":lectura_ns, "cpu_hilo_ns":cpu_ns,
                    "consultas":consultas.len(), "pasos_sql":consultas.iter().map(|(_, pasos, _)| pasos).sum::<i32>(),
                    "sql_ns":consultas.iter().map(|(_, _, ns)| ns).sum::<u128>(),
                    "escritura_fixture_lote_ns":escritura_ns,
                }));
            }
            anterior = total;
        }
    }
    if std::env::var_os("SIRCLE_I3_REPOSO").is_some() {
        use std::time::Duration;

        // A second sample immediately after the 60th sleep closes the last interval.
        let inicio = Instant::now();
        for segundo in 0..=300 {
            std::thread::sleep(Duration::from_secs(segundo).saturating_sub(inicio.elapsed()));
            println!("REPOSO_I3 {}", json!({
                "segundo_objetivo":segundo, "elapsed_ms":inicio.elapsed().as_millis(),
                "pss_kib":std::fs::read_to_string("/proc/self/smaps_rollup").ok().and_then(|mapa|
                    mapa.lines().find_map(|linea| linea.strip_prefix("Pss:")
                        .and_then(|valor| valor.split_whitespace().next()?.parse::<u64>().ok()))),
            }));
        }
    }
}

type PerfilSql = (String, i32, u128);

thread_local! {
    static CONSULTAS: std::cell::RefCell<Vec<PerfilSql>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn contar_consulta(evento: rusqlite::trace::TraceEvent<'_>) {
    use rusqlite::{StatementStatus, trace::TraceEvent};

    if let TraceEvent::Profile(consulta, duracion) = evento {
        CONSULTAS.with_borrow_mut(|consultas| consultas.push((
            consulta.sql().into_owned(),
            consulta.get_status(StatementStatus::VmStep),
            duracion.as_nanos(),
        )));
    }
}

fn cpu_hilo_ns() -> Option<u64> {
    std::fs::read_to_string("/proc/thread-self/schedstat").ok()?.split_whitespace().next()?.parse().ok()
}

fn tamano_contexto(contexto: &ContextoEntrevista) -> usize {
    use std::mem::{size_of, size_of_val};
    use sircle::{modules::entrevista::hechos::Hecho, shared::contexto::Intercambio};

    let capacidad = |cadenas: &[&String]| cadenas.iter().map(|cadena| cadena.capacity()).sum::<usize>();
    size_of_val(contexto)
        + capacidad(&[&contexto.estudiante_id, &contexto.intento_id, &contexto.caso, &contexto.version,
            &contexto.fase, &contexto.hablante])
        + contexto.memoria.capacity() * size_of::<Intercambio>()
        + contexto.memoria.iter().map(|t| capacidad(&[&t.turno_id, &t.hablante, &t.pregunta, &t.respuesta])).sum::<usize>()
        + contexto.candidatos.capacity() * size_of::<Hecho>()
        + contexto.candidatos.iter().map(|h| capacidad(&[
            &h.id, &h.escenario, &h.version, &h.fase, &h.hablante,
            &h.respuesta, &h.fuente, &h.pasaje,
        ]) + h.condicion.len()).sum::<usize>()
}

#[test]
fn referencia_de_espera_y_commit_sqlite() {
    use std::{sync::Barrier, time::{Duration, Instant}};

    let temporal = tempfile::tempdir().unwrap();
    let ruta = temporal.path().join("prueba.sqlite");
    let mut escritor = sqlite::abrir(&ruta).unwrap();
    escritor.execute_batch("CREATE TABLE medidas (id INTEGER PRIMARY KEY) STRICT").unwrap();
    let primer_turno = escritor.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).unwrap();
    primer_turno.execute("INSERT INTO medidas VALUES(1)", []).unwrap();
    let inicio = Barrier::new(2);
    std::thread::scope(|hilos| {
        hilos.spawn(|| {
            let mut db = sqlite::abrir_existente(&ruta).unwrap();
            db.busy_timeout(Duration::ZERO).unwrap();
            assert!(matches!(
                db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate),
                Err(rusqlite::Error::SqliteFailure(error, _)) if error.code == rusqlite::ErrorCode::DatabaseBusy
            ));
            db.busy_timeout(Duration::from_secs(5)).unwrap();
            inicio.wait();
            let reloj = Instant::now();
            let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).unwrap();
            let espera_ns = reloj.elapsed().as_nanos();
            tx.execute("INSERT INTO medidas VALUES(2)", []).unwrap();
            let reloj_commit = Instant::now();
            tx.commit().unwrap();
            let commit_ns = reloj_commit.elapsed().as_nanos();
            println!("ESPERA_I3 {}", json!({ "duracion_bloqueo_ms":40, "espera_ns":espera_ns, "commit_ns":commit_ns }));
        });
        inicio.wait();
        std::thread::sleep(Duration::from_millis(40));
        primer_turno.commit().unwrap();
    });
    assert_eq!(escritor.query_row("SELECT count(*) FROM medidas", [], |fila| fila.get::<_, i64>(0)).unwrap(), 2);
}

#[tokio::test]
async fn oraculo_l_separa_referencias_distantes_por_intento_y_voz() {
    use sircle::agentes::{dan_sparks::perfil as dan, nannu::perfil as nannu};

    let muestras = [
        ("lr-ensayo", Agente::Lr, "LR", "lr-inicio", "falta de aire", "disnea"),
        (nannu::ACTIVIDAD, Agente::Nannu, nannu::PACIENTE, "p02-dolor", "dolor al respirar", "dolor con la inspiración"),
        (nannu::ACTIVIDAD, Agente::Nannu, nannu::ACOMPANANTE, "p02-tos-productiva", "tos con flema", "tos productiva"),
        (dan::ACTIVIDAD, Agente::DanSparks, dan::HABLANTE, "p03-inicio", "falta de aire", "disnea"),
    ];
    for (actividad, agente, voz, hecho_id, objetivo, equivalente) in muestras {
        for total in [30, 50, 100] {
            let servidor = Servidor::nuevo();
            let db = sqlite::abrir_existente(&servidor.db).unwrap();
            db.execute("UPDATE actividades SET habilitada=1 WHERE id=?1", [actividad]).unwrap();
            db.execute("INSERT OR IGNORE INTO asignaciones VALUES (?1,?2,'docente-demo')",
                params![actividad, intento_lr::ESTUDIANTE_LR]).unwrap();
            let (cookie, _) = servidor.entrar(intento_lr::ESTUDIANTE_LR).await;
            let alta = servidor.peticion("POST", "/api/intentos", Some(&cookie), Some("oraculo-l"),
                Some(json!({"actividad_id":actividad}))).await;
            assert_eq!(alta.estado, StatusCode::CREATED);
            let intento = alta.cuerpo["intento_id"].as_str().unwrap();
            intento_lr::resolver_pre(&servidor, intento);
            let contexto = reconstruir(&db, intento, intento_lr::ESTUDIANTE_LR, agente, voz);
            let fuente = contexto.candidatos.iter().find(|h| h.id == hecho_id).unwrap();
            let referencias = [
                (2, "antecedente", "afirmada", "inicio relatado", objetivo),
                (7, "equivalencia", "afirmada", "mismo antecedente", equivalente),
                (total / 2, "contraste", "negada_en_pregunta", "antes de la consulta actual", objetivo),
            ];
            for orden in 1..=total {
                turno(&db, &format!("L-{orden}"), intento, agente.id(), "inicial", voz);
            }
            let mut ids = Vec::new();
            for (orden, proposito, polaridad, momento, concepto) in referencias {
                assert!(orden < total - 2);
                let id = format!("L-{orden}");
                db.execute("UPDATE turnos SET pregunta=?1,respuesta=?2 WHERE id=?3",
                    params![format!("{proposito}: {concepto}"), fuente.respuesta, id]).unwrap();
                let oraculo = json!({"hecho_id":hecho_id, "pasaje":fuente.pasaje, "revision":fuente.revision_fuente_id,
                    "turno_id":id, "voz":voz, "concepto":concepto, "equivalente":equivalente, "proposito":proposito,
                    "polaridad":polaridad, "momento":momento});
                db.execute("INSERT INTO trazas_turno VALUES (?1,?1,?2)", params![id, oraculo.to_string()]).unwrap();
                ids.push(id);
            }
            let ids_persistidos = db.prepare("SELECT tr.turno_id FROM trazas_turno tr
                JOIN turnos t ON t.id=tr.turno_id WHERE t.intento_id=?1 AND t.hablante=?2
                ORDER BY t.orden").unwrap().query_map(params![intento, voz], |fila| fila.get::<_, String>(0))
                .unwrap().collect::<rusqlite::Result<Vec<_>>>().unwrap();
            assert_eq!(ids_persistidos, ids);
            let ventana = reconstruir(&db, intento, intento_lr::ESTUDIANTE_LR, agente, voz);
            // Caracterizar el defecto de la ventana histórica, que conserva solo turnos recientes.
            assert!(ventana.memoria.iter().all(|turno| !ids.contains(&turno.turno_id)));
            println!("ORACULO_L {}", json!({"agente":agente,"voz":voz,"turnos":total,
                "ordenes":referencias.map(|(orden, ..)| orden),"hecho":hecho_id,"referencias_en_ventana_historica":0}));
        }
    }
}
