use std::{collections::HashSet, path::Path};

use serde_json::json;
use sircle::{
    agentes::{
        mensajes::{Agente, Cabecera, Pregunta, Solicitud},
        supervisor::{Acuse, Peticion, Supervisor},
    },
    modules::entrevista::ollama::{DIGEST_MODELO, MODELO},
};

#[test]
fn el_trabajador_sin_canal_explicito_no_inicia() {
    let resultado = std::process::Command::new(env!("CARGO_BIN_EXE_sircle"))
        .args(["trabajador", "--agente", "lr", "--ollama-url", "http://127.0.0.1:1"])
        .env_remove("SIRCLE_CANAL_DE_REGRESION")
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert!(!resultado.status.success());
    assert!(resultado.stdout.is_empty());
    assert!(String::from_utf8_lossy(&resultado.stderr).contains("requiere un canal autorizado"));
}

#[tokio::test]
async fn canal_controlado_rechaza_ipc_heredado_sin_permiso_del_planificador() {
    let supervisor = Supervisor::iniciar_controlado(Path::new(env!("CARGO_BIN_EXE_sircle")), "http://127.0.0.1:1")
        .await.unwrap();
    let solicitud = Peticion::Entrevistar(Solicitud {
        cabecera: Cabecera { operacion_id:"t072-sin-permiso".into(), intento_id:"intento".into(), agente:Agente::Lr,
            caso:"P01".into(), version:"v1".into(), fase:"inicial".into(), hablante:"LR".into() },
        contenido: Pregunta { texto:"¿Cuándo empezó la disnea?".into(), candidatos:Vec::new(), memoria:Vec::new() },
    });
    let rechazo = supervisor.enviar(Agente::Lr, solicitud).await.unwrap_err();
    assert!(rechazo.to_string().contains("permiso del planificador"), "{rechazo:#}");
    assert!(matches!(supervisor.enviar(Agente::Lr,
        Peticion::Probar { operacion_id:"t072-sondeo-sin-ia".into() }).await.unwrap(),
        Acuse::Prueba { agente:Agente::Lr, .. }));
    supervisor.apagar().await;
}

