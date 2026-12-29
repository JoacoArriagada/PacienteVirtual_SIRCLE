mod fixtures;

use axum::http::StatusCode;
use serde_json::{Value,json};
use sircle::{app::{estado::Estado,router::router},modules::{entrevista::catalogo,evaluacion::rubricas},sqlite};

const V1:&str=include_str!("../src/modules/entrevista/catalogo/intenciones.json");
const REVISIONES:&str=include_str!("../src/modules/entrevista/catalogo/revisiones.json");
const V2:&str="entrevista-ensayo-prueba-reversion-v2";
const PREGUNTA:&str="¿Cuándo empezó la disnea?";
const VARIANTE_NUEVA_V2:&str="¿En qué momento notaste por primera vez que te faltaba el aire?";

#[tokio::test]
async fn cambiar_y_revertir_el_catalogo_solo_afecta_altas_nuevas() {
    let mut servidor=fixtures::Servidor::nuevo();
    let mut db=sqlite::abrir_existente(&servidor.db).unwrap();
    let rubrica=fixtures::versiones_rubrica::cargar(&mut db,fixtures::versiones_rubrica::V1);
    rubricas::habilitar_ensayo(&db,rubrica.id).unwrap();
    for identidad in ["estudiante-sin-asignacion","estudiante-version-c","estudiante-version-d"] {
        db.execute("INSERT OR IGNORE INTO identidades(id,rol) VALUES(?1,'estudiante')",[identidad]).unwrap();
        db.execute("INSERT INTO asignaciones VALUES('lr-ensayo',?1,'docente-demo')",[identidad]).unwrap();
    }
    let elegir=|version| router(Estado::con_base(servidor.db.clone()).unwrap().con_version_catalogo_ensayo(version).unwrap());
    servidor.app=elegir(catalogo::VERSION_ENSAYO);
    let (cookie_entregado,intento_entregado)=abrir(&servidor,"estudiante-lr").await;
    let (cookie_abierto,intento_abierto)=abrir(&servidor,"estudiante-sin-asignacion").await;
    let turno=preguntar(&servidor,&cookie_entregado,&intento_entregado,StatusCode::CREATED).await;
    let entrega=servidor.peticion("POST",&format!("/api/intentos/{intento_entregado}/entrega"),Some(&cookie_entregado),Some("entrega-original"),
        Some(json!({"revision_esperada":turno["revision"]}))).await;
    assert_eq!(entrega.estado,StatusCode::CREATED);
    let (docente,_)=servidor.entrar("docente-demo").await;
    let ruta_traza=format!("/api/intentos/{intento_entregado}/turnos/{}/traza",turno["turno_id"].as_str().unwrap());
    let original=servidor.consultar("GET",&ruta_traza,Some(&docente),None).await;
    assert_eq!(original.estado,StatusCode::OK);
    assert_eq!(original.cuerpo["catalogo"]["version"], catalogo::VERSION_ENSAYO);
    assert_eq!(original.cuerpo["catalogo"]["huella"], huella(&db, &intento_entregado));
    assert_eq!(original.cuerpo["catalogo"]["intencion_id"], "inicio-disnea");
    assert_eq!(version_catalogo(&db,&intento_entregado),catalogo::VERSION_ENSAYO);
    assert_eq!(servidor.consultar("GET", &ruta_traza, Some(&cookie_entregado), None).await.estado,
        StatusCode::FORBIDDEN);
    let estado_original=datos_congelados(&db,&intento_entregado);
    let huella_v1=huella(&db,&intento_entregado);
    assert_ne!(V2,catalogo::VERSION_ENSAYO);
    assert!(!V1.contains(VARIANTE_NUEVA_V2),"La paráfrasis vive solo en el V2 temporal de la fixture.");
    let mut v2:Value=serde_json::from_str(V1).unwrap();
    v2["version"]=json!(V2);
    let regla_inicio=v2["reglas"].as_array_mut().unwrap().iter_mut()
        .find(|regla|regla["caso"]=="P01" && regla["hecho"]=="lr-inicio").unwrap();
    regla_inicio["variantes"].as_array_mut().unwrap().retain(|variante|variante!=PREGUNTA);
    assert!(!regla_inicio["variantes"].as_array().unwrap().iter().any(|variante|variante==VARIANTE_NUEVA_V2));
    regla_inicio["variantes"].as_array_mut().unwrap().push(json!(VARIANTE_NUEVA_V2));
    let tx=db.transaction().unwrap();
    catalogo::preparar_definicion(&tx,&v2.to_string(),REVISIONES).unwrap();
    tx.commit().unwrap();

    servidor.app=elegir(V2);
    let (cookie_c,intento_c)=abrir(&servidor,"estudiante-version-c").await;
    preguntar(&servidor,&cookie_c,&intento_c,StatusCode::SERVICE_UNAVAILABLE).await;
    let v2_nueva=preguntar_con_clave(&servidor,&cookie_c,&intento_c,"t140-variante-nueva-v2",
        VARIANTE_NUEVA_V2,StatusCode::CREATED).await;
    assert!(v2_nueva.cuerpo["respuesta"].as_str().unwrap().contains("hace dos días"));
    assert!(v2_nueva.cuerpo["operacion_id"].as_str().is_some_and(|id|!id.is_empty()));
    assert_eq!(version_catalogo(&db,&intento_c),V2);
    let traza_v2_nueva=servidor.consultar("GET",
        &format!("/api/intentos/{intento_c}/turnos/{}/traza",v2_nueva.cuerpo["turno_id"].as_str().unwrap()),
        Some(&docente),None).await;
    assert_eq!(traza_v2_nueva.estado,StatusCode::OK);
    assert_eq!(traza_v2_nueva.cuerpo["catalogo"]["version"],V2);
    assert_eq!(traza_v2_nueva.cuerpo["catalogo"]["huella"],huella(&db,&intento_c));
    assert_eq!(traza_v2_nueva.cuerpo["catalogo"]["intencion_id"],"inicio-disnea");

    let intento_v1_abierto_nueva=preguntar_con_clave(&servidor,&cookie_abierto,&intento_abierto,
        "t140-variante-v2-no-se-filtra",VARIANTE_NUEVA_V2,StatusCode::SERVICE_UNAVAILABLE).await;
    let historico=preguntar(&servidor,&cookie_abierto,&intento_abierto,StatusCode::CREATED).await;
    assert_eq!(historico["respuesta"],turno["respuesta"]);
    assert_eq!(version_catalogo(&db,&intento_abierto),catalogo::VERSION_ENSAYO);
    let estado_intento_abierto=estado_intento(&db,&intento_abierto);
    let traza_v1_abierto=servidor.consultar("GET",
        &format!("/api/intentos/{intento_abierto}/turnos/{}/traza",historico["turno_id"].as_str().unwrap()),
        Some(&docente),None).await;
    assert_eq!(traza_v1_abierto.estado,StatusCode::OK);
    assert_eq!(traza_v1_abierto.cuerpo["catalogo"]["version"],catalogo::VERSION_ENSAYO);

    servidor.app=elegir(catalogo::VERSION_ENSAYO);
    let (cookie_d,intento_d)=abrir(&servidor,"estudiante-version-d").await;
    let restaurado=preguntar_con_clave(&servidor,&cookie_d,&intento_d,"t140-pregunta-restaurada-v1",
        PREGUNTA,StatusCode::CREATED).await;
    assert_eq!(restaurado.cuerpo["respuesta"],turno["respuesta"]);
    let variante_revertida=preguntar_con_clave(&servidor,&cookie_d,&intento_d,"t140-variante-sintetica-tras-reversion",
        VARIANTE_NUEVA_V2,StatusCode::SERVICE_UNAVAILABLE).await;
    assert_eq!(version_catalogo(&db,&intento_d),catalogo::VERSION_ENSAYO);
    preguntar_con_clave(&servidor,&cookie_c,&intento_c,"t140-v2-persiste-tras-reversion",
        PREGUNTA,StatusCode::SERVICE_UNAVAILABLE).await;
    assert_eq!(datos_congelados(&db,&intento_entregado),estado_original);
    assert_eq!(servidor.consultar("GET",&ruta_traza,Some(&docente),None).await.cuerpo,original.cuerpo);
    assert_eq!(version_catalogo(&db,&intento_entregado),catalogo::VERSION_ENSAYO);
    assert_eq!(huella(&db,&intento_entregado),huella_v1);
    assert_eq!(servidor.consultar("GET",
        &format!("/api/intentos/{intento_abierto}/turnos/{}/traza",historico["turno_id"].as_str().unwrap()),
        Some(&docente),None).await.cuerpo,traza_v1_abierto.cuerpo);
    assert_eq!(estado_intento(&db,&intento_abierto),estado_intento_abierto);
    assert_ne!(huella(&db,&intento_c),huella(&db,&intento_d));
    assert_eq!(huella(&db,&intento_abierto),huella(&db,&intento_d));
    println!("T140_VARIANTE_SINTETICA {}",json!({
        "alta_v2":{"version":version_catalogo(&db,&intento_c),"http_nueva":201,
            "operacion_id_nueva":v2_nueva.cuerpo["operacion_id"],
            "variante_sintetica":VARIANTE_NUEVA_V2,"hecho_id":traza_v2_nueva.cuerpo["hecho"]["id"],
            "catalogo":traza_v2_nueva.cuerpo["catalogo"]},
        "v1_abierto":{"variante_nueva_http":intento_v1_abierto_nueva.estado.as_u16(),
            "variante_v1_http":StatusCode::CREATED.as_u16(),"version":version_catalogo(&db,&intento_abierto)},
        "reversion_v1":{"alta_variante_v1_http":restaurado.estado.as_u16(),
            "alta_variante_nueva_v2_http":variante_revertida.estado.as_u16(),"version":version_catalogo(&db,&intento_d)},
        "entrega_y_traza_previas":"intactas",
        "referencia_opaca":"V03"
    }));
}

