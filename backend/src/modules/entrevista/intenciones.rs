use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Result, ensure};

#[derive(Debug)]
pub struct Regla {
    pub intencion: String,
    pub hecho: String,
    pub variantes: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum MotivoContextual {
    Alusion,
    Temporal,
    Compuesta,
    Polaridad,
    SinRegla,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Decision<'a> {
    Rapida { intencion: &'a str, hecho: &'a str },
    Contextual(MotivoContextual),
    Aclarar,
    ExamenReservado,
}

pub struct PerfilLinguistico {
    por_enunciado: BTreeMap<String, (String, String)>,
    examenes_reservados: BTreeSet<String>,
}

impl PerfilLinguistico {
    pub fn compilar(reglas: impl IntoIterator<Item = Regla>) -> Result<Self> {
        let mut por_enunciado = BTreeMap::new();
        for r in reglas {
            ensure!(!r.intencion.is_empty() && !r.hecho.is_empty() && !r.variantes.is_empty(),
                "Una regla necesita intención, hecho y variantes.");
            for variante in r.variantes {
                let clave = normalizar(&variante);
                ensure!(!clave.is_empty(), "Una variante clínica no puede estar vacía.");
                let destino = (r.intencion.clone(), r.hecho.clone());
                if let Some(otra) = por_enunciado.insert(clave, destino.clone()) {
                    ensure!(otra == destino, "Una variante tiene más de una interpretación autorizada.");
                }
            }
        }
        Ok(Self { por_enunciado, examenes_reservados:BTreeSet::new() })
    }

    pub fn reservar_examenes<'a>(&mut self, enunciados: impl IntoIterator<Item = &'a str>) -> Result<()> {
        for original in enunciados {
            let enunciado = normalizar(original);
            ensure!(!enunciado.is_empty() && !self.por_enunciado.contains_key(&enunciado),
                "Una consulta reservada no puede coincidir con una respuesta clínica.");
            self.examenes_reservados.insert(enunciado);
        }
        Ok(())
    }

    pub fn clasificar(&self, texto: &str) -> Decision<'_> {
        let clave = normalizar(texto);
        if let Some((intencion, hecho)) = self.por_enunciado.get(&clave) {
            return Decision::Rapida { intencion, hecho };
        }
        if self.examenes_reservados.contains(&clave) {
            return Decision::ExamenReservado;
        }
        if matches!(clave.as_str(), "" | "cómo" | "qué" | "cuándo" | "qué pasó") {
            return Decision::Aclarar;
        }
        let palabras = clave.split_whitespace();
        let motivo = if matches!(clave.as_str(), "y eso" | "y luego" | "y lo anterior") {
            MotivoContextual::Alusion
        } else if clave.contains([',', ';', '?']) || palabras.clone().any(|p| matches!(p, "y" | "o" | "pero")) {
            MotivoContextual::Compuesta
        } else if palabras.clone().any(|p| matches!(p, "no" | "nunca" | "tampoco" | "sin")) {
            MotivoContextual::Polaridad
        } else if palabras.clone().any(|p| matches!(p, "ayer" | "antes" | "después" | "todavía" | "peor" | "mejor")) {
            MotivoContextual::Temporal
        } else {
            MotivoContextual::SinRegla
        };
        Decision::Contextual(motivo)
    }
}

impl MotivoContextual {
    pub(crate) fn requiere_antecedentes(&self) -> bool {
        !matches!(self, Self::SinRegla)
    }
}

pub(crate) fn normalizar(texto: &str) -> String {
    // Las equivalencias de acentos, sinónimos y erratas pertenecen a la regla.
    // Conservar puntuación interna, cifras, negaciones y el orden de palabras.
    let texto = texto.trim().trim_start_matches(['¿', '¡']).trim_end_matches(['?', '!', '.']);
    texto.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}
