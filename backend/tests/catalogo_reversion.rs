mod fixtures;

use axum::http::StatusCode;
use serde_json::{Value,json};
use sircle::{app::{estado::Estado,router::router},modules::{entrevista::catalogo,evaluacion::rubricas},sqlite};

const V1:&str=include_str!("../src/modules/entrevista/catalogo/intenciones.json");
const REVISIONES:&str=include_str!("../src/modules/entrevista/catalogo/revisiones.json");
const V2:&str="entrevista-ensayo-prueba-reversion-v2";
const PREGUNTA:&str="¿Cuándo empezó la disnea?";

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
    assert_eq!(servidor.consultar("GET", &ruta_traza, Some(&cookie_entregado), None).await.estado,
        StatusCode::FORBIDDEN);
    let estado_original=datos_congelados(&db,&intento_entregado);
    let mut v2:Value=serde_json::from_str(V1).unwrap();
    v2["version"]=json!(V2);
    v2["reglas"][0]["variantes"].as_array_mut().unwrap().retain(|variante|variante!=PREGUNTA);
    let tx=db.transaction().unwrap();
    catalogo::preparar_definicion(&tx,&v2.to_string(),REVISIONES).unwrap();
    tx.commit().unwrap();

    servidor.app=elegir(V2);
    let (cookie_c,intento_c)=abrir(&servidor,"estudiante-version-c").await;
    preguntar(&servidor,&cookie_c,&intento_c,StatusCode::SERVICE_UNAVAILABLE).await;
    let historico=preguntar(&servidor,&cookie_abierto,&intento_abierto,StatusCode::CREATED).await;
    assert_eq!(historico["respuesta"],turno["respuesta"]);

    servidor.app=elegir(catalogo::VERSION_ENSAYO);
    let (cookie_d,intento_d)=abrir(&servidor,"estudiante-version-d").await;
    let restaurado=preguntar(&servidor,&cookie_d,&intento_d,StatusCode::CREATED).await;
    assert_eq!(restaurado["respuesta"],turno["respuesta"]);
    preguntar(&servidor,&cookie_c,&intento_c,StatusCode::SERVICE_UNAVAILABLE).await;
    assert_eq!(datos_congelados(&db,&intento_entregado),estado_original);
    assert_eq!(servidor.consultar("GET",&ruta_traza,Some(&docente),None).await.cuerpo,original.cuerpo);
    assert_ne!(huella(&db,&intento_c),huella(&db,&intento_d));
    assert_eq!(huella(&db,&intento_abierto),huella(&db,&intento_d));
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
    let r=servidor.peticion("POST",&format!("/api/intentos/{id}/turnos"),Some(cookie),Some("consulta-reversion"),
        Some(json!({"texto":PREGUNTA}))).await;
    assert_eq!(r.estado,esperado,"{:?}",r.cuerpo);
    r.cuerpo
}

fn datos_congelados(db:&rusqlite::Connection,id:&str)->(String,String) {
    db.query_row("SELECT instantanea,rubrica_sha256 FROM entregas WHERE intento_id=?1",[id],|r|Ok((r.get(0)?,r.get(1)?))).unwrap()
}

fn huella(db:&rusqlite::Connection,id:&str)->String {
    db.query_row("SELECT c.huella FROM catalogo_intento i JOIN catalogos c ON c.version=i.catalogo_version WHERE i.intento_id=?1",
        [id],|r|r.get(0)).unwrap()
}