#[tokio::test]
async fn cuatro_identidades_envian_un_post_solo_despues_de_consumir_su_reto() {
    use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};

    use axum::{Json, Router, extract::State, routing::{get, post}};
    use sircle::{
        agentes::{
            autorizacion_ipc::{Correlacion, VERSION_PROTOCOLO, huella_solicitud},
            supervisor::{escribir, leer},
        },
        shared::trazas::ahora_ms,
    };
    use tokio::{io::BufReader, net::TcpListener, process::Command};

    let posts = Arc::new(AtomicUsize::new(0));
    let motor = Router::new()
        .route("/api/tags",get(|| async { Json(json!({"models":[{"name":MODELO,"digest":DIGEST_MODELO}]})) }))
        .route("/api/chat",post(|State(posts): State<Arc<AtomicUsize>>, Json(solicitud): Json<serde_json::Value>| async move {
            posts.fetch_add(1,Ordering::SeqCst);
            let resultado = if solicitud["format"]["properties"].get("resultados").is_some() {
                json!({"resultados":{"ejemplo":{"a":"Ensayo","e":[],"j":"omision","x":"Sin datos","m":"Revisar registro"}}})
            } else {
                json!({"hecho_id":"sin_hecho"})
            };
            Json(json!({"model":MODELO,"done":true,"done_reason":"stop","message":{"content":resultado.to_string()}}))
        })).with_state(posts.clone());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}",listener.local_addr().unwrap());
    let http = tokio::spawn(async move { axum::serve(listener,motor).await.unwrap() });
    for (i,(agente,caso,voz)) in [
        (Agente::Lr,"P01","LR"),(Agente::Nannu,"P02","Nannu"),
        (Agente::DanSparks,"P03","Dan Sparks"),(Agente::Evaluador,"P01","Evaluador"),
    ].into_iter().enumerate() {
        let mut hijo = Command::new(env!("CARGO_BIN_EXE_sircle")).args([
            "trabajador","--agente",agente.id(),"--ollama-url",&url,"--generacion-canal","canal-prueba",
        ]).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).kill_on_drop(true).spawn().unwrap();
        let mut entrada = hijo.stdin.take().unwrap();
        let mut salida = BufReader::new(hijo.stdout.take().unwrap());
        let Acuse::Inicio(saludo) = leer(&mut salida).await.unwrap() else { panic!("Se esperaba un saludo") };
        assert_eq!(saludo.protocolo,Some(VERSION_PROTOCOLO));
        assert_eq!(saludo.generacion.as_deref(),Some("canal-prueba"));
        let cabecera = Cabecera { operacion_id:format!("ensayo-{i}"),intento_id:"intento".into(),agente,
            caso:caso.into(),version:"v1".into(),
            fase:if agente == Agente::Evaluador { "entregado" } else { "inicial" }.into(),hablante:voz.into() };
        let peticion = if agente == Agente::Evaluador {
            serde_json::from_value::<Peticion>(json!({"tipo":"evaluar","datos":{
                "cabecera":cabecera,"contenido":{
                    "entrada":{"entrega":{"id":"entrega","intento_id":"intento","revision":1,"caso":"P01","version_caso":"v1","confirmada":true},
                        "rubrica":{"id":"r","version":"v1","sha256":"0".repeat(64),"nivel":"pregrado_avanzado",
                            "criterios":[{"id":"ejemplo","expectativa":"Revisar"}]},
                        "evidencias":[],"hipotesis":[]},
                    "aplicables":["ejemplo"],"fuentes_permitidas":{"ejemplo":[]},"posiciones":{}
                },
            }})).unwrap()
        } else {
            Peticion::Entrevistar(Solicitud { cabecera,contenido:Pregunta {
                texto:"Pregunta de ensayo".into(),candidatos:Vec::new(),memoria:Vec::new(),
            }})
        };
        escribir(&mut entrada,&peticion).await.unwrap();
        assert!(matches!(leer::<_,Acuse>(&mut salida).await.unwrap(),Acuse::Error { .. }));
        assert_eq!(posts.load(Ordering::SeqCst),i);
        let correlacion = Correlacion { ejecucion_id:"1".repeat(32),toma_id:"2".repeat(32),revision:1,
            agente,pid:saludo.pid,generacion:"canal-prueba".into(),orden_canal:1,
            inicio_limite_ms:ahora_ms()+30_000,digest:DIGEST_MODELO.into(),huella:huella_solicitud(&peticion).unwrap() };
        escribir(&mut entrada,&Peticion::Preparar { datos:correlacion.clone(),solicitud:Box::new(peticion) }).await.unwrap();
        let Acuse::Listo(reto) = leer(&mut salida).await.unwrap() else { panic!("Se esperaba el reto") };
        assert_eq!(posts.load(Ordering::SeqCst),i);
        let autorizar = Peticion::Autorizar(reto);
        escribir(&mut entrada,&autorizar).await.unwrap();
        let Acuse::FinAutorizado { datos,resultado } = leer(&mut salida).await.unwrap() else { panic!("Se esperaba el fin correlacionado") };
        assert_eq!(datos,correlacion);
        assert!(matches!((agente,*resultado),
            (Agente::Evaluador,Acuse::Evaluacion(_)) | (Agente::Lr | Agente::Nannu | Agente::DanSparks,Acuse::Entrevista(_))));
        assert_eq!(posts.load(Ordering::SeqCst),i+1);
        escribir(&mut entrada,&autorizar).await.unwrap();
        assert!(matches!(leer::<_,Acuse>(&mut salida).await.unwrap(),Acuse::Error { .. }));
        assert_eq!(posts.load(Ordering::SeqCst),i+1);
        hijo.kill().await.unwrap();
    }
    http.abort();
}

