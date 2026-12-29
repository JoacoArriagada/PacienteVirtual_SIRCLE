use std::{path::PathBuf, sync::{Arc, atomic::{AtomicU32, AtomicU64, Ordering}}, time::{Duration, Instant}};

use anyhow::{Context, Result, ensure};
use axum::http::StatusCode;
use rusqlite::Connection;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use crate::{agentes::supervisor::Supervisor, modules::entrevista::ollama::Ollama, shared::trazas, sqlite};

use super::errores::ErrorApi;
use super::planificacion::Planificador;

const CONEXIONES_ORDINARIAS: usize = 7;
const CONEXIONES_LECTURA: usize = 32;
const ESPERA_CONEXION: Duration = Duration::from_millis(500);
const ESPERA_LECTURA: Duration = Duration::from_secs(1);
const MAX_ENTRADAS_HTTP: usize = 128;

fn cuota_inferencia() -> Option<u64> {
    match std::env::var("SIRCLE_INFERENCIA_MIB") {
        Ok(valor) => valor.parse().ok().filter(|n| (5120..=99_999_999).contains(n)),
        Err(std::env::VarError::NotPresent) => Some(5120),
        Err(_) => None,
    }
}

fn requiere_red() -> bool {
    std::env::var("SIRCLE_ALIMENTACION").as_deref() != Ok("bateria")
}

fn regimen_pausado() -> bool {
    std::env::var("SIRCLE_REGIMEN").as_deref() == Ok("pausado")
}

async fn instancia_frontend() -> Option<String> {
    static CLIENTE: std::sync::OnceLock<Option<reqwest::Client>> = std::sync::OnceLock::new();
    let cliente = CLIENTE.get_or_init(|| {
        reqwest::Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_millis(500)).build().ok()
    }).as_ref()?;
    let respuesta = cliente.get("http://frontend:8082/_sircle/instancia").send().await.ok()?;
    if !respuesta.status().is_success() || respuesta.content_length() != Some(13) { return None; }
    let contenido = respuesta.text().await.ok()?;
    let id = contenido.strip_suffix('\n')?;
    super::recursos::id_instancia(id).then(|| id.to_owned())
}

struct EntradaHttp {
    cupos: Arc<Semaphore>,
    secuencia: AtomicU32,
    epoca: Option<i64>,
    ultima_llegada: AtomicU64,
}

impl Default for EntradaHttp {
    fn default() -> Self {
        Self { cupos:Arc::new(Semaphore::new(MAX_ENTRADAS_HTTP)), secuencia:AtomicU32::new(0), epoca:None,
            ultima_llegada:AtomicU64::new(0) }
    }
}

#[derive(Clone)]
pub(crate) struct Llegada {
    pub(crate) instante: Instant,
    pub(crate) unix_ms: u64,
    pub(crate) secuencia: Option<i64>,
    pub(crate) hora_confiable: bool,
    _cupo: Arc<OwnedSemaphorePermit>,
}

struct Base {
    ruta: PathBuf,
    ordinarias: Arc<Semaphore>,
    lecturas: Arc<Semaphore>,
    reservada: Arc<Semaphore>,
}

