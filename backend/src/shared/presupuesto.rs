#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clase {
    Entrevista,
    Evaluacion,
}

impl Clase {
    fn limites(self) -> (u32, u32) {
        match self {
            Self::Entrevista => (2048, 72),
            Self::Evaluacion => (4096, 1400),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ErrorPresupuesto {
    CalibracionIncompatible,
    VentanaDesconocida,
    EntradaDesconocida,
    EntradaExcesiva,
    ResultadoIncompleto,
    MedicionFueraDePresupuesto,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ResultadoSinPresupuesto {
    ReformularEntrevista,
    RevisarEvaluacion,
    SuspenderDespacho,
}

impl ErrorPresupuesto {
    pub fn resolucion(&self, clase: Clase) -> ResultadoSinPresupuesto {
        match (self, clase) {
            (Self::EntradaExcesiva, Clase::Entrevista) => ResultadoSinPresupuesto::ReformularEntrevista,
            (Self::EntradaExcesiva, Clase::Evaluacion) => ResultadoSinPresupuesto::RevisarEvaluacion,
            _ => ResultadoSinPresupuesto::SuspenderDespacho,
        }
    }
}

/// La observación de prefill puede cubrir solo el sufijo del prompt. El total
/// independiente debe corresponder al mismo renderizado.
pub enum EntradaMotor {
    Completa(u32),
    Prefill { observado: u32, total_independiente: Option<u32> },
}

pub struct EnsayoAcotado {
    pub clase: Clase,
    pub digest: String,
    pub plantilla_sha256: String,
    pub entrada_sha256: String,
    pub ventana_verificada: u32,
    pub margen: u32,
    pub entrada_acreditada: u32,
}

impl EnsayoAcotado {
    /// Acota un vector exacto. No autoriza su ejecución ni habilita tráfico
    /// ordinario. La decisión sigue en el planificador.
    pub fn comprobar(
        &self, clase: Clase, digest: &str, plantilla_sha256: &str, renderizado: &[u8],
    ) -> Result<Presupuesto, ErrorPresupuesto> {
        use sha2::{Digest, Sha256};

        if self.clase != clase || self.digest != digest || self.plantilla_sha256 != plantilla_sha256
            || self.entrada_sha256 != format!("{:x}", Sha256::digest(renderizado))
        {
            return Err(ErrorPresupuesto::CalibracionIncompatible);
        }
        comprobar(clase, Some(self.ventana_verificada), self.margen, Some(self.entrada_acreditada))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Presupuesto {
    entrada: u32,
    ventana: u32,
    salida: u32,
    margen: u32,
}

/// Aplica el límite a la cuenta completa que entrega la calibración de la
/// plantilla. Los bytes de transporte y el prefill parcial no entran aquí.
pub fn comprobar(
    clase: Clase, ventana_efectiva: Option<u32>, margen: u32, entrada_acreditada: Option<u32>,
) -> Result<Presupuesto, ErrorPresupuesto> {
    let (solicitada, salida) = clase.limites();
    let ventana = ventana_efectiva.filter(|valor| *valor > 0)
        .ok_or(ErrorPresupuesto::VentanaDesconocida)?.min(solicitada);
    let entrada = entrada_acreditada.ok_or(ErrorPresupuesto::EntradaDesconocida)?;
    let limite = ventana.checked_sub(salida).and_then(|resto| resto.checked_sub(margen))
        .ok_or(ErrorPresupuesto::EntradaExcesiva)?;
    if entrada > limite {
        return Err(ErrorPresupuesto::EntradaExcesiva);
    }
    Ok(Presupuesto { entrada, ventana, salida, margen })
}

impl Presupuesto {
    pub fn entrada(&self) -> u32 { self.entrada }

    pub fn salida(&self) -> u32 { self.salida }

    pub fn ventana(&self) -> u32 { self.ventana }

    pub fn comprobar_resultado(
        &self, formato_completo: bool, recorte: bool, entrada_total: Option<u32>, generados: Option<u32>,
    ) -> Result<(), ErrorPresupuesto> {
        if !formato_completo || recorte {
            return Err(ErrorPresupuesto::ResultadoIncompleto);
        }
        let entrada_total = entrada_total.ok_or(ErrorPresupuesto::EntradaDesconocida)?;
        if entrada_total > self.entrada + self.margen || !generados.is_some_and(|salida| salida <= self.salida) {
            return Err(ErrorPresupuesto::MedicionFueraDePresupuesto);
        }
        Ok(())
    }

    pub fn cotejar_motor(
        &self, formato_completo: bool, recorte: bool, entrada: EntradaMotor, generados: Option<u32>,
    ) -> Result<(), ErrorPresupuesto> {
        let total = match entrada {
            EntradaMotor::Completa(total) => Some(total),
            EntradaMotor::Prefill { observado, total_independiente } => {
                if total_independiente.is_some_and(|total| total < observado) {
                    return Err(ErrorPresupuesto::MedicionFueraDePresupuesto);
                }
                total_independiente
            }
        };
        self.comprobar_resultado(formato_completo, recorte, total, generados)
    }
}