#[tokio::test]
async fn cancelar_antes_de_autorizar_cierra_el_reto_y_no_emite_post() {
    use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};

    use axum::{Json, Router, extract::State, routing::{get, post}};
    use sircle::agentes::{
        autorizacion_ipc::{Correlacion, VERSION_PROTOCOLO, huella_solicitud},
        supervisor::{escribir, leer},
    };
    use sircle::shared::trazas::ahora_ms;
    use tokio::{io::BufReader, net::TcpListener, process::Command};

    let posts = Arc::new(AtomicUsize::new(0));
    let motor = Router::new()
        .route("/api/tags", get(|| async { Json(json!({"models":[{"name":MODELO,"digest":DIGEST_MODELO}]})) }))
        .route("/api/chat", post(|State(posts): State<Arc<AtomicUsize>>, Json(_): Json<serde_json::Value>| async move {
            posts.fetch_add(1, Ordering::SeqCst);
            Json(json!({"model":MODELO,"done":true,"message":{"content":"{\"hecho_id\":\"lr-inicio\"}"}}))
        })).with_state(posts.clone());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let http = tokio::spawn(async move { axum::serve(listener, motor).await.unwrap() });
    let mut hijo = Command::new(env!("CARGO_BIN_EXE_sircle")).args([
        "trabajador", "--agente", "lr", "--ollama-url", url.as_str(), "--generacion-canal", "canal-prueba",
    ]).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).kill_on_drop(true).spawn().unwrap();
    let mut entrada = hijo.stdin.take().unwrap();
    let mut salida = BufReader::new(hijo.stdout.take().unwrap());
    let Acuse::Inicio(saludo) = leer(&mut salida).await.unwrap() else { panic!("Se esperaba saludo") };
    assert_eq!(saludo.protocolo, Some(VERSION_PROTOCOLO));

    let solicitud = Peticion::Entrevistar(Solicitud {
        cabecera: Cabecera { operacion_id:"t074-cancelacion-previa".into(), intento_id:"intento".into(), agente:Agente::Lr,
            caso:"P01".into(), version:"v1".into(), fase:"inicial".into(), hablante:"LR".into() },
        contenido: Pregunta { texto:"¿Cuándo empezó la disnea?".into(), candidatos:Vec::new(), memoria:Vec::new() },
    });
    let datos = Correlacion { ejecucion_id:"e".repeat(32), toma_id:"f".repeat(32), revision:1, agente:Agente::Lr,
        pid:saludo.pid, generacion:"canal-prueba".into(), orden_canal:1,
        inicio_limite_ms:ahora_ms()+30_000, digest:DIGEST_MODELO.into(), huella:huella_solicitud(&solicitud).unwrap() };
    escribir(&mut entrada,&Peticion::Preparar { datos:datos.clone(), solicitud:Box::new(solicitud) }).await.unwrap();
    let Acuse::Listo(reto) = leer(&mut salida).await.unwrap() else { panic!("Se esperaba reto") };
    assert_eq!(posts.load(Ordering::SeqCst),0);

    let reto_repetido = serde_json::from_value::<Peticion>(json!({"tipo":"autorizar","datos":reto})).unwrap();
    escribir(&mut entrada,&Peticion::Cancelar(serde_json::from_value(
        serde_json::to_value(&reto_repetido).unwrap()["datos"].clone(),
    ).unwrap())).await.unwrap();
    assert!(matches!(leer::<_,Acuse>(&mut salida).await.unwrap(), Acuse::SinEnvio(recibida) if recibida==datos));
    assert_eq!(posts.load(Ordering::SeqCst),0, "cancelar el reto debe cortar la llamada al motor");

    escribir(&mut entrada,&reto_repetido).await.unwrap();
    assert!(matches!(leer::<_,Acuse>(&mut salida).await.unwrap(), Acuse::Error { .. }));
    assert_eq!(posts.load(Ordering::SeqCst),0, "el reto cancelado no puede autorizarse después");
    escribir(&mut entrada,&Peticion::Probar { operacion_id:"t074-canal-liberado".into() }).await.unwrap();
    assert!(matches!(leer::<_,Acuse>(&mut salida).await.unwrap(), Acuse::Prueba { agente:Agente::Lr, .. }));
    hijo.kill().await.unwrap();
    http.abort();
}

