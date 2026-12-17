use rusqlite::{Connection, params};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::modules::entrevista::hechos::Hecho;

pub(crate) fn verificar_lr(
    db: &Connection, revision: i64, huella: &str, bytes: &[u8],
) -> rusqlite::Result<bool> {
    let pasajes = ["LR is a 34-year-old female", "Chief Complaint: Shortness of breath."];
    let valido = std::str::from_utf8(bytes).is_ok_and(|texto| pasajes.iter().all(|pasaje| texto.contains(pasaje)))
        && format!("{:x}", Sha256::digest(bytes)) == huella;
    if valido {
        db.execute(
            "INSERT INTO fichas_lr_verificadas (revision_fuente_id,sha256) VALUES (?1,?2) ON CONFLICT DO NOTHING",
            params![revision, huella],
        )?;
    }
    Ok(valido)
}

pub(crate) fn verificar_lr_legado(db: &Connection) -> rusqlite::Result<()> {
    let mut consulta = db.prepare(
        "SELECT r.id,r.sha256,r.contenido FROM revisiones_fuente r JOIN fuentes f ON f.id=r.fuente_id
         WHERE f.escenario_id='P01' AND f.rol='sp_actor'",
    )?;
    let mut filas = consulta.query([])?;
    while let Some(fila) = filas.next()? {
        verificar_lr(db, fila.get(0)?, fila.get_ref(1)?.as_str()?, fila.get_ref(2)?.as_blob()?)?;
    }
    Ok(())
}

#[derive(Serialize)]
pub struct Orientacion {
    pub orientacion_id: &'static str,
    pub origen: &'static str,
    pub texto: &'static str,
}

pub const ORIENTACION_INICIAL_LR: Orientacion = Orientacion {
    orientacion_id: "orientacion-inicial-lr",
    origen: "docente",
    texto: "Orienta la entrevista al inicio de los síntomas y su evolución. Vincula tus observaciones con los registros de tu intento.",
};

#[derive(Clone, Copy, Serialize)]
pub struct Sugerencia {
    pub id: &'static str,
    pub texto: &'static str,
    #[serde(skip)]
    pub hecho_id: &'static str,
}

const INICIO: Sugerencia = Sugerencia {
    id: "inicio",
    texto: "¿Desde cuándo comenzó?",
    hecho_id: "lr-inicio",
};

const DOLOR_NANNU: Sugerencia = Sugerencia {
    id: "p02-dolor",
    texto: "¿Te duele el pecho al respirar?",
    hecho_id: "p02-dolor",
};

const TOS_NANNU: Sugerencia = Sugerencia {
    id: "p02-tos",
    texto: "¿Ha tenido tos con flema?",
    hecho_id: "p02-tos-productiva",
};

const INICIO_DAN: Sugerencia = Sugerencia {
    id: "inicio",
    texto: INICIO.texto,
    hecho_id: "p03-inicio",
};

pub fn sugerencias(hechos: &[Hecho]) -> Vec<Sugerencia> {
    sugerencias_autorizadas(|id| hechos.iter().any(|hecho| hecho.id == id))
}

pub(crate) fn sugerencias_autorizadas(contiene: impl Fn(&str) -> bool) -> Vec<Sugerencia> {
    [INICIO, DOLOR_NANNU, TOS_NANNU, INICIO_DAN].into_iter()
        .filter(|opcion| contiene(opcion.hecho_id)).collect()
}

pub fn literal(id: Option<&str>, texto: &str, hechos: &[Hecho]) -> Option<Sugerencia> {
    sugerencias(hechos).into_iter()
        .find(|sugerencia| Some(sugerencia.id) == id && sugerencia.texto == texto)
}
