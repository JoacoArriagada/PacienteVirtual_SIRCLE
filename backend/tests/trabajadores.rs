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