#[tokio::test]
async fn reto_repetido_en_cola_no_solapa_dos_posts_del_trabajador() {
    use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
    use std::time::Duration;

    use axum::{Json, Router, extract::State, routing::{get, post}};
    use sircle::agentes::{
        autorizacion_ipc::{Correlacion, VERSION_PROTOCOLO, huella_solicitud},
        supervisor::{escribir, leer},
    };
    use sircle::shared::trazas::ahora_ms;
    use tokio::{io::BufReader, net::TcpListener, process::Command, sync::Notify, time::timeout};

    let posts = Arc::new(AtomicUsize::new(0));
    let activos = Arc::new(AtomicUsize::new(0));
    let maximos = Arc::new(AtomicUsize::new(0));
    let recibida = Arc::new(Notify::new());
    let liberar = Arc::new(Notify::new());
    let motor = Router::new()
        .route("/api/tags", get(|| async { Json(json!({"models":[{"name":MODELO,"digest":DIGEST_MODELO}]})) }))
        .route("/api/chat", post(|State((posts, activos, maximos, recibida, liberar)):
            State<(Arc<AtomicUsize>, Arc<AtomicUsize>, Arc<AtomicUsize>, Arc<Notify>, Arc<Notify>)>,
            Json(_): Json<serde_json::Value>| async move {
                posts.fetch_add(1, Ordering::SeqCst);
                let ahora = activos.fetch_add(1, Ordering::SeqCst) + 1;
                maximos.fetch_max(ahora, Ordering::SeqCst);
                recibida.notify_one();
                liberar.notified().await;
                activos.fetch_sub(1, Ordering::SeqCst);
                Json(json!({"model":MODELO,"done":true,"done_reason":"stop","message":{"content":"{\"hecho_id\":\"lr-inicio\"}"}}))
            })).with_state((posts.clone(), activos.clone(), maximos.clone(), recibida.clone(), liberar.clone()));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let http = tokio::spawn(async move { axum::serve(listener, motor).await.unwrap() });
    let mut hijo = Command::new(env!("CARGO_BIN_EXE_sircle")).args([
        "trabajador", "--agente", "lr", "--ollama-url", url.as_str(), "--generacion-canal", "canal-prueba",
    ]).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).kill_on_drop(true).spawn().unwrap();
    let mut entrada = hijo.stdin.take().unwrap();
    let mut salida = BufReader::new(hijo.stdout.take().unwrap());
    let Acuse::Inicio(saludo) = leer(&mut salida).await.unwrap() else { panic!("Se esperaba saludo") };
    assert_eq!(saludo.protocolo, Some(VERSION_PROTOCOLO));

    let solicitud = Peticion::Entrevistar(Solicitud {
        cabecera: Cabecera { operacion_id:"t072-reto-unico".into(), intento_id:"intento".into(), agente:Agente::Lr,
            caso:"P01".into(), version:"v1".into(), fase:"inicial".into(), hablante:"LR".into() },
        contenido: Pregunta { texto:"¿Cuándo empezó la disnea?".into(), candidatos:Vec::new(), memoria:Vec::new() },
    });
    let datos = Correlacion { ejecucion_id:"1".repeat(32), toma_id:"2".repeat(32), revision:1, agente:Agente::Lr,
        pid:saludo.pid, generacion:"canal-prueba".into(), orden_canal:1,
        inicio_limite_ms:ahora_ms()+30_000, digest:DIGEST_MODELO.into(), huella:huella_solicitud(&solicitud).unwrap() };
    escribir(&mut entrada,&Peticion::Preparar { datos:datos.clone(), solicitud:Box::new(solicitud) }).await.unwrap();
    let Acuse::Listo(reto) = leer(&mut salida).await.unwrap() else { panic!("Se esperaba reto") };
    let repetida = serde_json::from_value::<Peticion>(json!({"tipo":"autorizar","datos":&reto})).unwrap();
    escribir(&mut entrada,&Peticion::Autorizar(reto)).await.unwrap();
    timeout(Duration::from_secs(5), recibida.notified()).await.unwrap();
    assert_eq!(posts.load(Ordering::SeqCst), 1);
    assert_eq!(activos.load(Ordering::SeqCst), 1);

    escribir(&mut entrada,&repetida).await.unwrap();
    assert_eq!(posts.load(Ordering::SeqCst), 1, "el segundo reto queda en el pipe hasta que termine el POST autorizado");
    assert_eq!(maximos.load(Ordering::SeqCst), 1);
    liberar.notify_one();
    assert!(matches!(leer::<_,Acuse>(&mut salida).await.unwrap(), Acuse::FinAutorizado { datos: recibidos, .. } if recibidos==datos));
    assert!(matches!(leer::<_,Acuse>(&mut salida).await.unwrap(), Acuse::Error { .. }));
    assert_eq!(posts.load(Ordering::SeqCst), 1);
    assert_eq!(maximos.load(Ordering::SeqCst), 1, "el proceso nunca mantiene dos llamadas simultáneas");
    hijo.kill().await.unwrap();
    http.abort();
}

