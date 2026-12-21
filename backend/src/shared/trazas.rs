use std::{
    future::Future,
    io::{self, Write},
    sync::{Arc, atomic::{AtomicU64, Ordering}},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use rusqlite::{Transaction, params};
use serde_json::{Value, json};

use crate::app::errores::ErrorApi;

#[derive(Clone)]
pub struct Observador {
    destino: Arc<dyn Fn(Value) + Send + Sync>,
    inicio: Instant,
    arranque: u64,
    secuencia: Arc<AtomicU64>,
}

impl Observador {
    pub fn nuevo(destino: impl Fn(Value) + Send + Sync + 'static) -> Self {
        Self { destino: Arc::new(destino), inicio: Instant::now(), arranque: ahora_ms(),
            secuencia: Arc::new(AtomicU64::new(0)) }
    }

    pub(crate) fn peticion(&self) -> Observacion {
        let secuencia = self.secuencia.fetch_add(1, Ordering::Relaxed);
        Observacion { observador: self.clone(), id: format!("{:x}-{secuencia:x}", self.arranque) }
    }
}

#[derive(Clone)]
pub(crate) struct Observacion {
    observador: Observador,
    id: String,
}

impl Observacion {
    pub(crate) fn registrar(&self, etapa: &'static str, mut medidas: Value) {
        medidas["id"] = json!(self.id);
        medidas["etapa"] = json!(etapa);
        medidas["utc_ms"] = json!(ahora_ms());
        medidas["arranque_utc_ms"] = json!(self.observador.arranque);
        medidas["proceso"] = json!(std::process::id());
        medidas["monotono_ns"] = json!(nanos(self.observador.inicio.elapsed()));
        (self.observador.destino)(medidas);
    }
}

tokio::task_local! { static OBSERVACION: Observacion; }

pub(crate) fn observacion() -> Option<Observacion> {
    OBSERVACION.try_with(Clone::clone).ok()
}

pub(crate) async fn observar<T>(observacion: Option<Observacion>, f: impl Future<Output = T>) -> T {
    match observacion {
        Some(observacion) => OBSERVACION.scope(observacion, f).await,
        None => f.await,
    }
}

pub(crate) fn nanos(duracion: Duration) -> u64 {
    duracion.as_nanos().min(u64::MAX.into()) as u64
}

#[cfg(target_os = "linux")]
pub(crate) fn cpu_hilo_ns() -> Option<u64> {
    let mut tiempo = std::mem::MaybeUninit::<libc::timespec>::uninit();
    let estado = unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, tiempo.as_mut_ptr()) };
    if estado != 0 {
        return None;
    }
    let tiempo = unsafe { tiempo.assume_init() };
    let segundos = u64::try_from(tiempo.tv_sec).ok()?;
    let nanosegundos = u64::try_from(tiempo.tv_nsec).ok()?;
    segundos.checked_mul(1_000_000_000)?.checked_add(nanosegundos)
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn cpu_hilo_ns() -> Option<u64> {
    None
}

pub fn ahora_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

pub fn evento(nombre: &str, detalle: &Value) {
    registro(&format!("{nombre} {detalle}"));
}

pub fn registro(mensaje: &str) {
    // El servidor y sus trabajadores comparten el destino de stderr.
    let linea = format!("{mensaje}\n");
    let _ = io::stderr().lock().write_all(linea.as_bytes());
}

pub fn guardar_turno(
    db: &Transaction<'_>, turno_id: &str, operacion_id: &str, detalle: &Value,
) -> Result<(), ErrorApi> {
    let detalle = serde_json::to_string(detalle).map_err(ErrorApi::interno)?;
    db.execute(
        "INSERT INTO trazas_turno (turno_id, operacion_id, detalle) VALUES (?1, ?2, ?3)",
        params![turno_id, operacion_id, detalle],
    )?;
    Ok(())
}

pub fn guardar_evaluacion(
    db: &Transaction<'_>, evaluacion_id: &str, operacion_id: &str, detalle: &Value,
) -> Result<(), ErrorApi> {
    db.execute(
        "INSERT INTO trazas_evaluacion (evaluacion_id, operacion_id, detalle) VALUES (?1, ?2, ?3)",
        params![evaluacion_id, operacion_id, detalle.to_string()],
    )?;
    Ok(())
}
