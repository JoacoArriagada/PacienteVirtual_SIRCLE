mod fixtures;

use std::{path::Path, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}, time::Duration};

use axum::{Json, Router, body::{Body, to_bytes}, extract::State, http::{HeaderMap, Request, StatusCode, header}, routing::{get, post}};
use fixtures::{Servidor, intento_lr, versiones_rubrica::{self, V1}};
use serde_json::{Value, json};
use sircle::{
    agentes::supervisor::Supervisor, app::{estado::Estado, router::router},
    modules::{entrevista::ollama::{DIGEST_MODELO, MODELO}, evaluacion::{rubricas, trabajos}}, shared::trazas, sqlite,
};
use tokio::{net::TcpListener, sync::Notify, time::{sleep, timeout}};
use tower::ServiceExt;

#[tokio::test]
async fn migra_el_orden_de_las_entregas_heredadas_sin_convertirlo_en_hora_de_recepcion() {
    let servidor=Servidor::nuevo();
    let mut db=sqlite::abrir_existente(&servidor.db).unwrap();
    let rubrica=versiones_rubrica::cargar(&mut db,V1);
    rubricas::habilitar_ensayo(&db,rubrica.id).unwrap();
    db.execute("INSERT INTO asignaciones VALUES ('lr-ensayo','estudiante-sin-asignacion','docente-demo')",[]).unwrap();
    for alumno in ["estudiante-lr","estudiante-sin-asignacion"] {
        let (cookie,_)=servidor.entrar(alumno).await;
        let alta=intento_lr::alta(&servidor,&cookie).await;
        let id=alta.cuerpo["intento_id"].as_str().unwrap();
        intento_lr::resolver_pre(&servidor,id);
        let respuesta=servidor.peticion("POST",&format!("/api/intentos/{id}/entrega"),Some(&cookie),Some("estable"),
            Some(json!({"revision_esperada":1}))).await;
        assert_eq!(respuesta.estado,StatusCode::CREATED,"{:?}",respuesta.cuerpo);
    }
    fixtures::proyectar_trabajos_v28(&db);
    db.execute("UPDATE trabajos_evaluacion SET creado_en='2026-01-01T01:00:00.000Z'",[]).unwrap();
    let ids=db.prepare("SELECT entrega_id FROM trabajos_evaluacion ORDER BY creado_en,entrega_id").unwrap()
        .query_map([],|r| r.get::<_,String>(0)).unwrap().collect::<rusqlite::Result<Vec<_>>>().unwrap();
    db.execute("UPDATE trabajos_evaluacion SET estado='terminado' WHERE entrega_id=?1",[&ids[1]]).unwrap();
    let estados_heredados=db.prepare("SELECT entrega_id,estado FROM trabajos_evaluacion ORDER BY creado_en,entrega_id").unwrap()
        .query_map([],|r| Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?)))
        .unwrap().collect::<rusqlite::Result<Vec<_>>>().unwrap();
    let copia=servidor.db.with_extension("v28.sqlite");
    sqlite::respaldar(&servidor.db,&copia).unwrap();
    drop(db);
    let reiniciado=Servidor::copiar(&copia);
    let mut db=sqlite::abrir_existente(&reiniciado.db).unwrap();
    assert_eq!(db.pragma_query_value(None,"user_version",|r|r.get::<_,i64>(0)).unwrap(),29,
        "un arranque desde el respaldo v28 debe migrar antes de servir");
    for _ in 0..2 {
        sqlite::migrar(&mut db).unwrap();
        assert_eq!(db.pragma_query_value(None,"user_version",|r|r.get::<_,i64>(0)).unwrap(),29);
        let mut lista=db.prepare("SELECT entrega_id,estado,llegada_verificada,secuencia FROM trabajos_evaluacion ORDER BY llegada_ms,secuencia").unwrap();
        let filas=lista.query_map([],|r| Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,i64>(2)?,r.get::<_,i64>(3)?)))
            .unwrap().collect::<rusqlite::Result<Vec<_>>>().unwrap();
        assert_eq!(filas,[(ids[0].clone(),estados_heredados[0].1.clone(),0,1),(ids[1].clone(),estados_heredados[1].1.clone(),0,2)]);
        assert_eq!(db.query_row("SELECT count(*) FROM pragma_foreign_key_check",[],|r|r.get::<_,i64>(0)).unwrap(),0);
        assert_eq!(db.query_row("PRAGMA integrity_check",[],|r|r.get::<_,String>(0)).unwrap(),"ok");
        let indice_abiertas:String=db.query_row(
            "SELECT sql FROM sqlite_master WHERE type='index' AND name='evaluacion_abiertas_fifo'",[],
            |r|r.get(0),
        ).unwrap();
        let indice_abiertas=indice_abiertas.to_lowercase();
        assert!(indice_abiertas.contains("on trabajos_evaluacion(llegada_ms,secuencia)"));
        assert!(indice_abiertas.contains("where estado='pendiente' and manual=0"));
        let secuencia_unica:i64=db.query_row(
            "SELECT \"unique\" FROM pragma_index_list('trabajos_evaluacion') WHERE name='evaluacion_secuencia'",[],
            |r|r.get(0),
        ).unwrap();
        assert_eq!(secuencia_unica,1,"la migración crea una secuencia única para desempatar FIFO");
    }
    let original=sqlite::abrir_existente(&copia).unwrap();
    assert_eq!(original.pragma_query_value(None,"user_version",|r|r.get::<_,i64>(0)).unwrap(),28);
    assert_eq!(original.query_row("SELECT count(*) FROM entregas",[],|r|r.get::<_,i64>(0)).unwrap(),2);
    let estados_restaurados=original.prepare("SELECT entrega_id,estado FROM trabajos_evaluacion ORDER BY creado_en,entrega_id").unwrap()
        .query_map([],|r| Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?)))
        .unwrap().collect::<rusqlite::Result<Vec<_>>>().unwrap();
    assert_eq!(estados_restaurados,estados_heredados);
    assert!(original.prepare("SELECT llegada_verificada FROM trabajos_evaluacion").is_err());
    drop(original);

    let restaurada=servidor.db.with_extension("restauracion-v28.sqlite");
    std::fs::copy(&copia,&restaurada).unwrap();
    let vuelta=sqlite::abrir_existente(&restaurada).unwrap();
    assert_eq!(vuelta.pragma_query_value(None,"user_version",|r|r.get::<_,i64>(0)).unwrap(),28,
        "restaurar el respaldo v28 no ejecuta ni altera la migración del candidato v29");
    assert_eq!(vuelta.query_row("PRAGMA integrity_check",[],|r|r.get::<_,String>(0)).unwrap(),"ok");
    assert_eq!(vuelta.query_row("SELECT count(*) FROM pragma_foreign_key_check",[],|r|r.get::<_,i64>(0)).unwrap(),0);
    assert!(vuelta.prepare("SELECT llegada_verificada FROM trabajos_evaluacion").is_err(),
        "la copia restaurada mantiene intacto el esquema v28");
    let estados_vuelta=vuelta.prepare("SELECT entrega_id,estado FROM trabajos_evaluacion ORDER BY creado_en,entrega_id").unwrap()
        .query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?)))
        .unwrap().collect::<rusqlite::Result<Vec<_>>>().unwrap();
    assert_eq!(estados_vuelta,estados_heredados,"la restauración conserva los estados de los trabajos legados");
    if let Ok(destino)=std::env::var("SIRCLE_T094_V28_RESTORED") {
        std::fs::copy(&restaurada,destino).unwrap();
    }
}

#[tokio::test]
async fn la_entrega_conserva_primera_llegada_y_secuencia_verificadas_al_reenviar_y_reiniciar() {
    let servidor=Servidor::nuevo();
    let mut db=sqlite::abrir_existente(&servidor.db).unwrap();
    let rubrica=versiones_rubrica::cargar(&mut db,V1);
    rubricas::habilitar_ensayo(&db,rubrica.id).unwrap();
    let (alumno,_)=servidor.entrar("estudiante-lr").await;
    let alta=intento_lr::alta(&servidor,&alumno).await;
    let intento=alta.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor,intento);
    let ruta=format!("/api/intentos/{intento}/entrega");
    let cuerpo=json!({"revision_esperada":1});
    let acuse=servidor.peticion("POST",&ruta,Some(&alumno),Some("llegada-original"),Some(cuerpo.clone())).await;
    assert_eq!(acuse.estado,StatusCode::CREATED);
    let entrega=acuse.cuerpo["entrega_id"].as_str().unwrap();
    let original:(i64,bool,i64,i64)=db.query_row(
        "SELECT llegada_ms,llegada_verificada,secuencia,inicio_ciclo_ms FROM trabajos_evaluacion WHERE entrega_id=?1",
        [entrega],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)),
    ).unwrap();
    assert!(original.0>0 && original.1 && original.2>0);
    assert_eq!(original.0,original.3);
    let reenvio=servidor.peticion("POST",&ruta,Some(&alumno),Some("llegada-original"),Some(cuerpo)).await;
    assert_eq!(reenvio.estado,StatusCode::OK);
    assert_eq!(reenvio.cuerpo["entrega_id"],entrega);
    let tras_reenvio:(i64,bool,i64,i64)=db.query_row(
        "SELECT llegada_ms,llegada_verificada,secuencia,inicio_ciclo_ms FROM trabajos_evaluacion WHERE entrega_id=?1",
        [entrega],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)),
    ).unwrap();
    assert_eq!(tras_reenvio,original);

    let copia=servidor.db.with_extension("llegada.sqlite");
    sqlite::respaldar(&servidor.db,&copia).unwrap();
    let reiniciado=Servidor::copiar(&copia);
    let db_reiniciada=sqlite::abrir_existente(&reiniciado.db).unwrap();
    let tras_reinicio:(i64,bool,i64,i64)=db_reiniciada.query_row(
        "SELECT llegada_ms,llegada_verificada,secuencia,inicio_ciclo_ms FROM trabajos_evaluacion WHERE entrega_id=?1",
        [entrega],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)),
    ).unwrap();
    assert_eq!(tras_reinicio,original);
}

#[tokio::test]
async fn reintentar_entrega_exige_docente_asignado_y_motor_y_no_duplica_trabajo() {
    let servidor=Servidor::nuevo();
    let mut db=sqlite::abrir_existente(&servidor.db).unwrap();
    let rubrica=versiones_rubrica::cargar(&mut db,V1);
    rubricas::habilitar_ensayo(&db,rubrica.id).unwrap();
    let (alumno,_)=servidor.entrar("estudiante-lr").await;
    let (docente,_)=servidor.entrar("docente-demo").await;
    db.execute("INSERT INTO identidades VALUES ('docente-ajeno-b','docente')",[]).unwrap();
    let (docente_ajeno,_)=servidor.entrar("docente-ajeno-b").await;
    let alta=intento_lr::alta(&servidor,&alumno).await;
    let id=alta.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor,id);
    let acuse=servidor.peticion("POST",&format!("/api/intentos/{id}/entrega"),Some(&alumno),Some("una-entrega"),
        Some(json!({"revision_esperada":1}))).await;
    assert_eq!(acuse.estado,StatusCode::CREATED);
    let id=acuse.cuerpo["entrega_id"].as_str().unwrap();
    let ruta=format!("/api/entregas/{id}/reintentos");
    db.execute("UPDATE trabajos_evaluacion SET manual=1,ultimo_error='motor_indisponible' WHERE entrega_id=?1",[id]).unwrap();
    let accion=json!({"ciclo":0,"motivo":"Revisión de condición operativa"});
    for (cookie,estado) in [(&alumno,StatusCode::FORBIDDEN),(&docente,StatusCode::CONFLICT)] {
        let respuesta=servidor.peticion("POST",&ruta,Some(cookie),Some("estable"),Some(accion.clone())).await;
        assert_eq!(respuesta.estado,estado,"{:?}",respuesta.cuerpo);
    }
    let actividades=servidor.consultar("GET","/api/docente/actividades",Some(&docente),None).await;
    assert_eq!(actividades.estado,StatusCode::OK);
    assert_eq!(actividades.cuerpo.as_array().unwrap().len(),1);
    assert_eq!(actividades.cuerpo[0]["actividad_id"],"lr-ensayo");
    assert_eq!(servidor.consultar("GET","/api/docente/actividades",Some(&docente_ajeno),None).await.cuerpo,json!([]));
    assert_eq!(servidor.consultar("GET","/api/actividades/lr-ensayo/entregas",Some(&docente_ajeno),None).await.estado,
        StatusCode::FORBIDDEN);
    assert_eq!(servidor.peticion("POST",&ruta,Some(&docente_ajeno),Some("ajeno"),Some(accion.clone())).await.estado,
        StatusCode::FORBIDDEN);
    let vista=servidor.consultar("GET","/api/actividades/lr-ensayo/entregas",Some(&docente),None).await;
    assert_eq!(vista.estado,StatusCode::OK);
    assert_eq!(vista.cuerpo.as_array().unwrap().len(),1);
    let datos=&vista.cuerpo[0];
    assert_eq!(datos["entrega_id"],id);
    assert_eq!(datos["estado_logico"],"manual");
    assert_eq!(datos["motivo"],"motor_indisponible");
    assert_eq!(datos["llegada_verificada"],true);
    assert!(datos["antiguedad_ms"].as_u64().unwrap()>0);
    assert_eq!(datos["recuperacion_disponible"],false);
    for tabla in ["ciclos_evaluacion","ejecuciones","evaluaciones"] {
        let total:i64=db.query_row(&format!("SELECT count(*) FROM {tabla}"),[],|r|r.get(0)).unwrap();
        assert_eq!(total,0);
    }
}