#[tokio::test]
async fn eof_antes_de_autorizar_no_emite_post_ni_reutiliza_reto() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use axum::{Json, Router, extract::State, routing::{get, post}};
    use sircle::agentes::{
        autorizacion_ipc::{Correlacion, VERSION_PROTOCOLO, huella_solicitud},
        supervisor::{escribir, leer},
    };
    use sircle::shared::trazas::ahora_ms;
    use tokio::{io::BufReader, net::TcpListener, process::Command, time::timeout};

    let posts = Arc::new(AtomicUsize::new(0));
    let motor = Router::new()
        .route("/api/tags", get(|| async { Json(json!({"models":[{"name":MODELO,"digest":DIGEST_MODELO}]})) }))
        .route("/api/chat", post(|State(posts): State<Arc<AtomicUsize>>, Json(_): Json<serde_json::Value>| async move {
            posts.fetch_add(1, Ordering::SeqCst);
            Json(json!({"model":MODELO,"done":true,"message":{"content":"{\"hecho_id\":\"lr-inicio\"}"}}))
        })).with_state(posts.clone());
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let http = tokio::spawn(async move { axum::serve(listener, motor).await.unwrap() });
    let spawn = || Command::new(env!("CARGO_BIN_EXE_sircle")).args([
        "trabajador", "--agente", "lr", "--ollama-url", url.as_str(), "--generacion-canal", "canal-prueba",
    ]).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).kill_on_drop(true).spawn().unwrap();

    let mut hijo = spawn();
    let mut entrada = hijo.stdin.take().unwrap();
    let mut salida = BufReader::new(hijo.stdout.take().unwrap());
    let Acuse::Inicio(saludo) = leer(&mut salida).await.unwrap() else { panic!("Se esperaba saludo") };
    assert_eq!(saludo.protocolo, Some(VERSION_PROTOCOLO));
    let peticion = Peticion::Entrevistar(Solicitud {
        cabecera: Cabecera { operacion_id:"t072-antes-de-autorizar".into(),intento_id:"intento".into(),agente:Agente::Lr,
            caso:"P01".into(),version:"v1".into(),fase:"inicial".into(),hablante:"LR".into() },
        contenido: Pregunta { texto:"¿Cuándo empezó la disnea?".into(),candidatos:Vec::new(),memoria:Vec::new() },
    });
    let correlacion = Correlacion { ejecucion_id:"c".repeat(32),toma_id:"d".repeat(32),revision:1,agente:Agente::Lr,
        pid:saludo.pid,generacion:"canal-prueba".into(),orden_canal:1,inicio_limite_ms:ahora_ms()+30_000,
        digest:DIGEST_MODELO.into(),huella:huella_solicitud(&peticion).unwrap() };
    escribir(&mut entrada,&Peticion::Preparar { datos:correlacion,solicitud:Box::new(peticion) }).await.unwrap();
    let Acuse::Listo(reto) = leer(&mut salida).await.unwrap() else { panic!("Se esperaba un reto") };
    let reintento = serde_json::to_value(Peticion::Autorizar(reto)).unwrap();
    hijo.kill().await.unwrap();
    assert!(timeout(Duration::from_secs(2),leer::<_,Acuse>(&mut salida)).await.unwrap().is_err(),
        "EOF antes de autorizar no debe convertirse en fin");
    drop(entrada);
    assert_eq!(posts.load(Ordering::SeqCst),0);

    let mut nuevo = spawn();
    let mut entrada_nueva = nuevo.stdin.take().unwrap();
    let mut salida_nueva = BufReader::new(nuevo.stdout.take().unwrap());
    let Acuse::Inicio(_) = leer(&mut salida_nueva).await.unwrap() else { panic!("Se esperaba un canal nuevo") };
    escribir(&mut entrada_nueva,&reintento).await.unwrap();
    assert!(matches!(leer::<_,Acuse>(&mut salida_nueva).await.unwrap(),Acuse::Error { .. }));
    assert_eq!(posts.load(Ordering::SeqCst),0,"el reto no sobrevive a EOF ni autoriza POST");
    nuevo.kill().await.unwrap();
    http.abort();
}

