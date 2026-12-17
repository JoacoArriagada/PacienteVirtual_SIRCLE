#[derive(Clone, Copy, Debug)]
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
    VentanaDesconocida,
    EntradaDesconocida,
    EntradaExcesiva,
    ResultadoIncompleto,
    MedicionFueraDePresupuesto,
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
}