#[tokio::test]
async fn el_reenvio_conserva_la_llegada_y_la_ventana_de_recuperacion() {
    let mut servidor = Servidor::nuevo();
    servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap().con_catalogo_ensayo().con_epoca_persistida().unwrap());
    let (alumno, _) = servidor.entrar("estudiante-lr").await;
    let alta = intento_lr::alta(&servidor, &alumno).await;
    let intento = alta.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor, intento);
    let ruta = format!("/api/intentos/{intento}/turnos");
    let enviar = || servidor.peticion("POST", &ruta, Some(&alumno), Some("preserva-plazo"),
        Some(json!({"texto":"¿Está peor que antes?"})));
    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    for _ in 0..2 {
        assert_eq!(enviar().await.estado, StatusCode::SERVICE_UNAVAILABLE);
    }
    let operacion = format!("/api/intentos/{intento}/operacion");
    let llegada_original: i64 = db.query_row("SELECT llegada_ms FROM ejecuciones WHERE intento_id=?1 ORDER BY secuencia LIMIT 1",
        [intento], |r| r.get(0)).unwrap();
    db.execute("UPDATE reservas_operaciones SET llegada_ms=llegada_ms-40000 WHERE ambito=?1", [intento]).unwrap();
    db.execute("UPDATE ejecuciones SET llegada_ms=llegada_ms-40000,limite_ms=limite_ms-40000 WHERE intento_id=?1", [intento]).unwrap();

    assert_eq!(enviar().await.estado, StatusCode::CONFLICT,
        "una solicitud repetida no autoriza por sí sola la recuperación vencida");
    let estado = servidor.peticion("GET", &operacion, Some(&alumno), Some("preserva-plazo"), None).await;
    assert_eq!(estado.estado, StatusCode::OK);
    let recuperacion = estado.cuerpo["recuperacion_id"].as_str().unwrap().to_owned();
    let revision: i64 = db.query_row("SELECT revision FROM intentos WHERE id=?1", [intento], |r| r.get(0)).unwrap();
    let recuperar = servidor.app.clone().oneshot(Request::post(&ruta)
        .header(header::COOKIE, &alumno).header(header::CONTENT_TYPE, "application/json")
        .header("idempotency-key", "preserva-plazo").header("x-revision-esperada", revision.to_string())
        .header("x-recuperar-toma", &recuperacion).body(Body::from(json!({"texto":"¿Está peor que antes?"}).to_string()))
        .unwrap()).await.unwrap();
    assert_eq!(recuperar.status(), StatusCode::SERVICE_UNAVAILABLE,
        "solo la recuperación explícita obtiene otra toma, que sigue protegida sin servicio");
    let reutilizada = servidor.app.clone().oneshot(Request::post(&ruta)
        .header(header::COOKIE, &alumno).header(header::CONTENT_TYPE, "application/json")
        .header("idempotency-key", "preserva-plazo").header("x-revision-esperada", revision.to_string())
        .header("x-recuperar-toma", &recuperacion).body(Body::from(json!({"texto":"¿Está peor que antes?"}).to_string()))
        .unwrap()).await.unwrap();
    assert_eq!(reutilizada.status(), StatusCode::CONFLICT, "la autorización se consume al adquirir la toma");

    let mut consulta = db.prepare("SELECT llegada_ms,limite_ms FROM ejecuciones WHERE intento_id=?1 ORDER BY secuencia").unwrap();
    let filas = consulta.query_map([intento], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))
        .unwrap().collect::<rusqlite::Result<Vec<_>>>().unwrap();
    assert_eq!(filas.len(), 3);
    assert!(filas.iter().all(|fila| fila.0 == filas[0].0));
    assert_eq!(filas[0].0, llegada_original-40_000);
    assert_eq!(filas[0], filas[1]);
    assert!(filas[2].1 > filas[0].1);
}

#[cfg(feature="dobles-m02")]
#[tokio::test]
async fn ordena_la_cola_por_llegada_y_secuencia_tras_reactivacion_y_reinicio() {
    use sircle::agentes::mensajes::Agente;
    use sircle::modules::entrevista::ollama::Ollama;

    let mut servidor=Servidor::nuevo();
    let mut db=sqlite::abrir_existente(&servidor.db).unwrap();
    let rubrica=versiones_rubrica::cargar(&mut db,V1);
    rubricas::habilitar_ensayo(&db,rubrica.id).unwrap();
    versiones_rubrica::asignar_segundo_estudiante(&db);
    db.execute_batch("INSERT INTO identidades VALUES ('estudiante-t095-c','estudiante');
        INSERT INTO asignaciones VALUES ('lr-ensayo','estudiante-t095-c','docente-demo');").unwrap();
    let (docente,_)=servidor.entrar("docente-demo").await;
    let mut entregas=Vec::new();
    for estudiante in [intento_lr::ESTUDIANTE_LR,versiones_rubrica::ESTUDIANTE_B,"estudiante-t095-c"] {
        let intento=versiones_rubrica::abrir(&servidor,estudiante,rubrica.clone()).await;
        intento_lr::resolver_pre(&servidor,&intento.id);
        let acuse=servidor.peticion("POST",&format!("/api/intentos/{}/entrega",intento.id),Some(&intento.cookie),
            Some(&format!("orden-{estudiante}")),Some(json!({"revision_esperada":1}))).await;
        assert_eq!(acuse.estado,StatusCode::CREATED,"{:?}",acuse.cuerpo);
        entregas.push(acuse.cuerpo["entrega_id"].as_str().unwrap().to_owned());
    }
    let [entrega_llegada_primero,entrega_secuencia_primera,entrega_secuencia_segunda]:[String;3]=entregas.try_into().unwrap();
    let ahora=trazas::ahora_ms() as i64;
    db.execute("UPDATE trabajos_evaluacion SET secuencia=secuencia+100",[]).unwrap();
    for (entrega,llegada,secuencia,verificada,creacion) in [
        (&entrega_llegada_primero,ahora-300_000,3,0,"2022-01-01T00:00:00.000Z"),
        (&entrega_secuencia_primera,ahora-5_000,1,1,"2021-01-01T00:00:00.000Z"),
        (&entrega_secuencia_segunda,ahora-5_000,2,1,"2020-01-01T00:00:00.000Z"),
    ] {
        db.execute("UPDATE trabajos_evaluacion SET llegada_ms=?2,llegada_verificada=?4,secuencia=?3,
            inicio_ciclo_ms=?2,creado_en=?5 WHERE entrega_id=?1",
            rusqlite::params![entrega,llegada,secuencia,verificada,creacion]).unwrap();
    }

    let control=Arc::new(Control::default());
    let motor=Router::new().route("/api/tags",get(inventario)).route("/sircle/motor/preparado",get(marca_motor))
        .route("/api/chat",post(evaluar)).with_state(control.clone());
    let listener=TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url=format!("http://{}",listener.local_addr().unwrap());
    let http=tokio::spawn(async move { axum::serve(listener,motor).await.unwrap() });
    let supervisor=Supervisor::iniciar_controlado(Path::new(env!("CARGO_BIN_EXE_sircle")),&url).await.unwrap();
    let app=Estado::con_base(servidor.db.clone()).unwrap().con_epoca_persistida().unwrap()
        .con_trabajadores(supervisor.clone()).con_ollama(Ollama::nueva(&url).unwrap());
    servidor.app=router(app.clone());
    let vector={ trabajos::vector_de_doble(&mut db,&entrega_llegada_primero).unwrap() };
    app.autorizar_vector_de_doble(Agente::Evaluador,&vector,80).await.unwrap();
    let primera_app=app.clone();
    let primera=tokio::spawn(async move { trabajos::procesar_siguiente(&primera_app).await.unwrap() });
    timeout(Duration::from_secs(15),control.primera_llamada.notified()).await.unwrap();
    control.liberar.notify_one();
    assert!(timeout(Duration::from_secs(15),primera).await.unwrap().unwrap());
    let primero:String=db.query_row("SELECT entrega_id FROM evaluaciones",[],|r|r.get(0)).unwrap();
    assert_eq!(primero,entrega_llegada_primero,
        "la llegada más antigua gana aunque creado_en y la secuencia favorezcan otras entregas");
    let (llegada_aproximada,verificada,aviso,limite,fin):(i64,bool,Option<i64>,i64,Option<i64>)=db.query_row(
        "SELECT w.llegada_ms,w.llegada_verificada,w.aviso_tardio_ms,x.limite_ms,x.fin_ms
         FROM trabajos_evaluacion w JOIN ejecuciones x ON x.entrega_id=w.entrega_id
         WHERE w.entrega_id=?1 ORDER BY x.secuencia DESC LIMIT 1",[&entrega_llegada_primero],
        |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)),
    ).unwrap();
    assert!(!verificada,"una entrega legada sin t0 fiable se conserva como aproximada");
    assert_eq!(limite,llegada_aproximada+240_000,"el arranque no reinicia su plazo");
    assert!(aviso.is_some_and(|instante| instante>=limite));
    assert!(fin.is_some_and(|instante| instante>limite),"el resultado tardío queda distinguido");

    supervisor.apagar().await;
    drop(app);
    drop(db);
    servidor.app=Router::new();
    servidor=Servidor::copiar(&servidor.db);
    db=sqlite::abrir_existente(&servidor.db).unwrap();
    let (llegada_original,verificada_original,secuencia_original):(i64,bool,i64)=db.query_row(
        "SELECT llegada_ms,llegada_verificada,secuencia FROM trabajos_evaluacion WHERE entrega_id=?1",
        [&entrega_secuencia_primera],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)),
    ).unwrap();
    assert!(verificada_original);
    db.execute("UPDATE trabajos_evaluacion SET manual=1,ultimo_error='motor_indisponible' WHERE entrega_id=?1",
        [&entrega_secuencia_primera]).unwrap();

    let reiniciado=Supervisor::iniciar_controlado(Path::new(env!("CARGO_BIN_EXE_sircle")),&url).await.unwrap();
    let app=Estado::con_base(servidor.db.clone()).unwrap().con_epoca_persistida().unwrap()
        .con_trabajadores(reiniciado.clone()).con_ollama(Ollama::nueva(&url).unwrap());
    servidor.app=router(app.clone());
    db.execute_batch("INSERT INTO identidades VALUES ('estudiante-t095-d','estudiante');
        INSERT INTO asignaciones VALUES ('lr-ensayo','estudiante-t095-d','docente-demo');").unwrap();
    let cuarto_intento=versiones_rubrica::abrir(&servidor,"estudiante-t095-d",rubrica.clone()).await;
    intento_lr::resolver_pre(&servidor,&cuarto_intento.id);
    let cuarta_entrega=servidor.peticion("POST",&format!("/api/intentos/{}/entrega",cuarto_intento.id),Some(&cuarto_intento.cookie),
        Some("orden-estudiante-t095-d"),Some(json!({"revision_esperada":1}))).await;
    assert_eq!(cuarta_entrega.estado,StatusCode::CREATED,"{:?}",cuarta_entrega.cuerpo);
    let entrega_recibida_despues_del_reinicio=cuarta_entrega.cuerpo["entrega_id"].as_str().unwrap().to_owned();
    let secuencia_despues_del_reinicio:i64=db.query_row(
        "SELECT secuencia FROM trabajos_evaluacion WHERE entrega_id=?1",[&entrega_recibida_despues_del_reinicio],|r|r.get(0),
    ).unwrap();
    assert!(secuencia_despues_del_reinicio>3,"una recepción nueva no colisiona con las secuencias heredadas/persistidas");
    let vector={ trabajos::vector_de_doble(&mut db,&entrega_secuencia_primera).unwrap() };
    app.autorizar_vector_de_doble(Agente::Evaluador,&vector,80).await.unwrap();
    let reactivacion=servidor.peticion("POST",&format!("/api/entregas/{entrega_secuencia_primera}/reintentos"),
        Some(&docente),Some("t095-reactivar"),Some(json!({"ciclo":0,"motivo":"Recuperación tras reinicio aislado"}))).await;
    assert_eq!(reactivacion.estado,StatusCode::OK,"{:?}",reactivacion.cuerpo);
    let recuperada:(i64,bool,i64,i64)=db.query_row(
        "SELECT llegada_ms,llegada_verificada,secuencia,ciclo FROM trabajos_evaluacion WHERE entrega_id=?1",
        [&entrega_secuencia_primera],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)),
    ).unwrap();
    assert_eq!(recuperada,(llegada_original,verificada_original,secuencia_original,1));
    assert!(trabajos::procesar_siguiente(&app).await.unwrap());
    let segunda:String=db.query_row("SELECT entrega_id FROM evaluaciones WHERE entrega_id<>?1",[&entrega_llegada_primero],|r|r.get(0)).unwrap();
    assert_eq!(segunda,entrega_secuencia_primera,"entre llegadas empatadas gana secuencia menor tras reactivar y reiniciar");

    let vector={ trabajos::vector_de_doble(&mut db,&entrega_secuencia_segunda).unwrap() };
    app.autorizar_vector_de_doble(Agente::Evaluador,&vector,80).await.unwrap();
    assert!(trabajos::procesar_siguiente(&app).await.unwrap());
    let tercera:String=db.query_row("SELECT entrega_id FROM evaluaciones WHERE entrega_id NOT IN (?1,?2)",
        rusqlite::params![entrega_llegada_primero,entrega_secuencia_primera],|r|r.get(0)).unwrap();
    assert_eq!(tercera,entrega_secuencia_segunda);
    let vector={ trabajos::vector_de_doble(&mut db,&entrega_recibida_despues_del_reinicio).unwrap() };
    app.autorizar_vector_de_doble(Agente::Evaluador,&vector,80).await.unwrap();
    assert!(trabajos::procesar_siguiente(&app).await.unwrap());
    let cuarta:String=db.query_row("SELECT entrega_id FROM evaluaciones WHERE entrega_id=?1",
        [&entrega_recibida_despues_del_reinicio],|r|r.get(0)).unwrap();
    assert_eq!(cuarta,entrega_recibida_despues_del_reinicio,"la nueva recepción queda detrás de la cola preexistente");
    reiniciado.apagar().await;
    http.abort();
}

