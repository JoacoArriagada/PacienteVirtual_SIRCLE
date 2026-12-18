use std::{fmt::Write as _, io};

use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{modules::entrevista::ollama::DIGEST_MODELO, shared::trazas::ahora_ms};

use super::mensajes::{Agente, Cabecera};

pub const VERSION_PROTOCOLO: u16 = 2;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Correlacion {
    pub ejecucion_id: String,
    pub toma_id: String,
    pub revision: i64,
    pub agente: Agente,
    pub pid: u32,
    pub generacion: String,
    pub orden_canal: u64,
    pub inicio_limite_ms: u64,
    pub digest: String,
    pub huella: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Reto {
    pub datos: Correlacion,
    pub reto: String,
}

pub struct CanalAutorizado {
    agente: Agente,
    pid: u32,
    generacion: String,
    ultimo_orden: u64,
    pendiente: Option<Pendiente>,
}

struct Pendiente {
    datos: Correlacion,
    operacion: String,
    reto: String,
}

pub struct AutorizacionLocal {
    agente: Agente,
    operacion: String,
    vence_ms: u64,
}

impl AutorizacionLocal {
    pub(crate) fn verificar(&self, cabecera: &Cabecera) -> Result<()> {
        ensure!(self.agente == cabecera.agente && self.operacion == cabecera.operacion_id,
            "La autorización no corresponde a la operación.");
        ensure!(ahora_ms() <= self.vence_ms, "Venció el permiso para iniciar la llamada.");
        Ok(())
    }
}

impl CanalAutorizado {
    pub fn nuevo(agente: Agente, pid: u32, generacion: String) -> Self {
        Self { agente,pid,generacion,ultimo_orden:0,pendiente:None }
    }

    pub fn preparar(
        &mut self, datos: Correlacion, cabecera: &Cabecera, solicitud: &impl Serialize, ahora: u64,
    ) -> Result<Reto> {
        ensure!(self.pendiente.is_none(), "El canal ya tiene una solicitud pendiente.");
        ensure!(datos.orden_canal > self.ultimo_orden, "Orden de canal ya consumido.");
        ensure!(self.agente == datos.agente && self.agente == cabecera.agente
            && self.pid == datos.pid && self.generacion == datos.generacion,
            "La solicitud no corresponde al canal.");
        ensure!(crate::shared::operaciones::id_opaco_valido(&datos.ejecucion_id)
            && crate::shared::operaciones::id_opaco_valido(&datos.toma_id) && datos.revision >= 0,
            "Identificadores de ejecución inválidos.");
        ensure!(datos.digest == DIGEST_MODELO && ahora <= datos.inicio_limite_ms,
            "El motor o el plazo no corresponden al permiso.");
        ensure!(datos.huella == huella_solicitud(solicitud)?, "La huella de solicitud no coincide.");
        let reto = nonce()?;
        self.ultimo_orden = datos.orden_canal;
        self.pendiente = Some(Pendiente { datos:datos.clone(), operacion:cabecera.operacion_id.clone(), reto:reto.clone() });
        Ok(Reto { datos,reto })
    }

    pub fn autorizar(&mut self, r: Reto, ahora: u64) -> Result<AutorizacionLocal> {
        let previa = self.pendiente.take().ok_or_else(|| anyhow::anyhow!("No hay reto pendiente."))?;
        ensure!(previa.datos == r.datos && previa.reto == r.reto && ahora <= previa.datos.inicio_limite_ms,
            "El reto es divergente o ha vencido.");
        Ok(AutorizacionLocal { agente:self.agente,operacion:previa.operacion,vence_ms:previa.datos.inicio_limite_ms })
    }

    pub fn cancelar(&mut self, r: Reto) -> Result<()> {
        let previa = self.pendiente.take().ok_or_else(|| anyhow::anyhow!("No hay reto pendiente."))?;
        ensure!(previa.datos == r.datos && previa.reto == r.reto, "La cancelación no corresponde al reto.");
        Ok(())
    }
}

pub(crate) fn nonce() -> Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|error| anyhow::anyhow!("No se pudo crear un identificador de control: {error}"))?;
    let mut hex = String::with_capacity(32);
    for byte in bytes {
        write!(hex,"{byte:02x}")?;
    }
    Ok(hex)
}

struct EntradaSha(Sha256);

impl io::Write for EntradaSha {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.update(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

pub fn huella_solicitud(solicitud: &impl Serialize) -> Result<String> {
    let mut entrada = EntradaSha(Sha256::new());
    serde_json::to_writer(&mut entrada, solicitud)?;
    Ok(format!("{:x}", entrada.0.finalize()))
}
