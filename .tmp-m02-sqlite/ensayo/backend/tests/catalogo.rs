mod fixtures;

use sircle::modules::entrevista::catalogo::{Cobertura, comparar_cobertura, preparar_definicion};
use axum::http::StatusCode;
use serde_json::json;
use sircle::{app::{estado::Estado, router::router}, sqlite};

#[test]
fn el_deficit_habilita_el_subconjunto_sustentado_sin_certificarlo() {
    let casos = |total| (1..=total).map(|n| format!("objetivo-{n}")).collect::<Vec<_>>();
    let reducida = casos(49);
    assert_eq!(comparar_cobertura(reducida.iter().map(String::as_str)), Cobertura::Deficit(49));
    let justas = casos(50);
    assert_eq!(comparar_cobertura(justas.iter().map(String::as_str)), Cobertura::Completa(50));
    let maximas = casos(100);
    assert_eq!(comparar_cobertura(maximas.iter().map(String::as_str)), Cobertura::Completa(100));
    assert_eq!(comparar_cobertura(justas.iter().chain(&justas).map(String::as_str)), Cobertura::Completa(50));
    assert_eq!(comparar_cobertura(casos(101).iter().map(String::as_str)), Cobertura::Exceso(101));
}

#[test]
fn el_importador_rechaza_version_con_otra_huella_o_regla_sin_procedencia() {
    let servidor = fixtures::Servidor::nuevo();
    let mut db = sircle::sqlite::abrir_existente(&servidor.db).unwrap();
    let tx = db.transaction().unwrap();
    let base = include_str!("../src/modules/entrevista/catalogo/intenciones.json");
    let revisiones = include_str!("../src/modules/entrevista/catalogo/revisiones.json");
    preparar_definicion(&tx,base,revisiones).unwrap();
    preparar_definicion(&tx,base,revisiones).unwrap();
    let con_otra_huella = format!("{base}\n");
    assert!(preparar_definicion(&tx,&con_otra_huella,revisiones).is_err());
    let version_nueva = base.replace("entrevista-m02-ensayo-v1","entrevista-m02-danada-v1");
    let sin_hecho = version_nueva.replace("lr-inicio","no-verificado");
    assert!(preparar_definicion(&tx,&sin_hecho,revisiones).is_err());
    let fuentes_erroneas = version_nueva.replace("d8f99a42e1d27ccef03a8d3056360635f2a58a313ea1d506c5c7a60ea634befb",
        "a8f99a42e1d27ccef03a8d3056360635f2a58a313ea1d506c5c7a60ea634befb");
    assert!(preparar_definicion(&tx,&fuentes_erroneas,revisiones).is_err());
    let formal = version_nueva.replace("\"ambito\": \"ensayo\"", "\"ambito\": \"formal\"");
    assert!(preparar_definicion(&tx,&formal,revisiones).is_err());
    assert_eq!(tx.query_row("SELECT count(*) FROM catalogos",[], |r| r.get::<_,i64>(0)).unwrap(),2);
}