#[cfg(feature="dobles-m02")]
#[tokio::test]
async fn reintento_seguro_libera_permiso_y_usa_toma_nueva() {
    use sircle::agentes::mensajes::Agente;
    use sircle::modules::entrevista::ollama::Ollama;

    let servidor=Servidor::nuevo();
    let mut db=sqlite::abrir_existente(&servidor.db).unwrap();
    let rubrica=versiones_rubrica::cargar(&mut db,V1);
    rubricas::habilitar_ensayo(&db,rubrica.id).unwrap();
    let intento=versiones_rubrica::abrir(&servidor,intento_lr::ESTUDIANTE_LR,rubrica.clone()).await;
    intento_lr::resolver_pre(&servidor,&intento.id);
    let acuse=servidor.peticion("POST",&format!("/api/intentos/{}/entrega",intento.id),Some(&intento.cookie),
        Some("t096-entrega"),Some(json!({"revision_esperada":1}))).await;
    assert_eq!(acuse.estado,StatusCode::CREATED);
    let entrega=acuse.cuerpo["entrega_id"].as_str().unwrap();

    let control=Arc::new(Control::default());
    let motor=Router::new().route("/api/tags",get(inventario)).route("/sircle/motor/preparado",get(marca_motor))
        .route("/api/chat",post(evaluar)).with_state(control.clone());
    let listener=TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url=format!("http://{}",listener.local_addr().unwrap());
    let http=tokio::spawn(async move { axum::serve(listener,motor).await.unwrap() });

    let primero=Supervisor::iniciar_controlado(Path::new(env!("CARGO_BIN_EXE_sircle")),&url).await.unwrap();
    let app1=Estado::con_base(servidor.db.clone()).unwrap().con_epoca_persistida().unwrap()
        .con_trabajadores(primero.clone()).con_ollama(Ollama::nueva(&url).unwrap());
    let vector={ trabajos::vector_de_doble(&mut db,entrega).unwrap() };
    app1.autorizar_vector_de_doble(Agente::Evaluador,&vector,80).await.unwrap();

    primero.apagar().await;
    assert!(!trabajos::procesar_siguiente(&app1).await.unwrap(),"canal ausente acredita que no hubo envío");
    let (toma_primera,estado_primero,intentos,espera):(String,String,i64,i64)=db.query_row(
        "SELECT x.toma_id,x.estado,w.intentos,max(0,w.reintentar_desde-unixepoch())
         FROM ejecuciones x JOIN trabajos_evaluacion w ON w.entrega_id=x.entrega_id WHERE x.entrega_id=?1",
        [entrega],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)),
    ).unwrap();
    assert_eq!(estado_primero,"resuelta","la reconciliación acredita que no hubo despacho físico");
    assert_eq!(intentos,1);
    assert!((14..=15).contains(&espera));
    assert_eq!(db.query_row("SELECT count(*) FROM ejecuciones WHERE generacion_canal IS NOT NULL",[],|r|r.get::<_,i64>(0)).unwrap(),0);
    assert!(control.operaciones.lock().unwrap().is_empty(),"el error comprobado no alcanza al modelo");

    sleep(Duration::from_secs(16)).await;
    let segundo=Supervisor::iniciar_controlado(Path::new(env!("CARGO_BIN_EXE_sircle")),&url).await.unwrap();
    let app2=Estado::con_base(servidor.db.clone()).unwrap().con_epoca_persistida().unwrap()
        .con_trabajadores(segundo.clone()).con_ollama(Ollama::nueva(&url).unwrap());
    let vector={ trabajos::vector_de_doble(&mut db,entrega).unwrap() };
    app2.autorizar_vector_de_doble(Agente::Evaluador,&vector,80).await.unwrap();
    let segunda_app=app2.clone();
    let segunda=tokio::spawn(async move { trabajos::procesar_siguiente(&segunda_app).await.unwrap() });
    timeout(Duration::from_secs(15),control.primera_llamada.notified()).await.unwrap();
    control.liberar.notify_one();
    assert!(timeout(Duration::from_secs(15),segunda).await.unwrap().unwrap());
    let (toma_segunda,estado_segundo):(String,String)=db.query_row(
        "SELECT x.toma_id,x.estado FROM ejecuciones x WHERE x.entrega_id=?1 ORDER BY x.secuencia DESC LIMIT 1",
        [entrega],|r|Ok((r.get(0)?,r.get(1)?)),
    ).unwrap();
    assert_ne!(toma_primera,toma_segunda,"cada ejecución requiere una toma nueva");
    assert_eq!(estado_segundo,"confirmada");
    assert_eq!(db.query_row("SELECT count(*) FROM evaluaciones WHERE entrega_id=?1",[entrega],|r|r.get::<_,i64>(0)).unwrap(),1);
    assert_eq!(control.operaciones.lock().unwrap().len(),1,"ni el primer fallo ni los sondeos cuentan como llamadas");
    let (estado,intentos):(String,i64)=db.query_row("SELECT estado,intentos FROM trabajos_evaluacion WHERE entrega_id=?1",
        [entrega],|r|Ok((r.get(0)?,r.get(1)?))).unwrap();
    assert_eq!((estado.as_str(),intentos),("terminado",2),"un intento sin envío y uno autorizado; los sondeos no suman");

    segundo.apagar().await;
    http.abort();
}

#[cfg(feature="dobles-m02")]
#[tokio::test]
async fn error_permanente_deriva_a_manual_sin_reintento_automatico() {
    use std::sync::atomic::{AtomicUsize,Ordering};
    use sircle::agentes::mensajes::Agente;
    use sircle::modules::entrevista::ollama::Ollama;

    let servidor=Servidor::nuevo();
    let mut db=sqlite::abrir_existente(&servidor.db).unwrap();
    let rubrica=versiones_rubrica::cargar(&mut db,V1);
    rubricas::habilitar_ensayo(&db,rubrica.id).unwrap();
    let intento=versiones_rubrica::abrir(&servidor,intento_lr::ESTUDIANTE_LR,rubrica.clone()).await;
    intento_lr::resolver_pre(&servidor,&intento.id);
    let acuse=servidor.peticion("POST",&format!("/api/intentos/{}/entrega",intento.id),Some(&intento.cookie),
        Some("t096-error-permanente"),Some(json!({"revision_esperada":1}))).await;
    assert_eq!(acuse.estado,StatusCode::CREATED);
    let entrega=acuse.cuerpo["entrega_id"].as_str().unwrap();

    let llamadas=Arc::new(AtomicUsize::new(0));
    let llamada=llamadas.clone();
    let motor=Router::new().route("/api/tags",get(inventario)).route("/sircle/motor/preparado",get(marca_motor))
        .route("/api/chat",post(move || {
            let llamada=llamada.clone();
            async move {
                llamada.fetch_add(1,Ordering::SeqCst);
                Json(json!({"model":MODELO,"done":true,"done_reason":"stop","prompt_eval_count":80,"eval_count":12,
                    "message":{"content":"not json"}}))
            }
        }));
    let listener=TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url=format!("http://{}",listener.local_addr().unwrap());
    let http=tokio::spawn(async move { axum::serve(listener,motor).await.unwrap() });
    let supervisor=Supervisor::iniciar_controlado(Path::new(env!("CARGO_BIN_EXE_sircle")),&url).await.unwrap();
    let app=Estado::con_base(servidor.db.clone()).unwrap().con_epoca_persistida().unwrap()
        .con_trabajadores(supervisor.clone()).con_ollama(Ollama::nueva(&url).unwrap());
    let vector={ trabajos::vector_de_doble(&mut db,entrega).unwrap() };
    app.autorizar_vector_de_doble(Agente::Evaluador,&vector,80).await.unwrap();

    assert!(!trabajos::procesar_siguiente(&app).await.unwrap());
    let (estado,manual,intentos,reintentar,error):(String,bool,i64,i64,String)=db.query_row(
        "SELECT estado,manual,intentos,reintentar_desde,ultimo_error FROM trabajos_evaluacion WHERE entrega_id=?1",
        [entrega],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)),
    ).unwrap();
    assert_eq!((estado.as_str(),manual,intentos,reintentar,error.as_str()),("pendiente",true,1,0,"revision_tecnica"));
    assert_eq!(llamadas.load(Ordering::SeqCst),1,"el motor recibe un único intento y el fallo permanente no se reprograma");
    assert_eq!(db.query_row("SELECT count(*) FROM evaluaciones WHERE entrega_id=?1",[entrega],|r|r.get::<_,i64>(0)).unwrap(),0);
    assert!(!trabajos::procesar_siguiente(&app).await.unwrap());
    assert_eq!(llamadas.load(Ordering::SeqCst),1,"el trabajo manual no vuelve a invocar al motor automáticamente");

    supervisor.apagar().await;
    http.abort();
}