#[tokio::test]
async fn eof_tras_autorizar_no_publica_fin_y_el_reto_no_sobrevive_al_hijo() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use axum::{Json, Router, extract::State, routing::{get, post}};
    use sircle::agentes::{
        autorizacion_ipc::{Correlacion, VERSION_PROTOCOLO, huella_solicitud},
        supervisor::{escribir, leer},
    };
    use sircle::shared::trazas::ahora_ms;
    use tokio::{io::BufReader, net::TcpListener, process::Command, sync::Notify, time::timeout};

    let posts = Arc::new(AtomicUsize::new(0));
    let iniciada = Arc::new(Notify::new());
    let reanudar = Arc::new(Notify::new());
    let motor = Router::new()
        .route("/api/tags", get(|| async { Json(json!({"models":[{"name":MODELO,"digest":DIGEST_MODELO}]})) }))
        .route("/api/chat", post(|State((posts, iniciada, reanudar)): State<(Arc<AtomicUsize>, Arc<Notify>, Arc<Notify>)>,
            Json(_solicitud): Json<serde_json::Value>| async move {
                posts.fetch_add(1, Ordering::SeqCst);
                iniciada.notify_one();
                reanudar.notified().await;
                Json(json!({"model":MODELO,"done":true,"done_reason":"stop","message":{"content":"{\"hecho_id\":\"lr-inicio\"}"}}))
            })).with_state((posts.clone(), iniciada.clone(), reanudar.clone()));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let http = tokio::spawn(async move { axum::serve(listener, motor).await.unwrap() });

    let spawn = || Command::new(env!("CARGO_BIN_EXE_sircle")).args([
        "trabajador", "--agente", "lr", "--ollama-url", url.as_str(), "--generacion-canal", "canal-prueba",
    ]).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).kill_on_drop(true).spawn().unwrap();
    let mut hijo = spawn();
    let pid_anterior = hijo.id().unwrap();
    let mut entrada = hijo.stdin.take().unwrap();
    let mut salida = BufReader::new(hijo.stdout.take().unwrap());
    let Acuse::Inicio(saludo) = leer(&mut salida).await.unwrap() else { panic!("Se esperaba saludo") };
    assert_eq!(saludo.protocolo, Some(VERSION_PROTOCOLO));
    let peticion = Peticion::Entrevistar(Solicitud {
        cabecera: Cabecera { operacion_id:"t072-crash".into(),intento_id:"intento".into(),agente:Agente::Lr,
            caso:"P01".into(),version:"v1".into(),fase:"inicial".into(),hablante:"LR".into() },
        contenido: Pregunta { texto:"¿Cuándo empezó la disnea?".into(),candidatos:Vec::new(),memoria:Vec::new() },
    });
    let correlacion = Correlacion { ejecucion_id:"a".repeat(32),toma_id:"b".repeat(32),revision:1,agente:Agente::Lr,
        pid:saludo.pid,generacion:"canal-prueba".into(),orden_canal:1,inicio_limite_ms:ahora_ms()+30_000,
        digest:DIGEST_MODELO.into(),huella:huella_solicitud(&peticion).unwrap() };
    escribir(&mut entrada,&Peticion::Preparar { datos:correlacion,solicitud:Box::new(peticion) }).await.unwrap();
    let Acuse::Listo(reto) = leer(&mut salida).await.unwrap() else { panic!("Se esperaba un reto") };
    let reintento = serde_json::to_value(Peticion::Autorizar(reto)).unwrap();
    escribir(&mut entrada,&reintento).await.unwrap();
    timeout(Duration::from_secs(5),iniciada.notified()).await.unwrap();
    assert_eq!(posts.load(Ordering::SeqCst),1);

    hijo.kill().await.unwrap();
    assert!(timeout(Duration::from_secs(2),leer::<_,Acuse>(&mut salida)).await.unwrap().is_err(),
        "EOF tras autorizar no es un Acuse::Fin");
    drop(entrada);
    reanudar.notify_one();

    let mut reiniciado = spawn();
    let mut entrada_reiniciada = reiniciado.stdin.take().unwrap();
    let mut salida_reiniciada = BufReader::new(reiniciado.stdout.take().unwrap());
    let Acuse::Inicio(nuevo) = leer(&mut salida_reiniciada).await.unwrap() else { panic!("Se esperaba saludo nuevo") };
    assert_ne!(nuevo.pid, pid_anterior);
    escribir(&mut entrada_reiniciada,&reintento).await.unwrap();
    assert!(matches!(leer::<_,Acuse>(&mut salida_reiniciada).await.unwrap(),Acuse::Error { .. }));
    assert_eq!(posts.load(Ordering::SeqCst),1,"un reto del hijo anterior no inicia otro POST");
    reiniciado.kill().await.unwrap();
    http.abort();
}