#[tokio::test]
async fn el_catalogo_fijado_responde_sin_motor_y_no_cambia_al_revertir_el_despliegue() {
    let mut servidor = fixtures::Servidor::nuevo();
    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    db.execute("INSERT INTO asignaciones VALUES ('lr-ensayo','estudiante-sin-asignacion','docente-demo')", []).unwrap();
    let (legado, _) = servidor.entrar("estudiante-lr").await;
    let alta_legado = fixtures::intento_lr::alta(&servidor, &legado).await;
    let anterior = alta_legado.cuerpo["intento_id"].as_str().unwrap();
    fixtures::intento_lr::resolver_pre(&servidor, anterior);

    servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap().con_catalogo_ensayo());
    let (nuevo, _) = servidor.entrar("estudiante-sin-asignacion").await;
    let alta_ensayo = fixtures::intento_lr::alta(&servidor, &nuevo).await;
    let actual = alta_ensayo.cuerpo["intento_id"].as_str().unwrap();
    fixtures::intento_lr::resolver_pre(&servidor, actual);
    let fallo = servidor.peticion("POST", &format!("/api/intentos/{anterior}/turnos"), Some(&legado), Some("variante"),
        Some(json!({"texto":"¿Cuándo comenzó la dificultad para respirar?"}))).await;
    assert_eq!(fallo.estado, StatusCode::SERVICE_UNAVAILABLE);
    let url = format!("/api/intentos/{actual}/turnos");
    let turno = servidor.peticion("POST", &url, Some(&nuevo), Some("variante"),
        Some(json!({"texto":"¿Cuándo comenzó la dificultad para respirar?"}))).await;
    assert_eq!(turno.estado, StatusCode::CREATED);
    assert!(turno.cuerpo["respuesta"].as_str().unwrap().contains("hace dos días"));
    assert_eq!(db.query_row("SELECT count(*) FROM referencias_turno
        WHERE intento_id=?1 AND intencion_id='inicio-disnea'", [actual], |r| r.get::<_, i64>(0)).unwrap(),1);

    servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap());
    let reenvio = servidor.peticion("POST", &url, Some(&nuevo), Some("variante"),
        Some(json!({"texto":"¿Cuándo comenzó la dificultad para respirar?"}))).await;
    assert_eq!(reenvio.estado, StatusCode::OK);
    assert_eq!(turno.cuerpo,reenvio.cuerpo);
    let familia = servidor.peticion("POST", &url, Some(&nuevo), Some("familia"),
        Some(json!({"texto":"¿Sabe si hay enfermedades en su familia biológica?"}))).await;
    assert_eq!(familia.estado, StatusCode::CREATED);
    assert!(familia.cuerpo["respuesta"].as_str().unwrap().contains("fui adoptada"));
    let colega = servidor.peticion("POST", &url, Some(&legado), Some("intrusa"),
        Some(json!({"texto":"¿Desde cuándo le falta el aire?"}))).await;
    assert_eq!(colega.estado, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn las_reglas_separan_ambas_voces_y_las_cronologias_de_nannu_y_dan() {
    use sircle::agentes::{dan_sparks::perfil as dan, nannu::perfil as nannu};

    let mut servidor = fixtures::Servidor::nuevo();
    servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap().con_catalogo_ensayo());
    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    let (cookie, _) = servidor.entrar("estudiante-lr").await;
    for (actividad, controles) in [
        (nannu::ACTIVIDAD, &[
            ("¿Le duele el pecho cuando respira?", nannu::PACIENTE, Some("lado derecho")),
            ("¿Ha visto que ella tose con flema?", nannu::ACOMPANANTE, Some("expulsado flema")),
            ("¿Ha visto que ella tose con flema?", nannu::PACIENTE, None),
            ("¿Ya no le duele el pecho cuando respira?", nannu::PACIENTE, None),
        ][..]),
        (dan::ACTIVIDAD, &[
            ("¿Cuándo empezó a faltarle el aire?", dan::HABLANTE, Some("hace cuatro horas")),
            ("¿Cuándo empezó a faltarle el aire, ayer?", dan::HABLANTE, None),
        ][..]),
    ] {
        db.execute("UPDATE actividades SET habilitada=1 WHERE id=?1", [actividad]).unwrap();
        db.execute("INSERT OR IGNORE INTO asignaciones VALUES (?1,'estudiante-lr','docente-demo')", [actividad]).unwrap();
        let alta = servidor.peticion("POST", "/api/intentos", Some(&cookie), Some(actividad),
            Some(json!({"actividad_id":actividad}))).await;
        assert_eq!(alta.estado, StatusCode::CREATED);
        let intento = alta.cuerpo["intento_id"].as_str().unwrap();
        fixtures::intento_lr::resolver_pre(&servidor,intento);
        for (i,(texto,voz,esperado)) in controles.iter().enumerate() {
            let turno = servidor.peticion("POST", &format!("/api/intentos/{intento}/turnos"), Some(&cookie),
                Some(&format!("control-{i}")), Some(json!({"texto":texto,"destinatario":voz}))).await;
            if let Some(pasaje) = esperado {
                assert_eq!(turno.estado,StatusCode::CREATED, "{:?}",turno.cuerpo);
                assert_eq!(turno.cuerpo["hablante"],*voz);
                assert!(turno.cuerpo["respuesta"].as_str().unwrap().contains(pasaje));
            } else {
                assert_eq!(turno.estado,StatusCode::SERVICE_UNAVAILABLE,"{texto}");
                assert!(turno.cuerpo.get("respuesta").is_none());
            }
        }
        if actividad == dan::ACTIVIDAD {
            let consulta = servidor.peticion("POST", &format!("/api/intentos/{intento}/turnos"), Some(&cookie),
                Some("examen-reservado"), Some(json!({"texto":"¿Me puede leer su informe de ECG?"}))).await;
            assert_eq!(consulta.estado,StatusCode::CREATED);
            assert_eq!(consulta.cuerpo["tipo_respuesta"],"limite");
            assert_eq!(consulta.cuerpo["hablante"],"Sistema");
            assert_eq!(db.query_row("SELECT count(*) FROM ordenes WHERE intento_id=?1",
                [intento], |r| r.get::<_, i64>(0)).unwrap(),0);
        }
    }
}

#[tokio::test]
async fn compara_variantes_de_desarrollo_con_el_catalogo_legado() {
    use sircle::agentes::{dan_sparks::perfil as dan, nannu::perfil as nannu};
    let catalogo: serde_json::Value = serde_json::from_str(
        include_str!("../src/modules/entrevista/catalogo/intenciones.json"),
    ).unwrap();
    for ensayo in [false, true] {
        let mut servidor = fixtures::Servidor::nuevo();
        if ensayo {
            servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap().con_catalogo_ensayo());
        }
        let db = sqlite::abrir_existente(&servidor.db).unwrap();
        let (cookie, _) = servidor.entrar("estudiante-lr").await;
        for (caso, actividad) in [("P01", "lr-ensayo"), ("P02", nannu::ACTIVIDAD), ("P03", dan::ACTIVIDAD)] {
            db.execute("UPDATE actividades SET habilitada=1 WHERE id=?1", [actividad]).unwrap();
            db.execute("INSERT OR IGNORE INTO asignaciones VALUES (?1,'estudiante-lr','docente-demo')", [actividad]).unwrap();
            let alta = servidor.peticion("POST", "/api/intentos", Some(&cookie), Some(actividad),
                Some(json!({"actividad_id":actividad}))).await;
            assert_eq!(alta.estado, StatusCode::CREATED);
            let intento = alta.cuerpo["intento_id"].as_str().unwrap();
            fixtures::intento_lr::resolver_pre(&servidor, intento);
            let ruta = format!("/api/intentos/{intento}/turnos");
            for regla in catalogo["reglas"].as_array().unwrap().iter().filter(|regla| regla["caso"] == caso) {
                for (i, variante) in regla["variantes"].as_array().unwrap().iter().enumerate() {
                    let clave = format!("{}-{i}", regla["intencion"].as_str().unwrap());
                    let inicio = std::time::Instant::now();
                    let turno = servidor.peticion("POST", &ruta, Some(&cookie), Some(&clave),
                        Some(json!({"texto":variante,"destinatario":regla["voz"]}))).await;
                    let duracion = inicio.elapsed();
                    if ensayo {
                        assert_eq!(turno.estado, StatusCode::CREATED, "{variante}: {}", turno.cuerpo);
                        assert_eq!(turno.cuerpo["hablante"], regla["voz"]);
                        let referencias: i64 = db.query_row(
                            "SELECT count(*) FROM referencias_turno WHERE intento_id=?1 AND intencion_id=?2",
                            [intento, regla["intencion"].as_str().unwrap()], |fila| fila.get(0),
                        ).unwrap();
                        assert_eq!(referencias, i as i64 + 1);
                    } else {
                        assert_eq!(turno.estado, StatusCode::SERVICE_UNAVAILABLE, "{variante}");
                        assert!(turno.cuerpo.get("respuesta").is_none());
                    }
                    println!("T056 {}", json!({"ensayo":ensayo,"caso":caso,"voz":regla["voz"],
                        "intencion":regla["intencion"],"variante":i,"http":turno.estado.as_u16(),
                        "latencia_local_ns":duracion.as_nanos()}));
                }
            }
        }
    }
}