#[cfg(feature="dobles-m02")]
#[tokio::test]
async fn conserva_una_evaluacion_tardia_mientras_el_motor_sigue_ocupado() {
    use sircle::agentes::mensajes::Agente;
    use sircle::modules::entrevista::ollama::Ollama;

    let mut servidor=Servidor::nuevo();
    let mut db=sqlite::abrir_existente(&servidor.db).unwrap();
    let rubrica=versiones_rubrica::cargar(&mut db,V1);
    rubricas::habilitar_ensayo(&db,rubrica.id).unwrap();
    let intento=versiones_rubrica::abrir(&servidor,intento_lr::ESTUDIANTE_LR,rubrica.clone()).await;
    intento_lr::resolver_pre(&servidor,&intento.id);
    let acuse=servidor.peticion("POST",&format!("/api/intentos/{}/entrega",intento.id),Some(&intento.cookie),
        Some("t091-entrega-tardia"),Some(json!({"revision_esperada":1}))).await;
    assert_eq!(acuse.estado,StatusCode::CREATED);
    let entrega=acuse.cuerpo["entrega_id"].as_str().unwrap();
    let llegada=trazas::ahora_ms() as i64-241_000;
    db.execute("UPDATE trabajos_evaluacion SET llegada_ms=?2,inicio_ciclo_ms=?2,llegada_verificada=1 WHERE entrega_id=?1",
        rusqlite::params![entrega,llegada]).unwrap();

    let control=Arc::new(Control::default());
    let motor=Router::new().route("/api/tags",get(inventario)).route("/sircle/motor/preparado",get(marca_motor))
        .route("/api/chat",post(evaluar)).with_state(control.clone());
    let listener=TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url=format!("http://{}",listener.local_addr().unwrap());
    let http=tokio::spawn(async move { axum::serve(listener,motor).await.unwrap() });
    let supervisor=Supervisor::iniciar_controlado(Path::new(env!("CARGO_BIN_EXE_sircle")),&url).await.unwrap();
    let app=Estado::con_base(servidor.db.clone()).unwrap().con_epoca_persistida().unwrap()
        .con_trabajadores(supervisor.clone()).con_ollama(Ollama::nueva(&url).unwrap());
    let vector={ trabajos::vector_de_doble(&mut db,entrega).unwrap() };
    app.autorizar_vector_de_doble(Agente::Evaluador,&vector,80).await.unwrap();
    servidor.app=router(app.clone());
    let cola=tokio::spawn(trabajos::cola(app.clone()));
    timeout(Duration::from_secs(15),control.primera_llamada.notified()).await.unwrap();
    sleep(Duration::from_millis(1200)).await;
    let (estado,manual,aviso,despachos):(String,bool,Option<i64>,i64)=db.query_row(
        "SELECT w.estado,w.manual,w.aviso_tardio_ms,
            (SELECT count(*) FROM ejecuciones x WHERE x.entrega_id=w.entrega_id AND x.estado='enviando')
         FROM trabajos_evaluacion w WHERE w.entrega_id=?1",
        [entrega],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)),
    ).unwrap();
    assert_eq!((estado.as_str(),manual,despachos),("en_curso",false,1),"el evaluador sigue ocupado sin liberar la toma ni duplicar el despacho");
    assert!(aviso.is_some_and(|ms|ms>=llegada+240_000),"el watchdog registra el retraso sin pasar a manual una ejecución activa");
    assert_eq!(db.query_row("SELECT count(*) FROM evaluaciones WHERE entrega_id=?1",[entrega],|r|r.get::<_,i64>(0)).unwrap(),0);

    control.liberar.notify_one();
    timeout(Duration::from_secs(10),async {
        loop {
            if db.query_row("SELECT count(*) FROM evaluaciones WHERE entrega_id=?1",[entrega],|r|r.get::<_,i64>(0)).unwrap()==1 { break; }
            sleep(Duration::from_millis(50)).await;
        }
    }).await.unwrap();
    let (finalizado,demora,confirmadas):(String,Option<i64>,i64)=db.query_row(
        "SELECT w.estado,w.aviso_tardio_ms,
            (SELECT count(*) FROM ejecuciones x WHERE x.entrega_id=w.entrega_id AND x.estado='confirmada')
         FROM trabajos_evaluacion w WHERE w.entrega_id=?1",
        [entrega],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)),
    ).unwrap();
    assert_eq!((finalizado.as_str(),confirmadas),("terminado",1));
    assert_eq!(demora,aviso,"el fin tardío válido conserva el aviso ya registrado");
    assert_eq!(control.operaciones.lock().unwrap().len(),1);

    cola.abort();
    supervisor.apagar().await;
    http.abort();
}


#[cfg(feature="dobles-m02")]
#[tokio::test]
async fn salida_tardia_invalida_se_concilia_a_manual_sin_borrador_ni_reenvio() {
    use sircle::agentes::mensajes::Agente;
    use sircle::modules::entrevista::ollama::Ollama;

    let mut servidor=Servidor::nuevo();
    let mut db=sqlite::abrir_existente(&servidor.db).unwrap();
    let rubrica=versiones_rubrica::cargar(&mut db,V1);
    rubricas::habilitar_ensayo(&db,rubrica.id).unwrap();
    let intento=versiones_rubrica::abrir(&servidor,intento_lr::ESTUDIANTE_LR,rubrica.clone()).await;
    intento_lr::resolver_pre(&servidor,&intento.id);
    let acuse=servidor.peticion("POST",&format!("/api/intentos/{}/entrega",intento.id),Some(&intento.cookie),
        Some("t097-salida-tardia-invalida"),Some(json!({"revision_esperada":1}))).await;
    assert_eq!(acuse.estado,StatusCode::CREATED);
    let entrega=acuse.cuerpo["entrega_id"].as_str().unwrap();
    let llegada=trazas::ahora_ms() as i64-241_000;
    db.execute("UPDATE trabajos_evaluacion SET llegada_ms=?2,inicio_ciclo_ms=?2,llegada_verificada=1 WHERE entrega_id=?1",
        rusqlite::params![entrega,llegada]).unwrap();

    let control=Arc::new(Control::default());
    control.salida_invalida.store(true,Ordering::SeqCst);
    let motor=Router::new().route("/api/tags",get(inventario)).route("/sircle/motor/preparado",get(marca_motor))
        .route("/api/chat",post(evaluar)).with_state(control.clone());
    let listener=TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url=format!("http://{}",listener.local_addr().unwrap());
    let http=tokio::spawn(async move { axum::serve(listener,motor).await.unwrap() });
    let supervisor=Supervisor::iniciar_controlado(Path::new(env!("CARGO_BIN_EXE_sircle")),&url).await.unwrap();
    let app=Estado::con_base(servidor.db.clone()).unwrap().con_epoca_persistida().unwrap()
        .con_trabajadores(supervisor.clone()).con_ollama(Ollama::nueva(&url).unwrap());
    let vector={ trabajos::vector_de_doble(&mut db,entrega).unwrap() };
    app.autorizar_vector_de_doble(Agente::Evaluador,&vector,80).await.unwrap();
    servidor.app=router(app.clone());
    let cola=tokio::spawn(trabajos::cola(app.clone()));
    timeout(Duration::from_secs(15),control.primera_llamada.notified()).await.unwrap();
    sleep(Duration::from_millis(1200)).await;
    let (estado,manual,aviso,despachos):(String,bool,Option<i64>,i64)=db.query_row(
        "SELECT w.estado,w.manual,w.aviso_tardio_ms,
            (SELECT count(*) FROM ejecuciones x WHERE x.entrega_id=w.entrega_id AND x.estado='enviando')
         FROM trabajos_evaluacion w WHERE w.entrega_id=?1",
        [entrega],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)),
    ).unwrap();
    assert_eq!((estado.as_str(),manual,despachos),("en_curso",false,1),"el resultado todavía no llegó: no se anticipa intervención ni se repite el despacho");
    assert!(aviso.is_some_and(|ms|ms>=llegada+240_000));
    assert_eq!(db.query_row("SELECT count(*) FROM evaluaciones WHERE entrega_id=?1",[entrega],|r|r.get::<_,i64>(0)).unwrap(),0);

    control.liberar.notify_one();
    timeout(Duration::from_secs(10),async {
        loop {
            let manual:bool=db.query_row("SELECT manual FROM trabajos_evaluacion WHERE entrega_id=?1",[entrega],|r|r.get(0)).unwrap();
            if manual { break; }
            sleep(Duration::from_millis(50)).await;
        }
    }).await.unwrap();
    let (finalizado,manual,causa,demora,resueltas,motivo_fin):(String,bool,String,Option<i64>,i64,String)=db.query_row(
        "SELECT w.estado,w.manual,w.ultimo_error,w.aviso_tardio_ms,
            (SELECT count(*) FROM ejecuciones x WHERE x.entrega_id=w.entrega_id AND x.estado='resuelta'),
            (SELECT motivo FROM ejecuciones x WHERE x.entrega_id=w.entrega_id ORDER BY llegada_ms DESC LIMIT 1)
         FROM trabajos_evaluacion w WHERE w.entrega_id=?1",
        [entrega],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?)),
    ).unwrap();
    assert_eq!((finalizado.as_str(),manual,causa.as_str(),resueltas,motivo_fin.as_str()),
        ("pendiente",true,"revision_tecnica",1,"resultado_descartado"));
    assert_eq!(demora,aviso,"la conciliación tardía conserva el aviso ya registrado");
    assert_eq!(control.operaciones.lock().unwrap().len(),1,"la salida inválida no provoca reintento automático");
    assert_eq!(db.query_row("SELECT count(*) FROM evaluaciones WHERE entrega_id=?1",[entrega],|r|r.get::<_,i64>(0)).unwrap(),0);

    cola.abort();
    supervisor.apagar().await;
    http.abort();
}


#[tokio::test]
async fn un_fin_persistido_sin_borrador_no_deja_una_toma_varada_al_reiniciar() {
    let mut servidor = Servidor::nuevo();
    let mut db = sqlite::abrir_existente(&servidor.db).unwrap();
    let rubrica = versiones_rubrica::cargar(&mut db, V1);
    rubricas::habilitar_ensayo(&db, rubrica.id).unwrap();
    let (alumno, _) = servidor.entrar("estudiante-lr").await;
    let (docente, _) = servidor.entrar("docente-demo").await;
    let alta = intento_lr::alta(&servidor, &alumno).await;
    let intento = alta.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor, intento);
    let ruta = format!("/api/intentos/{intento}/entrega");
    let acuse = servidor.peticion("POST", &ruta, Some(&alumno), Some("entrega-varada"),
        Some(json!({"revision_esperada":1}))).await;
    assert_eq!(acuse.estado, StatusCode::CREATED);
    let entrega = acuse.cuerpo["entrega_id"].as_str().unwrap();
    let toma = "1234567890abcdef1234567890abcdef";
    db.execute(
        "UPDATE trabajos_evaluacion SET estado='en_curso',toma_id=?1,vence=unixepoch()+30,ultimo_error='despacho_en_curso'
         WHERE entrega_id=?2", [toma, entrega],
    ).unwrap();
    db.execute(
        "INSERT INTO ejecuciones (id,operacion_id,toma_id,intento_id,entrega_id,revision,agente,clase,
            secuencia,llegada_ms,limite_ms,estado,fin_ms,generacion_canal,generacion_motor,ruta)
         SELECT 'a123567890abcdef1234567890abcdef',?1,?1,e.intento_id,e.id,e.revision,'evaluador','evaluacion',
                w.secuencia,w.llegada_ms,w.llegada_ms+240000,'resuelta',w.llegada_ms,1,1,'evaluacion'
         FROM trabajos_evaluacion w JOIN entregas e ON e.id=w.entrega_id WHERE e.id=?2", [toma, entrega],
    ).unwrap();
    servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap().con_epoca_persistida().unwrap());
    let listado = servidor.consultar("GET", "/api/actividades/lr-ensayo/entregas", Some(&docente), None).await;
    assert_eq!(listado.estado, StatusCode::OK);
    assert_eq!(listado.cuerpo[0]["estado_logico"], "manual");
    assert_eq!(listado.cuerpo[0]["motivo"], "resultado_no_recuperado");
    let original = servidor.peticion("POST", &ruta, Some(&alumno), Some("entrega-varada"),
        Some(json!({"revision_esperada":1}))).await;
    assert_eq!(original.estado, StatusCode::OK);
    assert_eq!(original.cuerpo, acuse.cuerpo);
    assert_eq!(db.query_row("SELECT count(*) FROM evaluaciones", [], |r| r.get::<_, i64>(0)).unwrap(), 0);
}