#[tokio::test]
async fn inicia_cuatro_canales_y_cada_uno_responde_con_su_identidad() {
    let destino = "http://127.0.0.1:11434";
    let supervisor = Supervisor::iniciar(Path::new(env!("CARGO_BIN_EXE_sircle")), destino).await.unwrap();
    let inventario = supervisor.inventario().await;
    assert_eq!(inventario.len(), 4);
    assert_eq!(inventario.iter().map(|ficha| ficha.pid).collect::<HashSet<_>>().len(), 4);
    assert_eq!(inventario.iter().map(|ficha| &ficha.canal).collect::<HashSet<_>>().len(), 4);
    assert_eq!(inventario.iter().map(|ficha| ficha.agente).collect::<HashSet<_>>().len(), 4);
    let mut comprobaciones = Vec::new();
    for ficha in &inventario {
        assert_eq!(ficha.modelo, MODELO);
        assert_eq!(ficha.digest, DIGEST_MODELO);
        assert_eq!(ficha.ollama, destino);
        assert_ne!(ficha.pid, std::process::id());
        let operacion = format!("t040-prueba-{}", ficha.agente.id());
        let acuse = supervisor.enviar(ficha.agente, Peticion::Probar { operacion_id: operacion.clone() }).await.unwrap();
        let Acuse::Prueba { agente, pid, operacion_id } = acuse else { panic!("Acuse inesperado: {acuse:?}") };
        assert_eq!((agente, pid, operacion_id.as_str()), (ficha.agente, ficha.pid, operacion.as_str()));
        comprobaciones.push(json!({ "agente": agente, "pid": pid, "operacion_id": operacion_id }));
    }
    let cruce = Solicitud {
        cabecera: Cabecera { operacion_id: "t040-cruce".into(), intento_id: "prueba-t040".into(), agente: Agente::Lr,
            caso: "P01".into(), version: "ensayo".into(), fase: "inicial".into(), hablante: "LR".into() },
        contenido: Pregunta { texto: "Mensaje de prueba".into(), candidatos: Vec::new(), memoria: vec![] },
    };
    let acuse = supervisor.enviar(Agente::Nannu, Peticion::Entrevistar(cruce)).await.unwrap();
    assert!(matches!(acuse, Acuse::Error { ref mensaje } if mensaje == "El canal no corresponde a la entrevista"));
    assert_eq!(supervisor.inventario().await, inventario);
    supervisor.apagar().await;
    assert!(supervisor.inventario().await.is_empty());
    println!("EVIDENCIA {}", json!({
        "inventario": inventario, "pruebas_de_enrutamiento": comprobaciones,
        "canal_equivocado": acuse, "trabajadores_tras_cierre": 0,
    }));
}
#[test]
fn el_reto_ipc_es_unico_y_cierra_ante_toda_divergencia() {
    use serde_json::json;
    use sircle::agentes::{
        autorizacion_ipc::{CanalAutorizado, Correlacion, Reto, huella_solicitud},
        mensajes::{Agente, Cabecera},
    };
    use sircle::modules::entrevista::ollama::DIGEST_MODELO;

    for agente in [Agente::Lr,Agente::Nannu,Agente::DanSparks,Agente::Evaluador] {
        let cabecera = Cabecera { operacion_id:"op".into(),intento_id:"intento".into(),agente,
            caso:"P01".into(),version:"v1".into(),fase:"inicial".into(),hablante:"ensayo".into() };
        let solicitud = json!({"cabecera":cabecera,"pregunta":"Texto mínimo de prueba"});
        let original = Correlacion { ejecucion_id:"a".repeat(32),toma_id:"b".repeat(32),revision:2,agente,
            pid:1,generacion:"canal-1".into(),orden_canal:1,inicio_limite_ms:1000,digest:DIGEST_MODELO.into(),
            huella:huella_solicitud(&solicitud).unwrap() };
        for (ruta, dato) in [
            ("/reto",json!("copiado")),
            ("/datos/ejecucion_id",json!("c".repeat(32))),
            ("/datos/toma_id",json!("d".repeat(32))),
            ("/datos/revision",json!(3)),
            ("/datos/pid",json!(2)),
            ("/datos/generacion",json!("otro-canal")),
            ("/datos/orden_canal",json!(2)),
            ("/datos/inicio_limite_ms",json!(1001)),
            ("/datos/digest",json!("digest-diferente")),
            ("/datos/huella",json!("huella-diferente")),
        ] {
            let mut canal = CanalAutorizado::nuevo(agente,1,"canal-1".into());
            let reto = canal.preparar(original.clone(),&cabecera,&solicitud,500).unwrap();
            let legitimo = serde_json::to_value(reto).unwrap();
            let mut ajeno = legitimo.clone();
            *ajeno.pointer_mut(ruta).unwrap()=dato;
            assert!(canal.autorizar(serde_json::from_value(ajeno).unwrap(),500).is_err());
            assert!(canal.autorizar(serde_json::from_value(legitimo).unwrap(),500).is_err());
        }
        let destinatario_ajeno = if agente == Agente::Lr { Agente::Nannu } else { Agente::Lr };
        let mut canal = CanalAutorizado::nuevo(agente,1,"canal-1".into());
        let reto = canal.preparar(original.clone(),&cabecera,&solicitud,500).unwrap();
        let mut dirigido_a_otro = serde_json::to_value(&reto).unwrap();
        dirigido_a_otro["datos"]["agente"] = serde_json::to_value(destinatario_ajeno).unwrap();
        assert!(canal.autorizar(serde_json::from_value(dirigido_a_otro).unwrap(),500).is_err());
        assert!(canal.autorizar(reto,500).is_err(), "un reto divergente consume y cierra el intento");

        let mut canal = CanalAutorizado::nuevo(agente,1,"canal-1".into());
        let reto = canal.preparar(original.clone(),&cabecera,&solicitud,500).unwrap();
        let copia: Reto = serde_json::from_value(serde_json::to_value(&reto).unwrap()).unwrap();
        assert!(canal.autorizar(reto,1000).is_ok());
        assert!(canal.autorizar(copia,1000).is_err());
        assert!(canal.preparar(original.clone(),&cabecera,&solicitud,500).is_err());
        let mut reiniciado = CanalAutorizado::nuevo(agente,1,"canal-2".into());
        assert!(reiniciado.preparar(original.clone(),&cabecera,&solicitud,500).is_err());
        let mut nuevo = CanalAutorizado::nuevo(agente,1,"canal-1".into());
        let reto = nuevo.preparar(original,&cabecera,&solicitud,500).unwrap();
        assert!(nuevo.autorizar(reto,1001).is_err());
    }
}