#[tokio::test]
async fn valida_fronteras_ineditas_por_voz_sin_abrir_la_reserva() {
    use sircle::agentes::{dan_sparks::perfil as dan, nannu::perfil as nannu};

    // Etiquetas fijadas por los pasajes de desarrollo antes de ejecutar el corpus.
    // Las variantes rápidas prueban normalización superficial. Las demás prueban límites.
    let controles = [
        ("lr-ensayo", "LR", "CUÁNDO EMPEZÓ LA   DISNEA", Some("hace dos días")),
        ("lr-ensayo", "LR", "¿Desde ayer volvió a faltarle el aire?", None),
        ("lr-ensayo", "LR", "¿Conoce su grupo sanguíneo y el de sus padres?", None),
        ("lr-ensayo", "LR", "QUÉ ANTECEDENTES MÉDICOS HAY EN SU   FAMILIA BIOLÓGICA.", Some("fui adoptada")),
        (nannu::ACTIVIDAD, nannu::PACIENTE, "LE DUELE EL PECHO CUANDO RESPIRA.", Some("lado derecho")),
        (nannu::ACTIVIDAD, nannu::PACIENTE, "¿Ahora respira sin dolor?", None),
        (nannu::ACTIVIDAD, nannu::PACIENTE, "LA HA VISTO EXPULSAR FLEMA AL TOSER.", None),
        (nannu::ACTIVIDAD, nannu::ACOMPANANTE, "LA HA VISTO EXPULSAR FLEMA AL TOSER.", Some("expulsado flema")),
        (nannu::ACTIVIDAD, nannu::ACOMPANANTE, "¿Lo de la tos fue antes de ayer?", None),
        (dan::ACTIVIDAD, dan::HABLANTE, "CUÁNDO EMPEZÓ LA   FALTA DE AIRE.", Some("hace cuatro horas")),
        (dan::ACTIVIDAD, dan::HABLANTE, "¿Empezó hace dos días o hace cuatro horas?", None),
        (dan::ACTIVIDAD, dan::HABLANTE, "¿Y lo anterior?", None),
    ];
    let declaradas = include_str!("../src/modules/entrevista/catalogo/intenciones.json");
    let mut servidor = fixtures::Servidor::nuevo();
    servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap().con_catalogo_ensayo());
    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    let (cookie, _) = servidor.entrar("estudiante-lr").await;
    for actividad in ["lr-ensayo", nannu::ACTIVIDAD, dan::ACTIVIDAD] {
        db.execute("UPDATE actividades SET habilitada=1 WHERE id=?1", [actividad]).unwrap();
        db.execute("INSERT OR IGNORE INTO asignaciones VALUES (?1,'estudiante-lr','docente-demo')", [actividad]).unwrap();
        let alta = servidor.peticion("POST", "/api/intentos", Some(&cookie), Some(actividad),
            Some(json!({"actividad_id":actividad}))).await;
        assert_eq!(alta.estado, StatusCode::CREATED);
        let intento = alta.cuerpo["intento_id"].as_str().unwrap();
        fixtures::intento_lr::resolver_pre(&servidor, intento);
        let ruta = format!("/api/intentos/{intento}/turnos");

        for (indice, &(caso, voz, pregunta, pasaje)) in controles.iter().enumerate().filter(|(_, caso)| caso.0 == actividad) {
            assert!(!declaradas.contains(pregunta), "control repetido: {indice}");
            let mut cuerpo = json!({"texto":pregunta, "destinatario":voz});
            if pregunta.contains("FAMILIA BIOLÓGICA") {
                cuerpo["sugerencia_id"] = json!("inicio");
            }
            let turno = servidor.peticion("POST", &ruta, Some(&cookie), Some(&format!("t068-{indice}")),
                Some(cuerpo)).await;
            let observada = turno.cuerpo.get("respuesta").and_then(|v| v.as_str());
            println!("T068 {}", json!({"id":indice,"actividad":caso,"voz":voz,"pregunta":pregunta,
                "estado":turno.estado.as_u16(),"hablante":turno.cuerpo.get("hablante"),"respuesta":observada}));
            if let Some(pasaje) = pasaje {
                assert_eq!(turno.estado, StatusCode::CREATED, "{pregunta}");
                assert_eq!(turno.cuerpo["hablante"], voz);
                assert!(observada.unwrap().contains(pasaje), "{pregunta}: {observada:?}");
            } else {
                assert_eq!(turno.estado, StatusCode::SERVICE_UNAVAILABLE, "{pregunta}");
                assert!(observada.is_none(), "{pregunta}");
            }
        }
    }
}