#[tokio::test]
async fn reiniciar_conserva_barrera_y_resuelve_solo_la_espera_sin_envio() {
    let mut servidor = Servidor::nuevo();
    servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap().con_catalogo_ensayo());
    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    db.execute("INSERT INTO asignaciones VALUES ('lr-ensayo','estudiante-sin-asignacion','docente-demo')", []).unwrap();
    let mut alumnos = Vec::new();
    for identidad in ["estudiante-lr","estudiante-sin-asignacion"] {
        let (cookie,_) = servidor.entrar(identidad).await;
        let alta = intento_lr::alta(&servidor,&cookie).await;
        let intento = alta.cuerpo["intento_id"].as_str().unwrap().to_owned();
        intento_lr::resolver_pre(&servidor,&intento);
        alumnos.push((identidad,cookie,intento));
    }
    for (i,(identidad,_,intento)) in alumnos.iter().enumerate() {
        let estado = if i==0 { "enviando" } else { "pendiente" };
        let toma = format!("{:032x}",i+1);
        let llegada = sircle::shared::trazas::ahora_ms();
        db.execute(
            "INSERT INTO reservas_operaciones (identidad_id,ambito,clave,huella,toma_id,vence,revision,llegada_ms,operacion_id)
             VALUES (?1,?2,'previa',?3,?4,unixepoch()+30,1,?5,?4)",
            rusqlite::params![identidad,intento,"a".repeat(64),toma,llegada],
        ).unwrap();
        db.execute(
            "INSERT INTO ejecuciones
             (id,operacion_id,toma_id,intento_id,revision,agente,clase,secuencia,llegada_ms,limite_ms,estado)
             VALUES (?1,?2,?2,?3,1,'lr','entrevista',?4,?5,?5+40000,?6)",
            rusqlite::params![format!("{:032x}",i+11),toma,intento,i+1,llegada,estado],
        ).unwrap();
    }
    servidor.app = router(Estado::con_base(servidor.db.clone()).unwrap().con_catalogo_ensayo().con_epoca_persistida().unwrap());
    let estados = db.prepare("SELECT estado FROM ejecuciones ORDER BY secuencia").unwrap()
        .query_map([], |r| r.get::<_,String>(0)).unwrap().collect::<rusqlite::Result<Vec<_>>>().unwrap();
    assert_eq!(estados,["enviando","resuelta"]);
    let (_,cookie,id) = &alumnos[1];
    let ruta = format!("/api/intentos/{id}/turnos");
    let contextual = servidor.peticion("POST",&ruta,Some(cookie),Some("contextual"),
        Some(json!({"texto":"¿Está peor que antes?"}))).await;
    assert_eq!(contextual.estado,StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(contextual.cuerpo["codigo"],"proteccion_activa");
    assert_eq!(contextual.cuerpo["reintentable"],false);
    let confirmada = servidor.peticion("POST",&ruta,Some(cookie),Some("propia-rapida"),
        Some(json!({"texto":"¿Cuándo empezó la disnea?"}))).await;
    assert_eq!(confirmada.estado,StatusCode::CREATED);
    assert_eq!(db.query_row("SELECT count(*) FROM ejecuciones WHERE estado='enviando'",[], |r| r.get::<_,i64>(0)).unwrap(),1);
    let (_, cookie, id) = &alumnos[0];
    let vencimiento = servidor.consultar("GET",&format!("/api/intentos/{id}/operacion?operacion_id={:032x}",1),Some(cookie),None).await;
    assert_eq!(vencimiento.estado,StatusCode::ACCEPTED);
    db.execute("UPDATE ejecuciones SET generacion_motor=7 WHERE estado='enviando'",[]).unwrap();
    let fin:String=db.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ','now')",[],|r|r.get(0)).unwrap();
    use sircle::shared::operaciones::resolver_barrera_de_motor_parado;
    assert!(resolver_barrera_de_motor_parado(&mut sqlite::abrir_existente(&servidor.db).unwrap(),7,7,&fin).is_err());
    assert!(resolver_barrera_de_motor_parado(&mut sqlite::abrir_existente(&servidor.db).unwrap(),7,8,&fin).is_err());
    db.execute("UPDATE reservas_operaciones SET vence=unixepoch()-1 WHERE ambito=?1",[id]).unwrap();
    let mut conexion=sqlite::abrir_existente(&servidor.db).unwrap();
    assert_eq!(resolver_barrera_de_motor_parado(&mut conexion,6,8,&fin).unwrap(),0);
    assert_eq!(resolver_barrera_de_motor_parado(&mut conexion,7,8,&fin).unwrap(),1);
    assert_eq!(resolver_barrera_de_motor_parado(&mut conexion,7,8,&fin).unwrap(),0);
    let ruta=format!("/api/intentos/{id}/operacion?operacion_id={:032x}",1);
    let resultado=servidor.consultar("GET",&ruta,Some(cookie),None).await;
    assert_eq!(resultado.estado,StatusCode::OK);
    assert_eq!(resultado.cuerpo["motivo"],"fin_tras_incertidumbre");
    assert!(resultado.cuerpo.get("recuperacion_id").is_none());
}

#[derive(Default)]
struct Control {
    primera_llamada: Notify,
    liberar: Notify,
    operaciones: Mutex<Vec<String>>,
    salida_invalida: AtomicBool,
}

async fn inventario() -> Json<Value> {
    Json(json!({"models":[{"name":MODELO,"digest":DIGEST_MODELO}]}))
}

async fn marca_motor() -> Json<Value> {
    Json(json!({"modelo":MODELO,"digest":DIGEST_MODELO,"generacion":"67bae062-17d1-44c5-90ba-ff31262edb99",
        "carga_sin_generacion":true}))
}

#[tokio::test]
async fn la_marca_y_la_parada_deben_corresponder_a_la_instancia_previa() {
    use sircle::modules::entrevista::ollama::Ollama;

    let listener=TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url=format!("http://{}",listener.local_addr().unwrap());
    let app=Router::new().route("/api/tags",get(inventario)).route("/sircle/motor/preparado",get(marca_motor));
    let tarea=tokio::spawn(async move { axum::serve(listener,app).await.unwrap() });
    let motor=Ollama::nueva(&url).unwrap();
    let id="0123456789ab".to_string()+&"c".repeat(52);
    let marca=json!({"modelo":MODELO,"digest":DIGEST_MODELO,"generacion":"97bae062-17d1-44c5-90ba-ff31262edb99",
        "instancia":"0123456789ab","carga_sin_generacion":true});
    let mut salida=json!([{ "Id":id, "State":{"Status":"exited","Running":false,"Restarting":false,
        "Pid":0,"FinishedAt":"2026-01-01T00:00:00Z"} }]);
    assert!(motor.verificar_recuperacion(&marca.to_string(),&salida.to_string()).await.is_ok());
    salida[0]["State"]["Running"]=json!(true);
    assert!(motor.verificar_recuperacion(&marca.to_string(),&salida.to_string()).await.is_err());
    salida[0]["State"]["Running"]=json!(false);
    salida[0]["Id"]=json!("a".repeat(64));
    assert!(motor.verificar_recuperacion(&marca.to_string(),&salida.to_string()).await.is_err());
    tarea.abort();
}

async fn evaluar(State(control): State<Arc<Control>>, headers: HeaderMap, Json(datos): Json<Value>) -> Json<Value> {
    let numero = {
        let mut ops = control.operaciones.lock().unwrap();
        ops.push(headers["x-sircle-operacion"].to_str().unwrap().to_owned());
        ops.len()
    };
    if numero == 1 {
        control.primera_llamada.notify_one();
        control.liberar.notified().await;
    }
    if control.salida_invalida.load(Ordering::SeqCst) {
        return Json(json!({"model":MODELO,"done":true,"done_reason":"stop","prompt_eval_count":80,"eval_count":12,
            "message":{"content":"not json"}}));
    }
    let entrada: Value = serde_json::from_str(datos["messages"][1]["content"].as_str().unwrap()).unwrap();
    let resultados: serde_json::Map<String, Value> = entrada["criterios"].as_array().unwrap().iter().map(|c| {
        let id = c["id"].as_str().unwrap();
        (id.to_owned(), json!({"a":format!("Ensayo de toma {numero}"),"j":"omision","e":[],
            "x":"El registro de esta prueba está vacío.","m":"Realiza y registra la acción del criterio."}))
    }).collect();
    Json(json!({"model":MODELO,"done":true,"done_reason":"stop","prompt_eval_count":80,"eval_count":12,
        "message":{"content":json!({"resultados":resultados}).to_string()}}))
}