async fn abrir(servidor:&fixtures::Servidor,identidad:&str)->(String,String) {
    let (cookie,_)=servidor.entrar(identidad).await;
    let alta=fixtures::intento_lr::alta(servidor,&cookie).await;
    assert_eq!(alta.estado,StatusCode::CREATED);
    let id=alta.cuerpo["intento_id"].as_str().unwrap().to_owned();
    fixtures::intento_lr::resolver_pre(servidor,&id);
    (cookie,id)
}

async fn preguntar(servidor:&fixtures::Servidor,cookie:&str,id:&str,esperado:StatusCode)->Value {
    preguntar_con_clave(servidor,cookie,id,"consulta-reversion",PREGUNTA,esperado).await.cuerpo
}

async fn preguntar_con_clave(servidor:&fixtures::Servidor,cookie:&str,id:&str,clave:&str,texto:&str,esperado:StatusCode)->fixtures::Respuesta {
    let r=servidor.peticion("POST",&format!("/api/intentos/{id}/turnos"),Some(cookie),Some(clave),
        Some(json!({"texto":texto}))).await;
    assert_eq!(r.estado,esperado,"{:?}",r.cuerpo);
    r
}

fn version_catalogo(db:&rusqlite::Connection,id:&str)->String {
    db.query_row("SELECT catalogo_version FROM catalogo_intento WHERE intento_id=?1",[id],|r|r.get(0)).unwrap()
}

