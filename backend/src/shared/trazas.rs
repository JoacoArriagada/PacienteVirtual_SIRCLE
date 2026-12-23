use std::{
    future::{Future, poll_fn},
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
        Some(observacion) => {
            let mut futuro = std::pin::pin!(OBSERVACION.scope(observacion.clone(), f));
            let mut cpu = Some(0_u64);
            let salida = poll_fn(|cx| {
                let inicio = cpu_hilo_ns();
                let salida = futuro.as_mut().poll(cx);
                cpu = cpu.zip(delta_cpu(inicio, cpu_hilo_ns()))
                    .and_then(|(total, parcial)| total.checked_add(parcial));
                salida
            }).await;
            observacion.registrar("cpu_tarea", json!({"cpu_ns": cpu}));
            salida
        }
        None => f.await,
    }
}

pub(crate) fn observar_bloqueante<T>(observacion: Observacion, f: impl FnOnce() -> T) -> T {
    OBSERVACION.sync_scope(observacion, f)
}

pub(crate) fn registrar_copia(frontera: &'static str, bytes: usize) {
    let _ = OBSERVACION.try_with(|o| o.registrar(
        "copia_aplicacion", json!({"frontera": frontera, "bytes_copiados": bytes}),
    ));
}

pub(crate) fn copiar_texto(frontera: &'static str, texto: &str) -> String {
    let copia = texto.to_owned();
    registrar_copia(frontera, copia.len());
    copia
}

pub(crate) fn delta_cpu(inicio: Option<u64>, fin: Option<u64>) -> Option<u64> {
    fin?.checked_sub(inicio?)
}

pub(crate) fn nanos(duracion: Duration) -> u64 {
    duracion.as_nanos().min(u64::MAX.into()) as u64
}

#[cfg(target_os = "linux")]
pub(crate) fn cpu_hilo_ns() -> Option<u64> {
    leer_reloj_cpu(libc::CLOCK_THREAD_CPUTIME_ID)
}

#[cfg(target_os = "linux")]
pub(crate) fn cpu_proceso_ns(pid: u32) -> Option<u64> {
    let mut reloj = 0;
    let pid = libc::pid_t::try_from(pid).ok()?;
    if unsafe { libc::clock_getcpuclockid(pid, &mut reloj) } != 0 {
        return None;
    }
    leer_reloj_cpu(reloj)
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn cpu_proceso_ns(_pid: u32) -> Option<u64> {
    None
}

#[cfg(target_os = "linux")]
fn leer_reloj_cpu(reloj: libc::clockid_t) -> Option<u64> {
    let mut tiempo = std::mem::MaybeUninit::<libc::timespec>::uninit();
    let estado = unsafe { libc::clock_gettime(reloj, tiempo.as_mut_ptr()) };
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