async fn comprobar_toma_larga(forzar_perdida: bool,controlado:bool) {
    let servidor = Servidor::nuevo();
    let mut db = sqlite::abrir_existente(&servidor.db).unwrap();
    let v1 = versiones_rubrica::cargar(&mut db, V1);
    rubricas::habilitar_ensayo(&db, v1.id).unwrap();
    let intento = versiones_rubrica::abrir(&servidor, intento_lr::ESTUDIANTE_LR, v1).await;
    intento_lr::resolver_pre(&servidor, &intento.id);
    let acuse = servidor.peticion("POST", &format!("/api/intentos/{}/entrega", intento.id), Some(&intento.cookie),
        Some("e22-entrega"), Some(json!({"revision_esperada":1}))).await;
    assert_eq!(acuse.estado, StatusCode::CREATED);
    let entrega = acuse.cuerpo["entrega_id"].as_str().unwrap();
    let control = Arc::new(Control::default());
    let motor = Router::new().route("/api/tags",get(inventario)).route("/sircle/motor/preparado",get(marca_motor))
        .route("/api/chat",post(evaluar)).with_state(control.clone());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let http = tokio::spawn(async move { axum::serve(listener, motor).await.unwrap() });
    let binario=Path::new(env!("CARGO_BIN_EXE_sircle"));
    let supervisor=if controlado { Supervisor::iniciar_controlado(binario,&url).await.unwrap() }
        else { Supervisor::iniciar(binario,&url).await.unwrap() };
    let app = Estado::con_base(servidor.db.clone()).unwrap().con_trabajadores(supervisor.clone())
        .con_epoca_persistida().unwrap().con_ollama(sircle::modules::entrevista::ollama::Ollama::nueva(&url).unwrap());
    #[cfg(feature="dobles-m02")]
    if controlado {
        let vector=trabajos::vector_de_doble(&mut db,entrega).unwrap();
        app.autorizar_vector_de_doble(sircle::agentes::mensajes::Agente::Evaluador,&vector,80).await.unwrap();
    }
    let primera_app = app.clone();
    let primera = tokio::spawn(async move { trabajos::procesar_siguiente(&primera_app).await.unwrap() });
    timeout(Duration::from_secs(15), control.primera_llamada.notified()).await.unwrap();
    let vigente = || db.query_row(
        "SELECT toma_id,vence FROM trabajos_evaluacion WHERE entrega_id=?1",
        [entrega], |r| Ok((r.get::<_, String>(0)?,r.get::<_, i64>(1)?)),
    ).unwrap();
    let (toma_anterior, vencimiento) = vigente();
    if forzar_perdida {
        db.execute("UPDATE trabajos_evaluacion SET vence=unixepoch()-1 WHERE entrega_id=?1 AND toma_id=?2",
            rusqlite::params![entrega,toma_anterior]).unwrap();
        sleep(Duration::from_secs(11)).await;
    } else {
        sleep(Duration::from_secs(31)).await;
        assert!(vigente().1 > vencimiento);
    }
    if controlado {
        let estado:String=db.query_row("SELECT estado FROM ejecuciones WHERE clase='evaluacion' AND entrega_id=?1",
            [entrega],|r|r.get(0)).unwrap();
        assert_eq!(estado,"enviando");
    }
    assert_eq!(vigente().0, toma_anterior);
    assert!(!trabajos::procesar_siguiente(&app).await.unwrap());
    assert_eq!(db.query_row("SELECT count(*) FROM evaluaciones", [], |r| r.get::<_, i64>(0)).unwrap(), 0);
    control.liberar.notify_one();
    assert_eq!(timeout(Duration::from_secs(10), primera).await.unwrap().unwrap(), !forzar_perdida);
    if controlado {
        let estado:String=db.query_row("SELECT estado FROM ejecuciones WHERE clase='evaluacion' AND entrega_id=?1",
            [entrega],|r|r.get(0)).unwrap();
        assert_eq!(estado,if forzar_perdida {"resuelta"} else {"confirmada"});
    }
    let (trabajo, error): (String, Option<String>) = db.query_row(
        "SELECT estado,ultimo_error FROM trabajos_evaluacion WHERE entrega_id=?1",
        [entrega], |r| Ok((r.get(0)?,r.get(1)?)),
    ).unwrap();
    let evaluaciones = db.query_row("SELECT count(*) FROM evaluaciones", [], |r| r.get::<_, i64>(0)).unwrap();
    assert_eq!(evaluaciones, i64::from(!forzar_perdida));
    if forzar_perdida {
        assert_eq!(trabajo, "pendiente");
        assert_eq!(error.as_deref(), Some("toma_perdida"));
    } else {
        let (operacion,borrador): (String,String) = db.query_row(
            "SELECT operacion_id,borrador FROM evaluaciones WHERE entrega_id=?1",
            [entrega], |r| Ok((r.get(0)?,r.get(1)?)),
        ).unwrap();
        assert_eq!(trabajo, "terminado");
        assert!(error.is_none());
        assert_eq!(operacion, toma_anterior);
        assert!(borrador.contains("Ensayo de toma 1"));
    }
    assert_eq!(db.query_row("SELECT count(*) FROM trazas_evaluacion", [], |r| r.get::<_, i64>(0)).unwrap(), evaluaciones);
    assert!(!trabajos::procesar_siguiente(&app).await.unwrap());
    assert_eq!(*control.operaciones.lock().unwrap(), [toma_anterior]);
    supervisor.apagar().await;
    http.abort();
    println!("EVIDENCIA_R01 {}", json!({"controlado":controlado,"perdida_forzada":forzar_perdida,"evaluaciones":evaluaciones,
        "invocaciones":1,"trabajo":trabajo,"causa":error}));
}

#[cfg(feature="dobles-m02")]
#[tokio::test]
async fn fallo_de_traza_revierte_evaluacion_revision_y_finalizacion_t100() {
    use sircle::{agentes::mensajes::Agente, modules::entrevista::ollama::Ollama};

    let servidor=Servidor::nuevo();
    let mut db=sqlite::abrir_existente(&servidor.db).unwrap();
    let rubrica=versiones_rubrica::cargar(&mut db,V1);
    rubricas::habilitar_ensayo(&db,rubrica.id).unwrap();
    let intento=versiones_rubrica::abrir(&servidor,intento_lr::ESTUDIANTE_LR,rubrica).await;
    intento_lr::resolver_pre(&servidor,&intento.id);
    let acuse=servidor.peticion("POST",&format!("/api/intentos/{}/entrega",intento.id),Some(&intento.cookie),
        Some("t100-fallo-persistencia"),Some(json!({"revision_esperada":1}))).await;
    assert_eq!(acuse.estado,StatusCode::CREATED,"{:?}",acuse.cuerpo);
    let entrega=acuse.cuerpo["entrega_id"].as_str().unwrap();

    let control=Arc::new(Control::default());
    let motor=Router::new().route("/api/tags",get(inventario)).route("/sircle/motor/preparado",get(marca_motor))
        .route("/api/chat",post(evaluar)).with_state(control.clone());
    let listener=TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url=format!("http://{}",listener.local_addr().unwrap());
    let http=tokio::spawn(async move { axum::serve(listener,motor).await.unwrap() });
    let supervisor=Supervisor::iniciar_controlado(Path::new(env!("CARGO_BIN_EXE_sircle")),&url).await.unwrap();
    let app=Estado::con_base(servidor.db.clone()).unwrap().con_epoca_persistida().unwrap()
        .con_trabajadores(supervisor.clone()).con_ollama(Ollama::nueva(&url).unwrap());
    let vector=trabajos::vector_de_doble(&mut db,entrega).unwrap();
    app.autorizar_vector_de_doble(Agente::Evaluador,&vector,80).await.unwrap();
    db.execute_batch("CREATE TRIGGER inyectar_fallo_traza_t100 BEFORE INSERT ON trazas_evaluacion
        BEGIN SELECT RAISE(ABORT,'fallo controlado de persistencia de traza'); END;").unwrap();

    let app_procesar=app.clone();
    let procesamiento=tokio::spawn(async move { trabajos::procesar_siguiente(&app_procesar).await });
    timeout(Duration::from_secs(15),control.primera_llamada.notified()).await.unwrap();
    control.liberar.notify_one();
    let resultado=timeout(Duration::from_secs(15),procesamiento).await.unwrap().unwrap();
    assert_eq!(resultado.unwrap(),false,"el fallo de persistencia concilia la ejecución y deja el trabajo en revisión manual");
    assert_eq!(control.operaciones.lock().unwrap().len(),1,"la falla ocurre después de una única inferencia controlada");

    for tabla in ["evaluaciones","revisiones_evaluacion","trazas_evaluacion"] {
        let cantidad:i64=match tabla {
            "evaluaciones"=>db.query_row("SELECT count(*) FROM evaluaciones WHERE entrega_id=?1",[entrega],|r|r.get(0)).unwrap(),
            "revisiones_evaluacion"=>db.query_row("SELECT count(*) FROM revisiones_evaluacion",[],|r|r.get(0)).unwrap(),
            _=>db.query_row("SELECT count(*) FROM trazas_evaluacion",[],|r|r.get(0)).unwrap(),
        };
        assert_eq!(cantidad,0,"no queda persistencia parcial en {tabla}");
    }
    let (estado_trabajo,manual,causa,estado_ejecucion):(String,bool,String,String)=db.query_row(
        "SELECT w.estado,w.manual,w.ultimo_error,x.estado FROM trabajos_evaluacion w JOIN ejecuciones x ON x.entrega_id=w.entrega_id
         WHERE w.entrega_id=?1 AND x.clase='evaluacion' ORDER BY x.secuencia DESC LIMIT 1",[entrega],
        |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)),
    ).unwrap();
    assert_eq!((estado_trabajo.as_str(),manual,causa.as_str()),("pendiente",true,"revision_tecnica"),
        "el error conciliado deriva a revisión sin marcar el trabajo terminado");
    assert_ne!(estado_ejecucion,"confirmada","el resultado no se confirma si no persistieron revisión y traza");

    supervisor.apagar().await;
    http.abort();
}

#[cfg(feature="dobles-m02")]
#[tokio::test]
async fn despachos_concurrentes_guardan_un_solo_borrador_revision_y_traza() {
    use sircle::{agentes::mensajes::Agente, modules::entrevista::ollama::Ollama};

    let servidor=Servidor::nuevo();
    let mut db=sqlite::abrir_existente(&servidor.db).unwrap();
    let rubrica=versiones_rubrica::cargar(&mut db,V1);
    rubricas::habilitar_ensayo(&db,rubrica.id).unwrap();
    let intento=versiones_rubrica::abrir(&servidor,intento_lr::ESTUDIANTE_LR,rubrica).await;
    intento_lr::resolver_pre(&servidor,&intento.id);
    let acuse=servidor.peticion("POST",&format!("/api/intentos/{}/entrega",intento.id),Some(&intento.cookie),
        Some("evaluacion-concurrente-unica"),Some(json!({"revision_esperada":1}))).await;
    assert_eq!(acuse.estado,StatusCode::CREATED,"{:?}",acuse.cuerpo);
    let entrega=acuse.cuerpo["entrega_id"].as_str().unwrap();

    let control=Arc::new(Control::default());
    let motor=Router::new().route("/api/tags",get(inventario)).route("/sircle/motor/preparado",get(marca_motor))
        .route("/api/chat",post(evaluar)).with_state(control.clone());
    let listener=TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url=format!("http://{}",listener.local_addr().unwrap());
    let http=tokio::spawn(async move { axum::serve(listener,motor).await.unwrap() });
    let supervisor=Supervisor::iniciar_controlado(Path::new(env!("CARGO_BIN_EXE_sircle")),&url).await.unwrap();
    let app=Estado::con_base(servidor.db.clone()).unwrap().con_epoca_persistida().unwrap()
        .con_trabajadores(supervisor.clone()).con_ollama(Ollama::nueva(&url).unwrap());
    let vector=trabajos::vector_de_doble(&mut db,entrega).unwrap();
    app.autorizar_vector_de_doble(Agente::Evaluador,&vector,80).await.unwrap();

    let primera_app=app.clone();
    let primera=tokio::spawn(async move { trabajos::procesar_siguiente(&primera_app).await.unwrap() });
    timeout(Duration::from_secs(15),control.primera_llamada.notified()).await.unwrap();
    assert_eq!(control.operaciones.lock().unwrap().len(),1);
    let estado:String=db.query_row(
        "SELECT estado FROM ejecuciones WHERE entrega_id=?1 AND clase='evaluacion'",[entrega],|r|r.get(0),
    ).unwrap();
    assert_eq!(estado,"enviando");

    assert!(!timeout(Duration::from_secs(5),trabajos::procesar_siguiente(&app)).await.unwrap().unwrap(),
        "un segundo despertar no adquiere otra toma mientras la primera inferencia está activa");
    assert_eq!(db.query_row("SELECT count(*) FROM evaluaciones WHERE entrega_id=?1",[entrega],|r|r.get::<_,i64>(0)).unwrap(),0);
    assert_eq!(db.query_row("SELECT count(*) FROM ejecuciones WHERE entrega_id=?1 AND estado IN ('autorizada','enviando','incierta')",
        [entrega],|r|r.get::<_,i64>(0)).unwrap(),1);
    assert_eq!(control.operaciones.lock().unwrap().len(),1,"no se envía una segunda inferencia");

    control.liberar.notify_one();
    assert!(timeout(Duration::from_secs(15),primera).await.unwrap().unwrap());
    let confirmadas:i64=db.query_row(
        "SELECT count(*) FROM evaluaciones v
         JOIN revisiones_evaluacion r ON r.evaluacion_id=v.id AND r.revision=1
         JOIN trazas_evaluacion t ON t.evaluacion_id=v.id
         JOIN trabajos_evaluacion w ON w.entrega_id=v.entrega_id AND w.estado='terminado'
         WHERE v.entrega_id=?1",[entrega],|r|r.get(0),
    ).unwrap();
    assert_eq!(confirmadas,1,"borrador, revisión inicial, traza y finalización se confirman juntos");
    assert_eq!(db.query_row("SELECT count(*) FROM evaluaciones WHERE entrega_id=?1",[entrega],|r|r.get::<_,i64>(0)).unwrap(),1);
    assert_eq!(db.query_row("SELECT count(*) FROM revisiones_evaluacion r JOIN evaluaciones v ON v.id=r.evaluacion_id WHERE v.entrega_id=?1",
        [entrega],|r|r.get::<_,i64>(0)).unwrap(),1);
    assert_eq!(db.query_row("SELECT count(*) FROM trazas_evaluacion t JOIN evaluaciones v ON v.id=t.evaluacion_id WHERE v.entrega_id=?1",
        [entrega],|r|r.get::<_,i64>(0)).unwrap(),1);
    assert_eq!(db.query_row("SELECT count(*) FROM ejecuciones WHERE entrega_id=?1 AND estado='confirmada'",[entrega],|r|r.get::<_,i64>(0)).unwrap(),1);
    assert_eq!(control.operaciones.lock().unwrap().len(),1);
    assert!(!trabajos::procesar_siguiente(&app).await.unwrap());

    supervisor.apagar().await;
    http.abort();
}

