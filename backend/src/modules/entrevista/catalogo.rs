use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{app::errores::ErrorApi, modules::intentos::intento::Intento};

use super::intenciones::{PerfilLinguistico, Regla};

const DEFINICION: &str = include_str!("catalogo/intenciones.json");
const REVISIONES: &str = include_str!("catalogo/revisiones.json");
pub const VERSION_ENSAYO: &str = "entrevista-m02-ensayo-v1";
pub const VERSION_LEGADA: &str = "legado-m01";

#[derive(Debug, PartialEq, Eq)]
pub enum Cobertura {
    Deficit(usize),
    Completa(usize),
    Exceso(usize),
}

pub fn comparar_cobertura<'a>(objetivos: impl IntoIterator<Item = &'a str>) -> Cobertura {
    match objetivos.into_iter().collect::<BTreeSet<_>>().len() {
        n @ 0..=49 => Cobertura::Deficit(n),
        n @ 50..=100 => Cobertura::Completa(n),
        n => Cobertura::Exceso(n),
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Definicion {
    version: String,
    ambito: String,
    reglas: Vec<ReglaFuente>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ReglaFuente {
    intencion: String,
    caso: String,
    fase: String,
    voz: String,
    hecho: String,
    linea: u32,
    fuente_sha256: String,
    variantes: Vec<String>,
    #[serde(default)]
    examenes_reservados: Vec<String>,
}

impl ReglaFuente {
    fn linguistica(&self) -> Regla {
        Regla { intencion:self.intencion.clone(), hecho:self.hecho.clone(), variantes:self.variantes.clone() }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Revision {
    hecho: String,
    familia: String,
    decision: String,
    motivo: String,
}

pub(crate) fn preparar(db: &Connection) -> Result<()> {
    preparar_definicion(db, DEFINICION, REVISIONES)
}

pub fn preparar_definicion(db: &Connection, definicion: &str, revisiones: &str) -> Result<()> {
    let definicion_leida: Definicion = serde_json::from_str(definicion)?;
    let d = &definicion_leida;
    let revisiones_leidas: Vec<Revision> = serde_json::from_str(revisiones)?;
    ensure!(d.ambito == "ensayo" && !d.version.is_empty() && d.version != VERSION_LEGADA,
        "El material incluido se limita a una versión de ensayo.");
    ensure!(!matches!(comparar_cobertura(d.reglas.iter().map(|r| r.intencion.as_str())), Cobertura::Exceso(_)),
        "El catálogo supera el máximo vigente de objetivos.");
    let huella = {
        let mut huella = Sha256::new();
        huella.update(definicion.as_bytes());
        huella.update([0]);
        huella.update(revisiones.as_bytes());
        format!("{:x}", huella.finalize())
    };
    let registrada: Option<String> = db.query_row("SELECT huella FROM catalogos WHERE version=?1",
        [&d.version], |r| r.get(0)).optional()?;
    ensure!(registrada.as_ref().is_none_or(|existente| existente == &huella),
        "La versión del catálogo ya tiene otra huella.");

    let mut por_intencion = BTreeMap::<&str, Vec<&ReglaFuente>>::new();
    let mut por_alcance = BTreeMap::<(&str,&str,&str),Vec<Regla>>::new();
    let mut reservas = BTreeMap::<(&str,&str,&str),Vec<&str>>::new();
    let mut compatibles = Vec::new();
    let mut fuentes = db.prepare(
        "SELECT DISTINCT c.version_caso_id FROM configuraciones_ensayo c
         JOIN versiones_clinicas v ON v.id=c.version_caso_id AND v.estado='ensayo'
         JOIN hechos h ON h.version_clinica_id=v.id AND h.escenario_id=c.escenario_id
         JOIN fuentes f ON f.id=h.fuente_id AND f.rol='sp_actor'
         JOIN revisiones_fuente r ON r.id=h.revision_fuente_id AND r.fuente_id=f.id
         WHERE c.escenario_id=?1 AND h.fase=?2 AND h.hablante=?3 AND h.id=?4 AND h.linea=?5 AND r.sha256=?6",
    )?;
    for r in &d.reglas {
        let aprobadas = revisiones_leidas.iter().filter(|revision| revision.hecho == r.hecho
            && revision.decision == "ensayo" && !revision.familia.trim().is_empty() && !revision.motivo.trim().is_empty()).count();
        ensure!(aprobadas == 1, "La regla {} requiere una revisión clínica de ensayo inequívoca.", r.hecho);
        let versiones = fuentes.query_map(params![r.caso,r.fase,r.voz,r.hecho,r.linea,r.fuente_sha256], |fila| fila.get::<_, i64>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        ensure!(!versiones.is_empty(), "La regla {} no tiene fuente compatible para esa fase y voz.", r.hecho);
        compatibles.extend(versiones.into_iter().map(|id| (r,id)));
        por_intencion.entry(&r.intencion).or_default().push(r);
        por_alcance.entry((&r.caso,&r.fase,&r.voz)).or_default().push(r.linguistica());
        reservas.entry((&r.caso,&r.fase,&r.voz)).or_default()
            .extend(r.examenes_reservados.iter().map(String::as_str));
    }
    for (alcance, reglas) in por_alcance {
        let mut perfil = PerfilLinguistico::compilar(reglas)?;
        perfil.reservar_examenes(reservas.remove(&alcance).unwrap_or_default())?;
    }
    let manifiesto = serde_json::to_string(&serde_json::json!({"ambito":d.ambito,"revisiones":revisiones_leidas}))?;
    db.execute(
        "INSERT INTO catalogos (version,huella,manifiesto) VALUES (?1,?2,?3) ON CONFLICT DO NOTHING",
        params![d.version,huella,manifiesto],
    )?;
    for (intencion, reglas) in por_intencion {
        db.execute("INSERT INTO intenciones (catalogo_version,id,regla) VALUES (?1,?2,?3) ON CONFLICT DO NOTHING",
            params![d.version,intencion,serde_json::to_string(&reglas)?])?;
    }
    for (r, id) in compatibles {
        db.execute("INSERT INTO intenciones_hechos (catalogo_version,intencion_id,version_clinica_id,fase,hablante,hecho_id)
            VALUES (?1,?2,?3,?4,?5,?6) ON CONFLICT DO NOTHING", params![d.version,r.intencion,id,r.fase,r.voz,r.hecho])?;
    }
    Ok(())
}

pub(crate) fn version_seleccionable(db:&Connection,version:&str) -> rusqlite::Result<bool> {
    db.query_row(
        "SELECT EXISTS(SELECT 1 FROM catalogos c JOIN intenciones_hechos h ON h.catalogo_version=c.version
            WHERE c.version=?1 AND json_extract(c.manifiesto,'$.ambito')='ensayo')",
        [version],|r|r.get(0),
    )
}

pub(crate) fn fijar(db: &Connection, intento: &Intento, seleccion_ensayo: Option<&str>) -> rusqlite::Result<()> {
    db.execute(
        "INSERT INTO catalogo_intento (intento_id,catalogo_version)
         SELECT i.id, CASE WHEN a.tipo='ensayo' AND EXISTS(
              SELECT 1 FROM intenciones_hechos h WHERE h.catalogo_version=?2 AND h.version_clinica_id=i.version_caso_id
         ) THEN ?2 ELSE ?3 END
         FROM intentos i JOIN actividades a ON a.id=i.actividad_id WHERE i.id=?1",
        params![intento.intento_id,seleccion_ensayo,VERSION_LEGADA],
    )?;
    Ok(())
}

pub(crate) fn perfil(
    db: &Connection, intento: &Intento, voz: &str,
) -> Result<Option<(String, PerfilLinguistico)>, ErrorApi> {
    let seleccion: String = db.query_row(
        "SELECT catalogo_version FROM catalogo_intento WHERE intento_id=?1",
        [&intento.intento_id], |fila| fila.get(0),
    )?;
    if seleccion == VERSION_LEGADA {
        return Ok(None);
    }
    let mut reglas = db.prepare(
        "SELECT h.hecho_id, n.regla
         FROM intentos i JOIN intenciones_hechos h ON h.version_clinica_id=i.version_caso_id AND h.fase=i.fase
         JOIN intenciones n ON n.catalogo_version=h.catalogo_version AND n.id=h.intencion_id
         WHERE i.id=?1 AND i.estudiante_id=?2 AND h.hablante=?3 AND h.catalogo_version=?4 AND i.estado='atencion'",
    )?;
    let mut filas = reglas.query(params![intento.intento_id,intento.estudiante_id,voz,seleccion])?;
    let mut aplican = Vec::new();
    let mut excepciones = Vec::new();
    while let Some(fila) = filas.next()? {
        let hecho = fila.get_ref(0)?.as_str().map_err(ErrorApi::interno)?;
        let json = fila.get_ref(1)?.as_str().map_err(ErrorApi::interno)?;
        let guardadas: Vec<ReglaFuente> = serde_json::from_str(json).map_err(ErrorApi::interno)?;
        let regla = guardadas.iter()
            .find(|r| r.hecho == hecho && r.caso == intento.caso && r.voz == voz && r.fase == intento.fase)
            .context("La regla no corresponde a su registro de compatibilidad").map_err(ErrorApi::interno)?;
        aplican.push(regla.linguistica());
        excepciones.extend(regla.examenes_reservados.iter().cloned());
    }
    let mut perfil = PerfilLinguistico::compilar(aplican).map_err(ErrorApi::interno)?;
    perfil.reservar_examenes(excepciones.iter().map(String::as_str)).map_err(ErrorApi::interno)?;
    Ok(Some((seleccion, perfil)))
}
