use std::{path::PathBuf, sync::Arc, time::{Duration, Instant}};

use anyhow::{Context, Result, ensure};
use axum::http::StatusCode;
use rusqlite::Connection;
use tokio::sync::Semaphore;

use crate::{agentes::supervisor::Supervisor, modules::entrevista::ollama::Ollama, shared::trazas, sqlite};

use super::errores::ErrorApi;

const CONEXIONES_ORDINARIAS: usize = 7;
const ESPERA_CONEXION: Duration = Duration::from_millis(500);

struct Base {
    ruta: PathBuf,
    ordinarias: Arc<Semaphore>,
    reservada: Arc<Semaphore>,
}

#[derive(Clone, Default)]
pub struct Estado {
    base: Option<Arc<Base>>,
    pub(crate) trabajadores: Option<Supervisor>,
    pub(crate) ollama: Option<Ollama>,
    pub(crate) observador: Option<trazas::Observador>,
    pub(crate) catalogo_ensayo: bool,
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
        Ok(Self {
            base: Some(Arc::new(Base {
                ruta: db,
                ordinarias: Arc::new(Semaphore::new(CONEXIONES_ORDINARIAS)),
                reservada: Arc::new(Semaphore::new(1)),
            })),
            ..Self::default()
        })
    }

    pub(crate) fn tiene_base(&self) -> bool {
        self.base.is_some()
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

    pub fn con_catalogo_ensayo(mut self) -> Self {
        self.catalogo_ensayo = true;
        self
    }

    pub async fn consultar<T, F>(&self, operacion: F) -> Result<T, ErrorApi>
    where
        T: Send + 'static,
        F: FnOnce(&mut Connection) -> Result<T, ErrorApi> + Send + 'static,
    {
        self.consultar_acotada(operacion, false).await
    }

    pub(crate) async fn consultar_reservada<T, F>(&self, operacion: F) -> Result<T, ErrorApi>
    where
        T: Send + 'static,
        F: FnOnce(&mut Connection) -> Result<T, ErrorApi> + Send + 'static,
    {
        self.consultar_acotada(operacion, true).await
    }

    async fn consultar_acotada<T, F>(&self, operacion: F, critica: bool) -> Result<T, ErrorApi>
    where
        T: Send + 'static,
        F: FnOnce(&mut Connection) -> Result<T, ErrorApi> + Send + 'static,
    {
        let base = self.base.as_ref().ok_or_else(|| {
            ErrorApi::nuevo(StatusCode::SERVICE_UNAVAILABLE, "Prepara la base de demostración.")
        })?;
        let observacion = trazas::observacion();
        let espera = observacion.as_ref().map(|_| Instant::now());
        // El guardia vive en la tarea bloqueante. Cancelar al consumidor no
        // permite abrir otra conexión mientras la anterior siga trabajando.
        let permiso = if critica { &base.reservada } else { &base.ordinarias };
        let permiso = tokio::time::timeout(ESPERA_CONEXION, Arc::clone(permiso).acquire_owned()).await;
        let permiso = match permiso {
            Ok(Ok(permiso)) => permiso,
            _ => {
                return Err(ErrorApi::nuevo(StatusCode::SERVICE_UNAVAILABLE, "La base está ocupada. Intenta de nuevo.")
                    .con_codigo("sqlite_ocupado"));
            }
        };
        let base = Arc::clone(base);
        let lanzada = observacion.as_ref().map(|_| Instant::now());
        tokio::task::spawn_blocking(move || {
            let _permiso = permiso;
            let (Some(observacion), Some(espera), Some(lanzada)) = (observacion, espera, lanzada) else {
                return operacion(&mut sqlite::abrir_existente(&base.ruta)?);
            };
            let inicio = Instant::now();
            let conexion = sqlite::abrir_existente(&base.ruta);
            let apertura_ns = trazas::nanos(inicio.elapsed());
            let resultado = conexion.map_err(ErrorApi::from).and_then(|mut db| operacion(&mut db));
            observacion.registrar("sqlite", serde_json::json!({
                "espera_admision_ns": trazas::nanos(lanzada.duration_since(espera)),
                "espera_bloqueante_ns": trazas::nanos(inicio.duration_since(lanzada)),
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

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::oneshot;

    #[tokio::test]
    async fn la_cancelacion_retiene_el_carril_y_la_reserva_sigue_disponible() {
        let temporal = tempfile::tempdir().unwrap();
        let ruta = temporal.path().join("test.sqlite");
        sqlite::abrir(&ruta).unwrap();
        let app = Estado {
            base: Some(Arc::new(Base {
                ruta,
                ordinarias: Arc::new(Semaphore::new(1)),
                reservada: Arc::new(Semaphore::new(1)),
            })),
            ..Estado::default()
        };
        let (inicio, iniciada) = oneshot::channel();
        let (fin, terminada) = oneshot::channel();
        let clon = app.clone();
        let solicitud = tokio::spawn(async move {
            clon.consultar(move |_| {
                inicio.send(()).unwrap();
                let _ = terminada.blocking_recv();
                Ok(())
            }).await
        });
        iniciada.await.unwrap();
        solicitud.abort();
        assert!(solicitud.await.unwrap_err().is_cancelled());

        assert_eq!(app.consultar_reservada(|db| Ok(db.query_row("SELECT 1", [], |r| r.get::<_, i64>(0))?))
            .await.unwrap(), 1);
        let error = app.consultar::<(), _>(|_| panic!("La operación ordinaria sigue sin cupo")).await.unwrap_err();
        assert_eq!(error.codigo, Some("sqlite_ocupado"));

        fin.send(()).unwrap();
        assert!(app.consultar(|_| Ok(())).await.is_ok());
    }
}