#[tokio::test]
async fn una_toma_renovada_confirma_una_evaluacion_mayor_que_treinta_segundos() {
    comprobar_toma_larga(false,false).await;
}

#[tokio::test]
async fn perder_la_renovacion_conserva_el_despacho_y_evitar_repetir() {
    comprobar_toma_larga(true,false).await;
}

#[cfg(feature="dobles-m02")]
#[tokio::test]
async fn el_planificador_renueva_la_toma_durante_la_llamada_controlada() {
    comprobar_toma_larga(false,true).await;
}

#[cfg(feature="dobles-m02")]
#[tokio::test]
async fn el_planificador_retiene_la_ejecucion_ante_perdida_de_toma() {
    comprobar_toma_larga(true,true).await;
}

#[cfg(feature="dobles-m02")]
#[tokio::test]
async fn el_reinicio_del_evaluador_con_motor_vivo_conserva_la_barrera_hasta_el_fin() {
    use sircle::agentes::mensajes::Agente;
    use sircle::modules::entrevista::ollama::Ollama;

    let servidor=Servidor::nuevo();
    let mut db=sqlite::abrir_existente(&servidor.db).unwrap();
    let v1=versiones_rubrica::cargar(&mut db,V1);
    rubricas::habilitar_ensayo(&db,v1.id).unwrap();
    let alumno=versiones_rubrica::abrir(&servidor,intento_lr::ESTUDIANTE_LR,v1).await;
    intento_lr::resolver_pre(&servidor,&alumno.id);
    let acuse=servidor.peticion("POST",&format!("/api/intentos/{}/entrega",alumno.id),Some(&alumno.cookie),
        Some("reinicio-evaluador"),Some(json!({"revision_esperada":1}))).await;
    assert_eq!(acuse.estado,StatusCode::CREATED);
    let entrega=acuse.cuerpo["entrega_id"].as_str().unwrap();
    let vector=trabajos::vector_de_doble(&mut db,entrega).unwrap();
    let control=Arc::new(Control::default());
    let motor=Router::new().route("/api/tags",get(inventario)).route("/sircle/motor/preparado",get(marca_motor))
        .route("/api/chat",post(evaluar)).with_state(control.clone());
    let listener=TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url=format!("http://{}",listener.local_addr().unwrap());
    let http=tokio::spawn(async move { axum::serve(listener,motor).await.unwrap() });
    let supervisor=Supervisor::iniciar_controlado(Path::new(env!("CARGO_BIN_EXE_sircle")),&url).await.unwrap();
    let app=Estado::con_base(servidor.db.clone()).unwrap().con_trabajadores(supervisor.clone())
        .con_epoca_persistida().unwrap().con_ollama(Ollama::nueva(&url).unwrap());
    app.autorizar_vector_de_doble(Agente::Evaluador,&vector,80).await.unwrap();

    let en_curso=app.clone();
    let primera=tokio::spawn(async move { trabajos::procesar_siguiente(&en_curso).await.unwrap() });
    timeout(Duration::from_secs(15),control.primera_llamada.notified()).await.unwrap();
    assert_eq!(control.operaciones.lock().unwrap().len(),1);
    let estado:String=db.query_row("SELECT estado FROM ejecuciones WHERE clase='evaluacion' AND entrega_id=?1",
        [entrega],|r|r.get(0)).unwrap();
    assert_eq!(estado,"enviando");

    // Simula el arranque del coordinador después de caer la aplicación mientras
    // el motor aún conserva la petición. La nueva instancia debe leer la barrera.
    let reiniciado=Estado::con_base(servidor.db.clone()).unwrap().con_trabajadores(supervisor.clone())
        .con_epoca_persistida().unwrap().con_ollama(Ollama::nueva(&url).unwrap());
    assert!(reiniciado.autorizar_vector_de_doble(Agente::Evaluador,&vector,80).await.is_err());
    assert!(!trabajos::procesar_siguiente(&reiniciado).await.unwrap());
    assert_eq!(control.operaciones.lock().unwrap().len(),1,"no se debe solapar una segunda llamada");
    assert_eq!(db.query_row("SELECT estado FROM ejecuciones WHERE clase='evaluacion' AND entrega_id=?1",
        [entrega],|r|r.get::<_,String>(0)).unwrap(),"enviando");

    control.liberar.notify_one();
    assert!(timeout(Duration::from_secs(10),primera).await.unwrap().unwrap());
    assert_eq!(db.query_row("SELECT estado FROM ejecuciones WHERE clase='evaluacion' AND entrega_id=?1",
        [entrega],|r|r.get::<_,String>(0)).unwrap(),"confirmada");
    assert_eq!(db.query_row("SELECT count(*) FROM evaluaciones WHERE entrega_id=?1",[entrega],|r|r.get::<_,i64>(0)).unwrap(),1);
    assert!(!trabajos::procesar_siguiente(&reiniciado).await.unwrap());
    assert_eq!(control.operaciones.lock().unwrap().len(),1,"el estado reiniciado sigue protegido");
    println!("EVIDENCIA_T074_REINICIO_EVALUADOR {}",json!({"antes_del_fin":"enviando","tras_el_fin":"confirmada",
        "barrera_tras_reinicio":true,"evaluaciones":1,"invocaciones":control.operaciones.lock().unwrap().len()}));
    supervisor.apagar().await;
    http.abort();
}

#[cfg(feature="dobles-m02")]
#[tokio::test]
async fn una_entrevista_contextual_controlada_confirma_solo_una_invocacion() {
    comprobar_entrevista_controlada(true).await;
}

#[cfg(feature="dobles-m02")]
#[tokio::test]
async fn una_entrevista_sin_fin_acreditado_conserva_la_barrera_tras_reiniciar() {
    comprobar_entrevista_controlada(false).await;
}

#[cfg(feature="dobles-m02")]
#[tokio::test]
async fn sqlite_perdida_despues_de_autorizar_conserva_barrera_al_reiniciar() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use sircle::{agentes::mensajes::{Agente, Pregunta}, modules::{entrevista::{hechos, ollama::Ollama}, intentos::intento}};

    let mut servidor = Servidor::nuevo();
    let envios = Arc::new(AtomicUsize::new(0));
    let recibida = Arc::new(Notify::new());
    let continuar = Arc::new(Notify::new());
    let control = (envios.clone(), recibida.clone(), continuar.clone());
    let motor = Router::new()
        .route("/api/tags", get(inventario))
        .route("/sircle/motor/preparado", get(marca_motor))
        .route("/api/chat", post(|State((envios, recibida, continuar)): State<(Arc<AtomicUsize>, Arc<Notify>, Arc<Notify>)>, Json(datos): Json<Value>| async move {
            assert_eq!(datos["model"], MODELO);
            envios.fetch_add(1, Ordering::SeqCst);
            recibida.notify_one();
            continuar.notified().await;
            Json(json!({"model":MODELO,"done":true,"done_reason":"stop","prompt_eval_count":80,"eval_count":5,
                "message":{"content":"{\"hecho_id\":\"lr-inicio\"}"}}))
        })).with_state(control);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let http = tokio::spawn(async move { axum::serve(listener, motor).await.unwrap() });
    let supervisor = Supervisor::iniciar_controlado(Path::new(env!("CARGO_BIN_EXE_sircle")), &url).await.unwrap();
    let estado = Estado::con_base(servidor.db.clone()).unwrap().con_catalogo_ensayo().con_epoca_persistida().unwrap()
        .con_trabajadores(supervisor.clone()).con_ollama(Ollama::nueva(&url).unwrap());
    servidor.app = router(estado.clone());
    let (cookie, _) = servidor.entrar("estudiante-lr").await;
    let alta = intento_lr::alta(&servidor, &cookie).await;
    let id = alta.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor, id);
    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    let vigente = intento::recuperar(&db, id, "estudiante-lr").unwrap();
    let candidatos = hechos::candidatos_lr(&db, &vigente).unwrap();
    let texto = "¿Cuándo empezaste a notar que te faltaba el aire?";
    let vector = Pregunta {
        texto: texto.into(),
        candidatos: candidatos.iter().filter(|hecho| hecho.id == "lr-inicio").map(Into::into).collect(),
        memoria: Vec::new(),
    };
    drop(db);
    estado.autorizar_vector_de_doble(Agente::Lr, &vector, 80).await.unwrap();

    let ruta = format!("/api/intentos/{id}/turnos");
    let app = servidor.app.clone();
    let ruta_peticion = ruta.clone();
    let cookie_peticion = cookie.clone();
    let texto_peticion = texto.to_owned();
    let peticion = tokio::spawn(async move {
        desde_router(app, "POST", &ruta_peticion, Some(&cookie_peticion), Some("sqlite-ausente"),
            Some(json!({"texto":texto_peticion}))).await
    });
    timeout(Duration::from_secs(15), recibida.notified()).await.unwrap();
    let respaldo = servidor.db.with_extension("durante-ejecucion.sqlite");
    std::fs::rename(&servidor.db, &respaldo).unwrap();
    continuar.notify_one();
    let (fallo, _, cuerpo) = timeout(Duration::from_secs(15), peticion).await.unwrap().unwrap();
    assert_eq!(fallo, StatusCode::SERVICE_UNAVAILABLE, "SQLite ausente: {cuerpo}");
    assert_eq!(cuerpo["codigo"], "base_no_disponible");
    assert_eq!(envios.load(Ordering::SeqCst), 1);
    std::fs::rename(&respaldo, &servidor.db).unwrap();

    let reiniciado = Estado::con_base(servidor.db.clone()).unwrap().con_catalogo_ensayo().con_epoca_persistida().unwrap()
        .con_trabajadores(supervisor.clone()).con_ollama(Ollama::nueva(&url).unwrap());
    servidor.app = router(reiniciado.clone());
    assert!(reiniciado.autorizar_vector_de_doble(Agente::Lr, &vector, 80).await.is_err());
    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    assert_eq!(db.query_row("SELECT count(*) FROM ejecuciones WHERE estado IN ('enviando','incierta')", [], |r| r.get::<_, i64>(0)).unwrap(), 1);
    assert_eq!(db.query_row("SELECT count(*) FROM turnos WHERE intento_id=?1", [id], |r| r.get::<_, i64>(0)).unwrap(), 0);
    drop(db);

    let segunda = servidor.peticion("POST", &ruta, Some(&cookie), Some("segunda-tras-reinicio"), Some(json!({"texto":texto}))).await;
    assert_eq!(segunda.estado, StatusCode::CONFLICT, "{:?}", segunda.cuerpo);
    assert_eq!(envios.load(Ordering::SeqCst), 1, "no debe repetirse la inferencia tras perder SQLite");
    let lectura = servidor.consultar("GET", &format!("/api/intentos/{id}"), Some(&cookie), None).await;
    assert_eq!(lectura.estado, StatusCode::OK);

    let db = sqlite::abrir_existente(&servidor.db).unwrap();
    db.execute("INSERT INTO identidades VALUES ('estudiante-segundo-ensayo','estudiante')", []).unwrap();
    db.execute("INSERT INTO asignaciones VALUES ('lr-ensayo','estudiante-segundo-ensayo','docente-demo')", []).unwrap();
    drop(db);
    let (otra_cookie, _) = servidor.entrar("estudiante-segundo-ensayo").await;
    let otro = intento_lr::alta(&servidor, &otra_cookie).await;
    assert_eq!(otro.estado, StatusCode::CREATED);
    let otro_id = otro.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor, otro_id);
    let otra_ruta = format!("/api/intentos/{otro_id}/turnos");
    let rapida = servidor.peticion("POST", &otra_ruta, Some(&otra_cookie), Some("rapida-durante-barrera"),
        Some(json!({"texto":"¿Cuándo empezó la disnea?"}))).await;
    assert_eq!(rapida.estado, StatusCode::CREATED, "{:?}", rapida.cuerpo);
    assert_eq!(envios.load(Ordering::SeqCst), 1, "la ruta rápida no debe invocar el doble");
    println!("EVIDENCIA_T074_SQLITE {}", json!({"primer_resultado":fallo.as_u16(),"reanudar":segunda.estado.as_u16(),
        "lectura":lectura.estado.as_u16(),"rapida":rapida.estado.as_u16(),"invocaciones":envios.load(Ordering::SeqCst),
        "barrera_persistida":true,"retorno_automatico":false}));
    supervisor.apagar().await;
    http.abort();
}