#[derive(Clone, Default)]
pub struct Estado {
    base: Option<Arc<Base>>,
    entrada: Arc<EntradaHttp>,
    pub(crate) planificador: Arc<Planificador>,
    pub(crate) trabajadores: Option<Supervisor>,
    pub(crate) ollama: Option<Ollama>,
    pub(crate) observador: Option<trazas::Observador>,
    pub(crate) catalogo_ensayo: Option<Arc<str>>,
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
                lecturas: Arc::new(Semaphore::new(CONEXIONES_LECTURA)),
                reservada: Arc::new(Semaphore::new(1)),
            })),
            ..Self::default()
        })
    }

    pub(crate) fn tiene_base(&self) -> bool {
        self.base.is_some()
    }

    pub fn con_epoca_persistida(mut self) -> Result<Self> {
        if let Some(base) = &self.base {
            let mut db = sqlite::abrir_existente(&base.ruta)?;
            let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            let (ultima_epoca, ultima_llegada): (i64, u64) = tx.query_row(
                "SELECT coalesce(max(secuencia),0)>>32,coalesce(max(llegada_ms),0)
                 FROM (SELECT max(secuencia) AS secuencia,max(llegada_ms) AS llegada_ms FROM ejecuciones
                       UNION ALL SELECT max(secuencia),max(CASE WHEN llegada_verificada=1 THEN llegada_ms END)
                                 FROM trabajos_evaluacion)",
                [], |r| Ok((r.get(0)?,r.get(1)?)),
            )?;
            let epoca: i64 = tx.query_row(
                "UPDATE epoca_inferencia SET generacion=max(generacion,?1)+1 WHERE id=1 AND max(generacion,?1)<?2
                 RETURNING generacion", rusqlite::params![ultima_epoca,i64::from(i32::MAX)], |r| r.get(0),
            ).context("No se pudo reservar una época de recepción en SQLite")?;
            // Una espera sin autorización queda conciliable al reiniciar. Las
            // barreras de llamadas posibles se conservan intactas.
            tx.execute(
                "UPDATE reservas_operaciones SET vence=0 WHERE toma_id IN (
                    SELECT toma_id FROM ejecuciones WHERE estado='pendiente' AND generacion_canal IS NULL
                )", [],
            )?;
            tx.execute(
                "UPDATE trabajos_evaluacion
                 SET estado='pendiente',toma_id=NULL,vence=NULL,ultimo_error='reinicio_sin_envio'
                 WHERE estado='en_curso' AND toma_id IN (
                    SELECT toma_id FROM ejecuciones WHERE clase='evaluacion'
                      AND estado='pendiente' AND generacion_canal IS NULL
                 )", [],
            )?;
            tx.execute(
                "UPDATE ejecuciones SET estado='resuelta',motivo='reinicio_sin_envio',fin_ms=max(llegada_ms,?1)
                 WHERE estado='pendiente' AND generacion_canal IS NULL",
                [trazas::ahora_ms()],
            )?;
            // Versiones anteriores podían persistir el fin y caer antes de
            // cerrar la toma. Si no quedó borrador, el docente decide el siguiente ciclo.
            tx.execute(
                "UPDATE trabajos_evaluacion SET estado='pendiente',toma_id=NULL,vence=NULL,
                     reintentar_desde=0,manual=1,ultimo_error='resultado_no_recuperado'
                 WHERE estado='en_curso'
                   AND EXISTS(SELECT 1 FROM ejecuciones e WHERE e.toma_id=trabajos_evaluacion.toma_id
                              AND e.clase='evaluacion' AND e.estado='resuelta' AND e.fin_ms IS NOT NULL)
                   AND NOT EXISTS(SELECT 1 FROM evaluaciones v WHERE v.entrega_id=trabajos_evaluacion.entrega_id)",
                [],
            )?;
            let hay_barrera: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM ejecuciones WHERE estado IN ('autorizada','enviando','incierta')
                     OR (estado='reservada' AND ruta IS NULL))
                 OR EXISTS(SELECT 1 FROM trabajos_evaluacion
                     WHERE estado='en_curso' AND ultimo_error IN ('ejecucion_incierta','despacho_en_curso'))",
                [], |r| r.get(0),
            )?;
            tx.commit()?;
            if hay_barrera {
                self.planificador.suspender();
            }
            self.entrada = Arc::new(EntradaHttp { epoca:Some(epoca), ultima_llegada:AtomicU64::new(ultima_llegada),
                ..EntradaHttp::default() });
        }
        Ok(self)
    }

    pub(crate) fn recibir(&self) -> Result<Llegada, ErrorApi> {
        let cupo = Arc::clone(&self.entrada.cupos).try_acquire_owned().map_err(|_| {
            ErrorApi::nuevo(StatusCode::TOO_MANY_REQUESTS, "La API agotó sus operaciones simultáneas.")
                .con_codigo("entrada_saturada")
        })?;
        let instante = Instant::now();
        let unix_ms = trazas::ahora_ms();
        let secuencia = self.siguiente_secuencia()?;
        let ultima=self.entrada.ultima_llegada.fetch_max(unix_ms,Ordering::Relaxed);
        Ok(Llegada { instante,unix_ms,secuencia,hora_confiable:unix_ms>=ultima,_cupo:Arc::new(cupo) })
    }

    pub(crate) fn siguiente_secuencia(&self) -> Result<Option<i64>, ErrorApi> {
        if let Some(epoca) = self.entrada.epoca {
            let anterior = self.entrada.secuencia.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
                .map_err(|_| ErrorApi::nuevo(StatusCode::SERVICE_UNAVAILABLE, "Se agotó la secuencia de recepciones."))?;
            Ok(Some((epoca << 32) | i64::from(anterior + 1)))
        } else {
            Ok(None)
        }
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

    pub(crate) async fn generacion_vigente(&self, esperada:u64) -> bool {
        match &self.ollama {
            Some(motor) => motor.verificar_generacion(esperada).await,
            None => false,
        }
    }

    #[cfg(feature="dobles-m02")]
    pub async fn autorizar_vector_de_doble(
        &self, agente:crate::agentes::mensajes::Agente,vector:&impl serde::Serialize,entrada_total:u32,
    ) -> Result<()> {
        let motor=self.ollama.as_ref().context("Falta configurar el motor de prueba")?;
        let generacion=motor.generacion().await.context("Falta la generación del motor de prueba")?;
        let huella=crate::agentes::autorizacion_ipc::huella_solicitud(vector)?;
        self.planificador.armar_doble(agente,huella,entrada_total,generacion)
    }

    /// Habilita el motor doble de campaña solo en compilaciones de prueba y
    /// después de acreditar los cuatro canales IPC y la generación de Ollama.
    #[cfg(feature="dobles-m02")]
    pub async fn habilitar_doble_http(&self, coste: std::time::Duration) -> Result<()> {
        ensure!(std::env::var("SIRCLE_M02_HTTP_DOBLE").as_deref() == Ok("1"),
            "El doble HTTP requiere SIRCLE_M02_HTTP_DOBLE=1.");
        let trabajadores=self.trabajadores.as_ref().context("Falta el supervisor controlado")?;
        ensure!(trabajadores.es_controlado(), "El doble HTTP requiere canales IPC controlados.");
        ensure!(trabajadores.inventario().await.len()==4, "No están disponibles los cuatro canales IPC del ensayo.");
        let motor=self.ollama.as_ref().context("Falta configurar la fixture HTTP del doble")?;
        ensure!(motor.acredita_doble_http().await, "El motor no acredita la marca HTTP de doble local.");
        let generacion=motor.generacion().await.context("El doble no publicó una generación válida")?;
        ensure!(motor.disponible().await, "El doble no acredita el modelo de ensayo esperado");
        self.planificador.habilitar_doble_http(generacion, coste)
            .map_err(|error| anyhow::anyhow!("No se pudo habilitar el planificador de doble: {error:?}"))?;
        Ok(())
    }

    pub fn con_observador(mut self, observador: trazas::Observador) -> Self {
        self.observador = Some(observador);
        self
    }

    #[cfg(feature = "dobles-m02")]
    pub async fn m02_doble_retener_activo(&self) -> Result<super::planificacion::Permiso> {
        use super::planificacion::LlegadaIa;

        self.planificador.iniciar_guardia_doble();
        self.planificador.observar_doble(true);
        tokio::time::sleep(Duration::from_millis(2)).await;
        self.planificador.observar_doble(true);

        let recibido = Instant::now();
        self.planificador.solicitar(LlegadaIa {
            secuencia: 1,
            agente: crate::agentes::mensajes::Agente::Lr,
            intento_id: "m02-doble-activo".into(),
            ejecucion_id: "m02-doble-ejecucion-activa".into(),
            recibido,
            vence: recibido + Duration::from_secs(60),
            coste: Duration::from_secs(5),
        }).await.map_err(|error| anyhow::anyhow!("No se pudo retener el permiso sintético: {error:?}"))
    }

    #[cfg(feature = "dobles-m02")]
    pub fn m02_doble_observar_recursos(&self, sana: bool) {
        self.planificador.observar_doble(sana);
    }

    #[cfg(feature = "dobles-m02")]
    pub fn m02_doble_sensor_perdido_sin_avanzar(&self) {
        self.planificador.invalidar_muestra_doble_sin_avanzar();
    }

    #[cfg(feature = "dobles-m02")]
    pub fn m02_doble_pendientes(&self) -> usize {
        self.planificador.pendientes_doble()
    }

    #[cfg(feature = "dobles-m02")]
    pub fn m02_doble_terminar_activo(&self, permiso: super::planificacion::Permiso) -> bool {
        self.planificador.fin_acreditado(permiso).is_ok()
    }

    #[cfg(feature = "dobles-m02")]
    pub async fn m02_doble_esperar_fin(&self, limite: Duration) -> bool {
        tokio::time::timeout(limite, self.planificador.esperar_fin()).await.is_ok_and(|termino| termino)
    }

    pub fn vigilar_trabajadores(&self) -> Option<tokio::task::JoinHandle<()>> {
        let supervisor = self.trabajadores.clone().filter(Supervisor::es_controlado)?;
        let planificador = self.planificador.clone();
        Some(tokio::spawn(async move {
            supervisor.vigilar(|agente, disponible| planificador.observar_canal(agente, disponible)).await;
        }))
    }

    pub fn registrar_preflight_inicializador(db: &std::path::Path) {
        if !matches!(super::recursos::registrar_cuota_init(db), Ok(true)) {
            trazas::registro("No se acreditó la cuota del inicializador. El motor conserva la protección.");
        }
    }

    pub(crate) async fn preflight_inferencia(&self, instancia: String) -> bool {
        if !super::recursos::id_instancia(&instancia) { return false; }
        let (Some(cuota), Some(base), Some(frontend)) = (cuota_inferencia(), &self.base, instancia_frontend().await)
        else { return false; };
        let adquirida = Instant::now();
        let (Some(frontend_cgroup), Some(motor_cgroup)) = tokio::join!(
            super::recursos::contadores_remotos("http://frontend:8082/_sircle/recursos/cgroup", &frontend),
            super::recursos::contadores_remotos("http://inferencia:11434/sircle/recursos/cgroup", &instancia),
        ) else { return false; };
        let ruta = base.ruta.clone();
        tokio::task::spawn_blocking(move || {
            super::recursos::cuota_init_verificada(&ruta)
                && super::recursos::espacio_sqlite(&ruta)
                && super::recursos::adquirir(adquirida, cuota, requiere_red(), &frontend_cgroup, &motor_cgroup)
                    .is_some_and(|muestra| muestra.permite_preparar(regimen_pausado()))
        }).await.unwrap_or(false)
    }

    pub fn vigilar_recursos(&self) -> tokio::task::JoinHandle<()> {
        let planificador=Arc::clone(&self.planificador);
        let app=self.clone();
        let motor=self.ollama.clone();
        let cuota = cuota_inferencia();
        let requiere_red = requiere_red();
        let pausado = regimen_pausado();
        let ruta_base = self.base.as_ref().map(|base| base.ruta.clone());
        let calibracion=std::env::var_os("SIRCLE_CALIBRACION").zip(std::env::var("SIRCLE_CALIBRACION_SHA256").ok()
            .filter(|sha|sha.len()==64 && sha.bytes().all(|b|b.is_ascii_hexdigit())))
            .zip(std::env::var("SIRCLE_ENTORNO_CALIBRADO").ok().filter(|perfil|!perfil.trim().is_empty()));
        planificador.iniciar_guardas(pausado);
        tokio::spawn(async move {
            let motor_observado = motor.clone();
            let observar=async {
                let mut reloj=tokio::time::interval(Duration::from_secs(1));
                reloj.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                loop {
                    reloj.tick().await;
                    let instancia = async {
                        let (generacion, id) = motor_observado.as_ref()?.instancia_preparada().await?;
                        planificador.generacion_requerida().is_none_or(|esperada| esperada == generacion)
                            .then_some(id)
                    };
                    let (frontend_id, motor_id) = tokio::join!(instancia_frontend(), instancia);
                    let muestra = if let (Some(cuota), Some(ruta), Some(frontend_id), Some(motor_id)) =
                        (cuota, ruta_base.clone(), frontend_id, motor_id)
                    {
                        let adquirida = Instant::now();
                        let (frontend_cgroup, motor_cgroup) = tokio::join!(
                            super::recursos::contadores_remotos("http://frontend:8082/_sircle/recursos/cgroup", &frontend_id),
                            super::recursos::contadores_remotos("http://inferencia:11434/sircle/recursos/cgroup", &motor_id),
                        );
                        match (frontend_cgroup, motor_cgroup) {
                            (Some(frontend_cgroup), Some(motor_cgroup)) => tokio::task::spawn_blocking(move || {
                                super::recursos::cuota_init_verificada(&ruta).then(|| {
                                    super::recursos::adquirir(adquirida, cuota, requiere_red, &frontend_cgroup, &motor_cgroup)
                                }).flatten()
                            }).await.ok().flatten(),
                            _ => None,
                        }
                    } else { None };
                    planificador.observar_recursos(muestra);
                }
            };
            let instalar=async {
                let (Some(((ruta,huella),entorno)),Some(motor),Some(cuota))=(calibracion,motor,cuota) else { return };
                let ruta=PathBuf::from(ruta);
                let regimen=if pausado { "pausado" } else { "ordinario" };
                let energia=if requiere_red { "red" } else { "bateria" };
                let entorno=format!("{entorno}:{energia}:{regimen}");
                loop {
                    if planificador.impedimento()==Some("calibracion_pendiente") {
                        if let Some(generacion)=motor.generacion_calibrable().await {
                            let Ok(regimen)=super::calibracion::Configuracion::leer(&ruta,&huella,&entorno,cuota+1024,generacion,trazas::ahora_ms()) else {
                                trazas::registro("La calibración local no acredita el perfil. El despacho sigue cerrado.");
                                return;
                            };
                            if let super::calibracion::Configuracion::Ensayo(ensayo)=&regimen {
                                let id=ensayo.intento_id.clone();
                                let compatible=app.consultar(move |db| Ok(db.query_row(
                                    "SELECT EXISTS(SELECT 1 FROM intentos i JOIN actividades a ON a.id=i.actividad_id
                                     WHERE i.id=?1 AND a.tipo='ensayo' AND a.habilitada=1)",[id],|r|r.get::<_,bool>(0),
                                )?)).await.unwrap_or(false);
                                if !compatible { return; }
                            }
                            if planificador.instalar_calibracion(regimen).is_ok() { return; }
                        }
                    }
                    tokio::time::sleep(Duration::from_secs(5)).await;
                }
            };
            tokio::join!(observar,instalar);
        })
    }

    pub fn cerrar_admision_inferencia(&self) {
        self.planificador.suspender();
    }

    pub async fn drenar_inferencia(&self) -> bool {
        self.cerrar_admision_inferencia();
        matches!(tokio::time::timeout(
            crate::modules::entrevista::ollama::TIEMPO_EVALUADOR+Duration::from_secs(22),
            self.planificador.esperar_fin(),
        ).await,Ok(true))
    }

    pub fn con_catalogo_ensayo(mut self) -> Self {
        self.catalogo_ensayo = Some(Arc::from(crate::modules::entrevista::catalogo::VERSION_ENSAYO));
        self
    }

    pub fn con_version_catalogo_ensayo(mut self,version:&str) -> Result<Self> {
        let base=self.base.as_ref().context("Se requiere SQLite para seleccionar un catálogo de ensayo.")?;
        let db=sqlite::abrir_existente(&base.ruta)?;
        ensure!(crate::modules::entrevista::catalogo::version_seleccionable(&db,version)?,
            "Selecciona una versión de ensayo compatible e importada.");
        self.catalogo_ensayo=Some(Arc::from(version));
        Ok(self)
    }

    pub async fn consultar<T, F>(&self, operacion: F) -> Result<T, ErrorApi>
    where
        T: Send + 'static,
        F: FnOnce(&mut Connection) -> Result<T, ErrorApi> + Send + 'static,
    {
        self.consultar_acotada(operacion, false, false).await
    }

    pub(crate) async fn consultar_lectura<T, F>(&self, operacion: F) -> Result<T, ErrorApi>
    where
        T: Send + 'static,
        F: FnOnce(&mut Connection) -> Result<T, ErrorApi> + Send + 'static,
    {
        self.consultar_acotada(operacion, false, true).await
    }

    pub(crate) async fn consultar_reservada<T, F>(&self, operacion: F) -> Result<T, ErrorApi>
    where
        T: Send + 'static,
        F: FnOnce(&mut Connection) -> Result<T, ErrorApi> + Send + 'static,
    {
        self.consultar_acotada(operacion, true, false).await
    }

    async fn consultar_acotada<T, F>(&self, operacion: F, critica: bool, lectura: bool) -> Result<T, ErrorApi>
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
        let (permiso, espera_limite) = if critica {
            (&base.reservada, ESPERA_CONEXION)
        } else if lectura {
            (&base.lecturas, ESPERA_LECTURA)
        } else {
            (&base.ordinarias, ESPERA_CONEXION)
        };
        let permiso = tokio::time::timeout(espera_limite, Arc::clone(permiso).acquire_owned()).await;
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
            #[cfg(m02_sqlite_sondeos)]
            unsafe { m02_busy_take(); m02_copias_take(); }
            let cpu_inicio = trazas::cpu_hilo_ns();
            let conexion = sqlite::abrir_existente(&base.ruta);
            let apertura_ns = trazas::nanos(inicio.elapsed());
            let cpu_apertura = trazas::cpu_hilo_ns();
            let resultado = trazas::observar_bloqueante(observacion.clone(), || {
                conexion.map_err(ErrorApi::from).and_then(|mut db| operacion(&mut db))
            });
            let cpu_fin = trazas::cpu_hilo_ns();
            #[cfg(m02_sqlite_sondeos)]
            let (sondeos, copias_sqlite) = unsafe { (Some(m02_busy_take()), Some(m02_copias_take())) };
            #[cfg(not(m02_sqlite_sondeos))]
            let (sondeos, copias_sqlite): (Option<u64>, Option<u64>) = (None, None);
            observacion.registrar("sqlite", serde_json::json!({
                "espera_admision_ns": trazas::nanos(lanzada.duration_since(espera)),
                "espera_bloqueante_ns": trazas::nanos(inicio.duration_since(lanzada)),
                "apertura_ns": apertura_ns, "total_ns": trazas::nanos(inicio.elapsed()),
                "cpu_hilo_ns": trazas::delta_cpu(cpu_apertura, cpu_fin),
                "cpu_bloqueante_ns": trazas::delta_cpu(cpu_inicio, cpu_fin),
                "sondeos_busy_callback": sondeos,
                "copias_sqlite_transient_bytes": copias_sqlite,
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
    async fn la_entrada_limita_sin_esperar_y_una_epoca_nueva_no_reutiliza_secuencia() {
        let temporal = tempfile::tempdir().unwrap();
        let ruta = temporal.path().join("epoca.sqlite");
        crate::modules::escenarios::importacion::preparar(
            &ruta, &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../dataset"),
        ).unwrap();
        let inicial = Estado::con_base(ruta.clone()).unwrap().con_epoca_persistida().unwrap();
        let entradas = (0..MAX_ENTRADAS_HTTP).map(|_| inicial.recibir().unwrap()).collect::<Vec<_>>();
        assert_eq!(inicial.recibir().err().unwrap().estado,StatusCode::TOO_MANY_REQUESTS);
        assert!(entradas.windows(2).all(|par| par[0].secuencia < par[1].secuencia && par[0].instante <= par[1].instante));
        let ultimo = entradas.last().unwrap().secuencia.unwrap();
        let reinicio = Estado::con_base(ruta).unwrap().con_epoca_persistida().unwrap();
        assert!(reinicio.recibir().unwrap().secuencia.unwrap() > ultimo);
        drop(entradas);
        assert!(inicial.recibir().is_ok());

        let retrasada = Estado {
            entrada:Arc::new(EntradaHttp { ultima_llegada:AtomicU64::new(u64::MAX),..EntradaHttp::default() }),
            ..Estado::default()
        };
        assert!(!retrasada.recibir().unwrap().hora_confiable);
    }

    #[tokio::test]
    async fn la_cancelacion_retiene_el_carril_y_la_reserva_sigue_disponible() {
        let temporal = tempfile::tempdir().unwrap();
        let ruta = temporal.path().join("test.sqlite");
        sqlite::abrir(&ruta).unwrap();
        let app = Estado {
            base: Some(Arc::new(Base {
                ruta,
                ordinarias: Arc::new(Semaphore::new(1)),
                lecturas: Arc::new(Semaphore::new(1)),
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

    #[tokio::test]
    async fn la_lectura_autorizada_tiene_cupo_aislado_del_trabajo_y_la_reserva() {
        let temporal = tempfile::tempdir().unwrap();
        let ruta = temporal.path().join("lectura.sqlite");
        sqlite::abrir(&ruta).unwrap();
        let app = Estado {
            base: Some(Arc::new(Base {
                ruta,
                ordinarias: Arc::new(Semaphore::new(1)),
                lecturas: Arc::new(Semaphore::new(1)),
                reservada: Arc::new(Semaphore::new(1)),
            })),
            ..Estado::default()
        };
        let (inicio, iniciada) = oneshot::channel();
        let (fin, terminada) = oneshot::channel();
        let clon = app.clone();
        let escritura = tokio::spawn(async move {
            clon.consultar(move |_| {
                inicio.send(()).unwrap();
                let _ = terminada.blocking_recv();
                Ok(())
            }).await
        });
        iniciada.await.unwrap();

        let lectura = tokio::time::timeout(Duration::from_millis(100), app.consultar_lectura(|db| {
            Ok(db.query_row("SELECT 1", [], |r| r.get::<_, i64>(0))?)
        })).await.unwrap().unwrap();
        assert_eq!(lectura, 1);
        assert_eq!(app.consultar_reservada(|db| Ok(db.query_row("SELECT 2", [], |r| r.get::<_, i64>(0))?))
            .await.unwrap(), 2);
        assert_eq!(app.consultar::<(), _>(|_| panic!("la lectura no debe liberar el carril de escritura"))
            .await.unwrap_err().codigo, Some("sqlite_ocupado"));

        fin.send(()).unwrap();
        escritura.await.unwrap().unwrap();
    }
}
#[cfg(m02_sqlite_sondeos)]
unsafe extern "C" {
    fn m02_busy_take() -> u64;
    fn m02_copias_take() -> u64;
}
