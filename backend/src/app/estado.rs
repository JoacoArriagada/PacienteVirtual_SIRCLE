use std::{path::PathBuf, time::Instant};

use anyhow::{Context, Result, ensure};
use axum::http::StatusCode;
use rusqlite::Connection;

use crate::{agentes::supervisor::Supervisor, modules::entrevista::ollama::Ollama, shared::trazas, sqlite};

use super::errores::ErrorApi;

#[derive(Clone, Default)]
pub struct Estado {
    pub(crate) db: Option<PathBuf>,
    pub(crate) trabajadores: Option<Supervisor>,
    pub(crate) ollama: Option<Ollama>,
    pub(crate) observador: Option<trazas::Observador>,
}

impl Estado {
    pub fn con_base(db: PathBuf) -> Result<Self> {
        let conexion = sqlite::abrir_existente(&db)
            .with_context(|| format!("No se pudo abrir {}. Ejecuta sircle preparar.", db.display()))?;
        ensure!(sqlite::version_compatible(&conexion)?,
            "Versión de SQLite incompatible. Ejecuta sircle preparar con el servicio detenido.");
        let preparada = catalogo_preparado(&conexion)
            .context("No se encontró el catálogo preparado. Ejecuta sircle preparar.")?;
        ensure!(preparada, "Catálogo incompleto. Ejecuta sircle preparar.");
        Ok(Self { db: Some(db), ..Self::default() })
    }

    pub(crate) async fn base_disponible(&self) -> bool {
        self.consultar(|db| Ok(catalogo_preparado(db)?)).await.unwrap_or(false)
    }

    pub fn con_trabajadores(mut self, trabajadores: Supervisor) -> Self {
        self.trabajadores = Some(trabajadores);
        self
    }

    pub fn con_ollama(mut self, ollama: Ollama) -> Self {
        self.ollama = Some(ollama);
        self
    }

    pub fn con_observador(mut self, observador: trazas::Observador) -> Self {
        self.observador = Some(observador);
        self
    }

    pub async fn consultar<T, F>(&self, operacion: F) -> Result<T, ErrorApi>
    where
        T: Send + 'static,
        F: FnOnce(&mut Connection) -> Result<T, ErrorApi> + Send + 'static,
    {
        let ruta = self.db.clone().ok_or_else(|| {
            ErrorApi::nuevo(StatusCode::SERVICE_UNAVAILABLE, "Prepara la base de demostración.")
        })?;
        let observacion = trazas::observacion();
        let espera = observacion.as_ref().map(|_| Instant::now());
        tokio::task::spawn_blocking(move || {
            let (Some(observacion), Some(espera)) = (observacion, espera) else {
                return operacion(&mut sqlite::abrir_existente(ruta)?);
            };
            let inicio = Instant::now();
            let conexion = sqlite::abrir_existente(ruta);
            let apertura_ns = trazas::nanos(inicio.elapsed());
            let resultado = conexion.map_err(ErrorApi::from).and_then(|mut db| operacion(&mut db));
            observacion.registrar("sqlite", serde_json::json!({
                "espera_bloqueante_ns": trazas::nanos(inicio.duration_since(espera)),
                "apertura_ns": apertura_ns, "total_ns": trazas::nanos(inicio.elapsed()),
                "exito": resultado.is_ok(),
            }));
            resultado
        })
            .await
            .map_err(ErrorApi::interno)?
    }
}

fn catalogo_preparado(db: &Connection) -> rusqlite::Result<bool> {
    db.query_row(
        "SELECT (SELECT count(*) FROM escenarios)=3 AND (SELECT count(*) FROM fuentes)=14
            AND EXISTS(SELECT 1 FROM configuraciones_ensayo WHERE actividad_id='lr-ensayo')
            AND EXISTS(SELECT 1 FROM instrumentos_educativos WHERE version='instrumento-ensayo-v1')",
        [],
        |fila| fila.get(0),
    )
}
