use std::{io::Read,path::Path,time::Duration};

use anyhow::{Context,Result,ensure};
use serde::Deserialize;
use sha2::{Digest,Sha256};

use crate::{agentes::mensajes::Agente,modules::entrevista::ollama::DIGEST_MODELO,
    shared::presupuesto::{self,Clase,ErrorPresupuesto,PLANTILLA_GGUF_QWEN35_SHA256,Presupuesto}};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Archivo {
    digest: String,
    plantilla_gguf_sha256: String,
    entorno: String,
    presupuesto_mib: u64,
    vigente_hasta_ms: u64,
    evidencia_sha256: String,
    control: ControlArchivo,
}

#[derive(Deserialize)]
#[serde(tag="modo",rename_all="snake_case",deny_unknown_fields)]
enum ControlArchivo {
    Ordinario { entrevista_corta:ClaseMedida,entrevista_completa:ClaseMedida,evaluacion:ClaseMedida },
    Ensayo { agente:Agente,intento_id:String,huella_contenido:String,ventana_efectiva:u32,margen:u32,plazo_ms:u64 },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ClaseMedida {
    ventana_efectiva: u32,
    margen: u32,
    frio_ms: Vec<u64>,
    residente_ms: Vec<u64>,
    incertidumbre_ms: u64,
}

pub(crate) struct Regimen {
    pub(crate) generacion: u64,
    vence_ms: u64,
    entrevista: Limites,
    evaluacion: Limites,
}

struct Limites { ventana: u32, margen: u32, coste: Duration }

pub(crate) struct Ensayo {
    pub(crate) generacion: u64,
    pub(crate) agente: Agente,
    pub(crate) intento_id: String,
    pub(crate) huella: String,
    vence_ms: u64,
    limites: Limites,
}

pub(crate) enum Configuracion { Ordinaria(Regimen), Ensayo(Ensayo) }

impl Configuracion {
    pub(crate) fn leer(
        ruta:&Path,huella:&str,entorno:&str,presupuesto_mib:u64,generacion:u64,ahora_ms:u64,
    ) -> Result<Self> {
        ensure!(ruta.is_file(),"Se requiere un archivo de calibración local.");
        let mut bytes=Vec::new();
        std::fs::File::open(ruta)?.take(32_769).read_to_end(&mut bytes)?;
        ensure!(!bytes.is_empty() && bytes.len()<=32_768 && huella==format!("{:x}",Sha256::digest(&bytes)),
            "Archivo de calibración fuera de límite o con huella distinta.");
        let archivo:Archivo=serde_json::from_slice(&bytes)?;
        ensure!(archivo.digest==DIGEST_MODELO && archivo.plantilla_gguf_sha256==PLANTILLA_GGUF_QWEN35_SHA256
            && !entorno.is_empty() && archivo.entorno==entorno && archivo.presupuesto_mib==presupuesto_mib
            && archivo.vigente_hasta_ms>ahora_ms && archivo.evidencia_sha256.len()==64
            && archivo.evidencia_sha256.bytes().all(|b| b.is_ascii_hexdigit()),
            "La calibración no corresponde al perfil vigente o carece de referencia de evidencia.");
        let vence_ms=archivo.vigente_hasta_ms;
        match archivo.control {
            ControlArchivo::Ordinario { entrevista_corta,entrevista_completa,evaluacion } => {
                let corta=validar(entrevista_corta,Clase::Entrevista)?;
                let completa=validar(entrevista_completa,Clase::Entrevista)?;
                Ok(Self::Ordinaria(Regimen { generacion,vence_ms,
                    entrevista:Limites { ventana:corta.ventana.min(completa.ventana),margen:corta.margen.max(completa.margen),
                        coste:corta.coste.max(completa.coste) },evaluacion:validar(evaluacion,Clase::Evaluacion)? }))
            }
            ControlArchivo::Ensayo { agente,intento_id,huella_contenido,ventana_efectiva,margen,plazo_ms } => {
                let limite=if agente==Agente::Evaluador {240_000} else {40_000};
                ensure!(crate::shared::operaciones::id_opaco_valido(&intento_id) && (1..limite).contains(&plazo_ms)
                    && huella_contenido.len()==64 && huella_contenido.bytes().all(|b|b.is_ascii_hexdigit()) && margen>0
                    && presupuesto::comprobar(clase(agente),Some(ventana_efectiva),margen,Some(100)).is_ok(),
                    "El ensayo debe limitarse a un intento, un vector y una ventana acreditada.");
                Ok(Self::Ensayo(Ensayo { generacion,agente,intento_id,huella:huella_contenido,vence_ms,
                    limites:Limites { ventana:ventana_efectiva,margen,coste:Duration::from_millis(plazo_ms) } }))
            }
        }
    }
}

impl Regimen {
    pub(crate) fn vigente(&self,ahora_ms:u64) -> bool { ahora_ms<self.vence_ms }

    fn clase(&self,agente:Agente) -> (Clase,&Limites) {
        if agente==Agente::Evaluador { (Clase::Evaluacion,&self.evaluacion) }
        else { (Clase::Entrevista,&self.entrevista) }
    }