fn datos_congelados(db:&rusqlite::Connection,id:&str)->Value {
    db.query_row("SELECT e.id,e.revision,e.caso,e.version_caso,e.version_rubrica,e.rubrica_sha256,e.instantanea,
        i.estado,i.revision FROM entregas e JOIN intentos i ON i.id=e.intento_id WHERE e.intento_id=?1",[id],|r| {
        let entrega_id:String=r.get(0)?;
        let revision_entrega:i64=r.get(1)?;
        let caso:String=r.get(2)?;
        let version_caso:String=r.get(3)?;
        let version_rubrica:String=r.get(4)?;
        let sha_rubrica:String=r.get(5)?;
        let instantanea:String=r.get(6)?;
        let estado:String=r.get(7)?;
        let revision_intento:i64=r.get(8)?;
        Ok(json!({"entrega_id":entrega_id,"revision_entrega":revision_entrega,"caso":caso,
            "version_caso":version_caso,"version_rubrica":version_rubrica,"sha_rubrica":sha_rubrica,
            "instantanea":instantanea,"estado_intento":estado,"revision_intento":revision_intento}))
    }).unwrap()
}

fn estado_intento(db:&rusqlite::Connection,id:&str)->Value {
    db.query_row("SELECT estado,revision FROM intentos WHERE id=?1",[id],|r| {
        let estado:String=r.get(0)?;
        let revision:i64=r.get(1)?;
        Ok(json!({"estado":estado,"revision":revision}))
    }).unwrap()
}

fn huella(db:&rusqlite::Connection,id:&str)->String {
    db.query_row("SELECT c.huella FROM catalogo_intento i JOIN catalogos c ON c.version=i.catalogo_version WHERE i.intento_id=?1",
        [id],|r|r.get(0)).unwrap()
}