async fn desde_router(
    app: Router, metodo: &str, ruta: &str, cookie: Option<&str>, clave: Option<&str>, cuerpo: Option<Value>,
) -> (StatusCode, HeaderMap, Value) {
    let mut peticion = Request::builder().method(metodo).uri(ruta);
    if let Some(cookie) = cookie { peticion = peticion.header(header::COOKIE, cookie); }
    if let Some(clave) = clave { peticion = peticion.header("idempotency-key", clave); }
    let cuerpo = match cuerpo {
        Some(cuerpo) => { peticion = peticion.header(header::CONTENT_TYPE, "application/json"); Body::from(cuerpo.to_string()) }
        None => Body::empty(),
    };
    let respuesta = app.oneshot(peticion.body(cuerpo).unwrap()).await.unwrap();
    let (partes, cuerpo) = respuesta.into_parts();
    let bytes = to_bytes(cuerpo, 1024 * 1024).await.unwrap();
    let cuerpo = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (partes.status, partes.headers, cuerpo)
}

#[cfg(feature="dobles-m02")]
async fn comprobar_entrevista_controlada(fin:bool) {
    use std::sync::atomic::{AtomicUsize,Ordering};
    use sircle::{agentes::mensajes::{Agente,Pregunta}, modules::{entrevista::{hechos,ollama::Ollama},intentos::intento}};

    let mut servidor=Servidor::nuevo();
    let envios=Arc::new(AtomicUsize::new(0));
    let proyecciones=Arc::new(AtomicUsize::new(0));
    let eventos_proyeccion=proyecciones.clone();
    let observador=sircle::shared::trazas::Observador::nuevo(move |evento| {
        if evento["etapa"]=="proyeccion_contextual" {
            eventos_proyeccion.fetch_add(1,Ordering::SeqCst);
        }
    });
    let motor=Router::new().route("/api/tags",get(inventario)).route("/sircle/motor/preparado",get(marca_motor))
        .route("/api/chat",post(|State((envios,fin)):State<(Arc<AtomicUsize>,bool)>,Json(datos):Json<Value>| async move {
            envios.fetch_add(1,Ordering::SeqCst);
            assert_eq!(datos["model"],MODELO);
            Json(json!({"model":MODELO,"done":fin,"done_reason":"stop","prompt_eval_count":80,"eval_count":5,
                "message":{"content":"{\"hecho_id\":\"lr-inicio\"}"}}))
        })).with_state((envios.clone(),fin));
    let listener=TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url=format!("http://{}",listener.local_addr().unwrap());
    let http=tokio::spawn(async move { axum::serve(listener,motor).await.unwrap() });
    let supervisor=Supervisor::iniciar_controlado(Path::new(env!("CARGO_BIN_EXE_sircle")),&url).await.unwrap();
    let estado=Estado::con_base(servidor.db.clone()).unwrap().con_catalogo_ensayo().con_epoca_persistida().unwrap()
        .con_trabajadores(supervisor.clone()).con_ollama(Ollama::nueva(&url).unwrap()).con_observador(observador);
    servidor.app=router(estado.clone());
    let (cookie,_)=servidor.entrar("estudiante-lr").await;
    let alta=intento_lr::alta(&servidor,&cookie).await;
    let id=alta.cuerpo["intento_id"].as_str().unwrap();
    intento_lr::resolver_pre(&servidor,id);
    let db=sqlite::abrir_existente(&servidor.db).unwrap();
    let recuperado=intento::recuperar(&db,id,"estudiante-lr").unwrap();
    let candidatos=hechos::candidatos_lr(&db,&recuperado).unwrap();
    let texto="¿Cuándo empezaste a notar que te faltaba el aire?";
    let vector=Pregunta { texto:texto.into(),candidatos:candidatos.iter().filter(|hecho|hecho.id=="lr-inicio").map(Into::into).collect(),memoria:Vec::new() };
    let ruta=format!("/api/intentos/{id}/turnos");
    let previo=servidor.peticion("POST",&ruta,Some(&cookie),Some("sin-vector"),Some(json!({"texto":texto}))).await;
    assert_eq!(previo.estado,StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(envios.load(Ordering::SeqCst),0);
    assert_eq!(proyecciones.load(Ordering::SeqCst),0,"sin permiso auténtico no se proyecta contexto");
    estado.autorizar_vector_de_doble(Agente::Lr,&vector,80).await.unwrap();
    let confirmada=servidor.peticion("POST",&ruta,Some(&cookie),Some("vector-unico"),Some(json!({"texto":texto}))).await;
    if !fin {
        assert_eq!(confirmada.estado,StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(confirmada.cuerpo["codigo"],"ejecucion_incierta");
        assert_eq!(envios.load(Ordering::SeqCst),1);
        assert_eq!(proyecciones.load(Ordering::SeqCst),1,"el permiso auténtico debe producir una proyección única");
        assert_eq!(db.query_row("SELECT count(*) FROM ejecuciones WHERE estado='incierta'",[],|r|r.get::<_,i64>(0)).unwrap(),1);
        assert_eq!(db.query_row("SELECT count(*) FROM turnos",[],|r|r.get::<_,i64>(0)).unwrap(),0);
        let reiniciado=Estado::con_base(servidor.db.clone()).unwrap().con_catalogo_ensayo().con_epoca_persistida().unwrap()
            .con_trabajadores(supervisor.clone()).con_ollama(Ollama::nueva(&url).unwrap());
        assert!(reiniciado.autorizar_vector_de_doble(Agente::Lr,&vector,80).await.is_err());
        servidor.app=router(reiniciado);
        let posterior=servidor.peticion("POST",&ruta,Some(&cookie),Some("segunda-clave"),Some(json!({"texto":texto}))).await;
        assert_eq!(posterior.estado,StatusCode::CONFLICT);
        assert_eq!(envios.load(Ordering::SeqCst),1);
        supervisor.apagar().await;
        http.abort();
        return;
    }
    assert_eq!(confirmada.estado,StatusCode::CREATED,"{:?}",confirmada.cuerpo);
    assert_eq!(proyecciones.load(Ordering::SeqCst),1,"el permiso auténtico debe producir una proyección única");
    let mismo=servidor.peticion("POST",&ruta,Some(&cookie),Some("vector-unico"),Some(json!({"texto":texto}))).await;
    assert_eq!(mismo.estado,StatusCode::OK);
    assert_eq!(mismo.cuerpo,confirmada.cuerpo);
    let posteriores=servidor.peticion("POST",&ruta,Some(&cookie),Some("vector-consumido"),Some(json!({"texto":texto}))).await;
    assert_eq!(posteriores.estado,StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(envios.load(Ordering::SeqCst),1);
    assert_eq!(proyecciones.load(Ordering::SeqCst),1,"reenvíos sin permiso no deben proyectar otra vez");
    assert_eq!(db.query_row("SELECT count(*) FROM ejecuciones WHERE estado='confirmada' AND ruta='inferencia'",[],|r|r.get::<_,i64>(0)).unwrap(),1);
    supervisor.apagar().await;
    http.abort();
}

#[cfg(feature="dobles-m02")]
#[tokio::test]
async fn dos_reactivaciones_docentes_preservan_un_unico_ciclo_y_su_acuse() {
    use sircle::{agentes::mensajes::Agente,modules::entrevista::ollama::Ollama};

    let mut servidor=Servidor::nuevo();
    let mut db=sqlite::abrir_existente(&servidor.db).unwrap();
    let v1=versiones_rubrica::cargar(&mut db,V1);
    rubricas::habilitar_ensayo(&db,v1.id).unwrap();
    let alumno=versiones_rubrica::abrir(&servidor,intento_lr::ESTUDIANTE_LR,v1).await;
    intento_lr::resolver_pre(&servidor,&alumno.id);
    let (docente,_)=servidor.entrar("docente-demo").await;
    let acuse=servidor.peticion("POST",&format!("/api/intentos/{}/entrega",alumno.id),Some(&alumno.cookie),Some("entrega-ciclo"),
        Some(json!({"revision_esperada":1}))).await;
    assert_eq!(acuse.estado,StatusCode::CREATED);
    let entrega=acuse.cuerpo["entrega_id"].as_str().unwrap();
    db.execute("UPDATE trabajos_evaluacion SET manual=1,ultimo_error='motor_indisponible',aviso_tardio_ms=llegada_ms+240000
        WHERE entrega_id=?1",[entrega]).unwrap();
    let vector=trabajos::vector_de_doble(&mut db,entrega).unwrap();
    let tiempos=|| db.query_row("SELECT llegada_ms,aviso_tardio_ms,secuencia FROM trabajos_evaluacion WHERE entrega_id=?1",[entrega],
        |r|Ok((r.get::<_,i64>(0)?,r.get::<_,i64>(1)?,r.get::<_,i64>(2)?))).unwrap();
    let original=tiempos();
    let listener=TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url=format!("http://{}",listener.local_addr().unwrap());
    let motor=Router::new().route("/sircle/motor/preparado",get(marca_motor));
    let http=tokio::spawn(async move { axum::serve(listener,motor).await.unwrap() });
    let estado=Estado::con_base(servidor.db.clone()).unwrap().con_ollama(Ollama::nueva(&url).unwrap());
    estado.autorizar_vector_de_doble(Agente::Evaluador,&vector,80).await.unwrap();
    servidor.app=router(estado);
    let ruta=format!("/api/entregas/{entrega}/reintentos");
    let reactivar=|clave| servidor.peticion("POST",&ruta,Some(&docente),Some(clave),Some(json!({"ciclo":0,"motivo":"Causa conciliada"})));
    let (a,b)=tokio::join!(reactivar("uno"),reactivar("dos"));
    assert_eq!(usize::from(a.estado==StatusCode::OK)+usize::from(b.estado==StatusCode::OK),1);
    let (clave,correcta,conflicto)=if a.estado==StatusCode::OK { ("uno",a,b) } else { ("dos",b,a) };
    assert_eq!(conflicto.estado,StatusCode::CONFLICT);
    assert_eq!(correcta.cuerpo["ciclo"],1);
    assert_eq!(tiempos(),original);
    assert_eq!(db.query_row("SELECT count(*) FROM ciclos_evaluacion",[],|r|r.get::<_,i64>(0)).unwrap(),1);
    assert_eq!(db.query_row("SELECT count(*) FROM ejecuciones",[],|r|r.get::<_,i64>(0)).unwrap(),0);
    servidor.app=router(Estado::con_base(servidor.db.clone()).unwrap());
    let reenvio=servidor.peticion("POST",&ruta,Some(&docente),Some(clave),Some(json!({"ciclo":0,"motivo":"Causa conciliada"}))).await;
    assert_eq!(reenvio.estado,StatusCode::OK);
    assert_eq!(reenvio.cuerpo,correcta.cuerpo);
    http.abort();
}