    pub(crate) fn coste(&self,agente:Agente) -> Duration { self.clase(agente).1.coste }

    pub(crate) fn presupuesto(&self,agente:Agente,pedido:&serde_json::Value) -> Result<Presupuesto,ErrorPresupuesto> {
        let (clase,medida)=self.clase(agente);
        acotar(clase,medida,pedido)
    }
}

impl Ensayo {
    pub(crate) fn vigente(&self,ahora_ms:u64) -> bool { ahora_ms<self.vence_ms }
    pub(crate) fn plazo(&self) -> Duration { self.limites.coste }
    pub(crate) fn presupuesto(&self,pedido:&serde_json::Value) -> Result<Presupuesto,ErrorPresupuesto> {
        acotar(clase(self.agente),&self.limites,pedido)
    }
}

fn clase(agente:Agente) -> Clase {
    if agente==Agente::Evaluador { Clase::Evaluacion } else { Clase::Entrevista }
}

fn acotar(clase:Clase,medida:&Limites,pedido:&serde_json::Value) -> Result<Presupuesto,ErrorPresupuesto> {
        let incompatibilidad=ErrorPresupuesto::CalibracionIncompatible;
        let Some(mensajes)=pedido["messages"].as_array() else { return Err(incompatibilidad) };
        let [sistema,usuario]=mensajes.as_slice() else { return Err(incompatibilidad) };
        if pedido["think"].as_bool()!=Some(false) || pedido.get("tools").is_some()
            || pedido["truncate"].as_bool()!=Some(false) || pedido["shift"].as_bool()!=Some(false)
            || pedido.get("_debug_render_only").is_some()
            || pedido["model"].as_str()!=Some(crate::modules::entrevista::ollama::MODELO)
            || sistema.as_object().map_or(0,|m|m.len())!=2 || usuario.as_object().map_or(0,|m|m.len())!=2 {
            return Err(incompatibilidad);
        }
        let mensajes=[(&sistema["role"],&sistema["content"]),(&usuario["role"],&usuario["content"])];
        let [Some(sistema),Some(usuario)]=mensajes.map(|(rol,texto)| rol.as_str().zip(texto.as_str()))
            else { return Err(incompatibilidad) };
        let cota=presupuesto::cota_para_plantilla_qwen35(PLANTILLA_GGUF_QWEN35_SHA256,&[sistema,usuario])?;
        presupuesto::comprobar(clase,Some(medida.ventana),medida.margen,Some(cota))
}

fn validar(medida:ClaseMedida,clase:Clase) -> Result<Limites> {
    ensure!([&medida.frio_ms,&medida.residente_ms].iter().all(|serie|(10..=64).contains(&serie.len()) && serie.iter().all(|&ms|ms>0)),
        "Cada banda necesita al menos diez servicios completos por régimen térmico de carga del modelo.");
    let ms=medida.frio_ms.iter().chain(&medida.residente_ms).max().copied().and_then(|ms|ms.checked_add(medida.incertidumbre_ms))
        .context("No se puede acotar el servicio de esta clase.")?;
    let plazo_ms = if clase == Clase::Evaluacion { 240_000 } else { 40_000 };
    ensure!(ms < plazo_ms, "El coste medido no deja margen para el plazo de la clase.");
    ensure!(medida.margen>0 && presupuesto::comprobar(clase,Some(medida.ventana_efectiva),medida.margen,Some(100)).is_ok(),
        "Ventana o margen incompatible con la clase.");
    Ok(Limites { ventana:medida.ventana_efectiva,margen:medida.margen,coste:Duration::from_millis(ms) })
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;

    #[test]
    fn el_regimen_exige_huella_entorno_vigencia_y_muestras_por_banda() {
        let carpeta=tempfile::tempdir().unwrap();
        let ruta=carpeta.path().join("fixture.json");
        let banda=|ventana,ms| json!({"ventana_efectiva":ventana,"margen":24,"frio_ms":vec![ms;10],
            "residente_ms":vec![ms;10],"incertidumbre_ms":25});
        let mut descriptor=json!({"digest":DIGEST_MODELO,"plantilla_gguf_sha256":PLANTILLA_GGUF_QWEN35_SHA256,
            "entorno":"fixture:red:pausado","presupuesto_mib":8192,"vigente_hasta_ms":2000,"evidencia_sha256":"a".repeat(64),
            "control":{"modo":"ordinario","entrevista_corta":banda(2048,1000),"entrevista_completa":banda(2048,2000),
                "evaluacion":banda(4096,5000)}});
        let escribir=|datos:&serde_json::Value| {
            let datos=serde_json::to_vec(datos).unwrap();
            std::fs::write(&ruta,&datos).unwrap();
            format!("{:x}",Sha256::digest(datos))
        };
        let sha=escribir(&descriptor);
        assert!(Configuracion::leer(&ruta,"otro","fixture:red:pausado",8192,1,1000).is_err());
        assert!(Configuracion::leer(&ruta,&sha,"fixture:bateria:pausado",8192,1,1000).is_err());
        assert!(Configuracion::leer(&ruta,&sha,"fixture:red:pausado",8192,1,2000).is_err());
        let Configuracion::Ordinaria(regimen)=Configuracion::leer(&ruta,&sha,"fixture:red:pausado",8192,1,1000).unwrap()
            else { panic!("Se esperaba el régimen ordinario") };
        assert_eq!(regimen.coste(Agente::Lr),Duration::from_millis(2025));
        assert_eq!(regimen.coste(Agente::Evaluador),Duration::from_millis(5025));
        let pedido=json!({"model":crate::modules::entrevista::ollama::MODELO,"think":false,"truncate":false,"shift":false,"messages":[
            {"role":"system","content":"ensayo sintético"},{"role":"user","content":"¿Cómo responde?"}]});
        assert!(regimen.presupuesto(Agente::Lr,&pedido).is_ok());
        let mut entrada_larga=pedido.clone();
        entrada_larga["messages"][1]["content"]=json!("á".repeat(1500));
        assert_eq!(regimen.presupuesto(Agente::Lr,&entrada_larga),Err(ErrorPresupuesto::EntradaExcesiva));
        let evaluacion_larga=json!({"model":crate::modules::entrevista::ollama::MODELO,"think":false,
            "truncate":false,"shift":false,"messages":[
                {"role":"system","content":"Evalúa sin completar datos ausentes."},
                {"role":"user","content":"evidencia sintética ".repeat(300)}]});
        assert_eq!(regimen.presupuesto(Agente::Evaluador,&evaluacion_larga),Err(ErrorPresupuesto::EntradaExcesiva));
        assert_eq!(ErrorPresupuesto::EntradaExcesiva.resolucion(Clase::Evaluacion),
            presupuesto::ResultadoSinPresupuesto::RevisarEvaluacion,
            "una entrada evaluadora excedida requiere revisión y no un borrador parcial");
        descriptor["control"]["entrevista_completa"]["frio_ms"]=json!(vec![2000;9]);
        let sha=escribir(&descriptor);
        assert!(Configuracion::leer(&ruta,&sha,"fixture:red:pausado",8192,1,1000).is_err());

        descriptor["control"]["entrevista_completa"]["frio_ms"]=json!(vec![2000;10]);
        descriptor["control"]["entrevista_completa"]["residente_ms"]=json!(vec![2000;10]);
        descriptor["control"]["evaluacion"]["frio_ms"]=json!(vec![239_975;10]);
        descriptor["control"]["evaluacion"]["residente_ms"]=json!(vec![239_975;10]);
        let sha=escribir(&descriptor);
        let rechazo=match Configuracion::leer(&ruta,&sha,"fixture:red:pausado",8192,1,1000) {
            Err(error)=>error,
            Ok(_)=>panic!("Una evaluación de 240 s no deja margen ni habilita el perfil"),
        };
        assert!(rechazo.to_string().contains("no deja margen para el plazo"),
            "un coste total de 240 s hace inviable el perfil y no habilita despacho: {rechazo}");
    }

    #[test]
    fn el_coste_completo_de_evaluacion_debe_quedar_estrictamente_bajo_240_segundos() {
        let carpeta=tempfile::tempdir().unwrap();
        let ruta=carpeta.path().join("limite-evaluacion.json");
        let banda=|ventana,ms| json!({"ventana_efectiva":ventana,"margen":24,"frio_ms":vec![ms;10],
            "residente_ms":vec![ms;10],"incertidumbre_ms":25});
        let mut descriptor=json!({"digest":DIGEST_MODELO,"plantilla_gguf_sha256":PLANTILLA_GGUF_QWEN35_SHA256,
            "entorno":"fixture:red:pausado","presupuesto_mib":8192,"vigente_hasta_ms":2000,"evidencia_sha256":"a".repeat(64),
            "control":{"modo":"ordinario","entrevista_corta":banda(2048,100),"entrevista_completa":banda(2048,100),
                "evaluacion":banda(4096,239_974)}});
        let escribir=|datos:&serde_json::Value| {
            let bytes=serde_json::to_vec(datos).unwrap();
            std::fs::write(&ruta,&bytes).unwrap();
            format!("{:x}",Sha256::digest(bytes))
        };

        let sha=escribir(&descriptor);
        assert!(Configuracion::leer(&ruta,&sha,"fixture:red:pausado",8192,1,1000).is_ok(),
            "239999 ms conserva una ventana de despacho positiva");

        descriptor["control"]["evaluacion"]["frio_ms"]=json!(vec![239_975;10]);
        descriptor["control"]["evaluacion"]["residente_ms"]=json!(vec![239_975;10]);
        let sha=escribir(&descriptor);
        assert!(Configuracion::leer(&ruta,&sha,"fixture:red:pausado",8192,1,1000).is_err(),
            "240000 ms no deja una ventana viable antes del límite de visibilidad");
    }
}
