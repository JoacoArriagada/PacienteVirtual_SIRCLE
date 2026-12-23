use std::{collections::HashMap, future::Future, path::{Path, PathBuf}, process::Stdio, sync::Arc, time::{Duration, Instant}};

use anyhow::{Context, Result, anyhow, ensure};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use tokio::{
    io::{AsyncBufRead, AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader},
    process::{Child, ChildStdin, ChildStdout, Command},
    sync::Mutex,
    time::timeout,
};

use crate::{app::planificacion::Permiso, modules::entrevista::ollama::{DIGEST_MODELO, Invocacion, MODELO, TIEMPO_EVALUADOR}};
use crate::shared::trazas;

use super::autorizacion_ipc::{Correlacion, Reto, VERSION_PROTOCOLO, huella_solicitud, nonce};
use super::evaluador::{inferencia::Evaluar, perfil::Propuesta};
use super::mensajes::{Agente, Pregunta, Respuesta, Solicitud};

const LIMITE_MENSAJE: u64 = 1024 * 1024;
const AGENTES: [Agente; 4] = [Agente::Lr, Agente::Nannu, Agente::DanSparks, Agente::Evaluador];
pub(crate) const CANAL_DE_REGRESION: &str = "SIRCLE_CANAL_DE_REGRESION";

pub(crate) enum Desenlace {
    SinEnvio,
    Cancelado,
    Fin(Acuse),
    Incierto,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case", tag = "tipo", content = "datos")]
pub enum Peticion {
    Probar { operacion_id: String },
    Entrevistar(Solicitud<Pregunta>),
    Evaluar(Solicitud<Evaluar>),
    Preparar { datos: Correlacion, solicitud: Box<Peticion> },
    Autorizar(Reto),
    Cancelar(Reto),
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case", tag = "tipo", content = "datos")]
pub enum Acuse {
    Inicio(ProcesoActivo),
    Prueba { agente: Agente, pid: u32, operacion_id: String },
    Entrevista(Respuesta<Invocacion>),
    Evaluacion(Respuesta<Invocacion<Propuesta>>),
    Error { mensaje: String },
    FinIncierto,
    Listo(Reto),
    SinEnvio(Correlacion),
    FinAutorizado { datos: Correlacion, resultado: Box<Acuse> },
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProcesoActivo {
    pub agente: Agente,
    pub pid: u32,
    pub canal: String,
    pub ollama: String,
    pub modelo: String,
    pub digest: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generacion: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocolo: Option<u16>,
}

#[derive(Clone)]
pub struct Supervisor {
    procesos: Arc<HashMap<Agente, Mutex<Option<Proceso>>>>,
    ejecutable: Arc<PathBuf>,
    ollama: Arc<String>,
    controlado: bool,
}

struct Proceso {
    hijo: Child,
    entrada: ChildStdin,
    salida: BufReader<ChildStdout>,
    ficha: ProcesoActivo,
    orden: u64,
}

impl Supervisor {
    pub(crate) fn es_controlado(&self) -> bool { self.controlado }

    pub async fn iniciar(ejecutable: &Path, ollama: &str) -> Result<Self> {
        ensure!(cfg!(debug_assertions), "El canal heredado solo se usa en pruebas de regresión.");
        Self::iniciar_modo(ejecutable,ollama,false).await
    }

    pub async fn iniciar_controlado(ejecutable: &Path, ollama: &str) -> Result<Self> {
        Self::iniciar_modo(ejecutable,ollama,true).await
    }

    async fn iniciar_modo(ejecutable: &Path, ollama: &str, controlado: bool) -> Result<Self> {
        let mut procesos = HashMap::new();
        for agente in AGENTES {
            let proceso = match Proceso::iniciar(ejecutable, agente, ollama, controlado).await {
                Ok(proceso) => Some(proceso),
                Err(error) if controlado => {
                    trazas::registro(&format!("Canal {} no disponible al iniciar: {error}", agente.id()));
                    None
                }
                Err(error) => return Err(error),
            };
            procesos.insert(agente, Mutex::new(proceso));
        }
        Ok(Self { procesos:Arc::new(procesos),ejecutable:Arc::new(ejecutable.into()),ollama:Arc::new(ollama.into()),controlado })
    }

    pub(crate) async fn vigilar(&self, informar: impl Fn(Agente, bool)) {
        async fn vigilar_agente(supervisor: &Supervisor, agente: Agente, informar: &impl Fn(Agente, bool)) {
            loop {
                if let Ok(mut puesto) = supervisor.procesos[&agente].try_lock() {
                    let vivo = puesto.as_mut().is_some_and(|proceso| matches!(proceso.hijo.try_wait(), Ok(None)));
                    if !vivo {
                        informar(agente, false);
                        if let Some(anterior) = puesto.take() {
                            anterior.cerrar().await;
                        }
                        *puesto = Proceso::iniciar(&supervisor.ejecutable, agente, &supervisor.ollama, true).await.ok();
                    }
                    let disponible = puesto.is_some();
                    drop(puesto);
                    informar(agente, disponible);
                }
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        }
        tokio::join!(
            vigilar_agente(self, Agente::Lr, &informar),
            vigilar_agente(self, Agente::Nannu, &informar),
            vigilar_agente(self, Agente::DanSparks, &informar),
            vigilar_agente(self, Agente::Evaluador, &informar),
        );
    }

    pub async fn inventario(&self) -> Vec<ProcesoActivo> {
        let mut fichas = Vec::new();
        for agente in AGENTES {
            if let Some(proceso) = self.procesos[&agente].lock().await.as_ref() {
                fichas.push(proceso.ficha.clone());
            }
        }
        fichas
    }

    pub async fn enviar(&self, agente: Agente, peticion: Peticion) -> Result<Acuse> {
        ensure!(!matches!(peticion, Peticion::Preparar { .. } | Peticion::Autorizar(_) | Peticion::Cancelar(_)),
            "Los mensajes del planificador no se envían por el flujo heredado.");
        ensure!(!self.controlado || matches!(peticion,Peticion::Probar { .. }),
            "Un canal controlado requiere un permiso del planificador.");
        let supervisor = self.clone();
        // Un cliente que se desconecta no interrumpe la lectura de su respuesta del canal.
        tokio::spawn(trazas::observar(trazas::observacion(), async move {
            supervisor.enviar_en_canal(agente, &peticion).await
        })).await?
    }

    async fn enviar_en_canal(&self, agente: Agente, peticion: &Peticion) -> Result<Acuse> {
        let mut puesto = self.procesos[&agente].lock().await;
        let proceso = self.proceso(agente,&mut puesto).await?;
        let espera = if agente == Agente::Evaluador { TIEMPO_EVALUADOR + Duration::from_secs(12) } else { Duration::from_secs(192) };
        let respuesta = timeout(espera, proceso.intercambiar(peticion)).await;
        let error = match respuesta {
            Ok(Ok(acuse)) => return Ok(acuse),
            Ok(Err(error)) => error,
            Err(error) => anyhow!("Se agotó el tiempo en el canal del trabajador: {error}"),
        };
        if let Some(proceso) = puesto.take() {
            proceso.cerrar().await;
        }
        Err(error)
    }

    async fn proceso<'a>(&self, agente: Agente, puesto: &'a mut Option<Proceso>) -> Result<&'a mut Proceso> {
        let repuesto = match puesto.as_mut() {
            None => true,
            Some(proceso) => proceso.hijo.try_wait()?.is_some(),
        };
        if repuesto {
            *puesto = Some(Proceso::iniciar(&self.ejecutable, agente, &self.ollama,self.controlado).await?);
        }
        puesto.as_mut().context("Falta el trabajador seleccionado")
    }

    pub(crate) async fn enviar_autorizado<F, Fut>(
        &self, permiso: &Permiso, toma: String, revision: i64, solicitud: Peticion, comprobar: F,
    ) -> Desenlace
    where
        F: FnOnce(Correlacion) -> Fut,
        Fut: Future<Output = bool>,
    {
        if !self.controlado || permiso.vence() <= Instant::now() {
            return Desenlace::Cancelado;
        }
        let agente = permiso.agente();
        let cabecera = match &solicitud {
            Peticion::Entrevistar(s) if agente != Agente::Evaluador => &s.cabecera,
            Peticion::Evaluar(s) if agente == Agente::Evaluador => &s.cabecera,
            _ => return Desenlace::SinEnvio,
        };
        if cabecera.agente != agente || cabecera.intento_id != permiso.intento_id() {
            return Desenlace::SinEnvio;
        }
        let Ok(huella) = huella_solicitud(&solicitud) else { return Desenlace::SinEnvio };
        let Ok(mut puesto) = self.procesos[&agente].try_lock() else { return Desenlace::SinEnvio };
        let Some(proceso) = puesto.as_mut() else { return Desenlace::SinEnvio };
        if !matches!(proceso.hijo.try_wait(), Ok(None)) { return Desenlace::SinEnvio; }
        let Some(generacion) = proceso.ficha.generacion.clone() else { return Desenlace::SinEnvio };
        let Some(orden_canal) = proceso.orden.checked_add(1) else { return Desenlace::SinEnvio };
        proceso.orden = orden_canal;
        let datos = Correlacion {
            ejecucion_id:permiso.ejecucion_id().into(),toma_id:toma,revision,agente,
            pid:proceso.ficha.pid,generacion,orden_canal,huella,digest:DIGEST_MODELO.into(),
            inicio_limite_ms:trazas::ahora_ms().saturating_add(
                u64::try_from(permiso.vence().saturating_duration_since(Instant::now()).as_millis()).unwrap_or(u64::MAX),
            ),
        };
        let preparo = Peticion::Preparar { datos:datos.clone(),solicitud:Box::new(solicitud) };
        let intercambio = timeout(Duration::from_secs(5), proceso.intercambiar(&preparo)).await;
        let Ok(Ok(Acuse::Listo(reto))) = intercambio else {
            if let Some(proceso) = puesto.take() {
                proceso.cerrar().await;
            }
            return Desenlace::SinEnvio;
        };
        let correlacion_valida = reto.datos == datos;
        if !correlacion_valida || Instant::now() >= permiso.vence() || !comprobar(datos.clone()).await {
            let cancelada = timeout(Duration::from_secs(5), proceso.intercambiar(&Peticion::Cancelar(reto))).await;
            if !matches!(cancelada, Ok(Ok(Acuse::SinEnvio(ref recibida))) if *recibida == datos)
                && let Some(anterior) = puesto.take()
            {
                anterior.cerrar().await;
            }
            return if correlacion_valida { Desenlace::Cancelado } else { Desenlace::SinEnvio };
        }
        let limite_ipc = if agente == Agente::Evaluador { TIEMPO_EVALUADOR+Duration::from_secs(12) } else { Duration::from_secs(192) };
        let respuesta = timeout(limite_ipc,proceso.intercambiar(&Peticion::Autorizar(reto))).await;
        match respuesta {
            Ok(Ok(Acuse::SinEnvio(r))) if r == datos => Desenlace::SinEnvio,
            Ok(Ok(Acuse::FinAutorizado { datos:r, resultado })) if r == datos => Desenlace::Fin(*resultado),
            _ => {
                if let Some(proceso) = puesto.take() {
                    proceso.cerrar().await;
                }
                Desenlace::Incierto
            }
        }
    }

    pub async fn apagar(&self) {
        for agente in AGENTES {
            if let Some(proceso) = self.procesos[&agente].lock().await.take() {
                proceso.cerrar().await;
            }
        }
    }
}

impl Proceso {
    async fn iniciar(ejecutable: &Path, agente: Agente, ollama: &str, controlado: bool) -> Result<Self> {
        let mut comando = Command::new(ejecutable);
        comando.arg("trabajador").arg("--agente").arg(agente.id()).arg("--ollama-url").arg(ollama).env_clear();
        let generacion = controlado.then(nonce).transpose()?;
        if let Some(generacion) = &generacion {
            comando.arg("--generacion-canal").arg(generacion);
        } else if cfg!(debug_assertions) {
            comando.env(CANAL_DE_REGRESION, "1");
        }
        #[cfg(windows)]
        if let Some(raiz) = std::env::var_os("SystemRoot") {
            // Winsock usa SystemRoot para cargar sus proveedores.
            comando.env("SystemRoot", raiz);
        }
        let mut hijo = comando
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit())
            .kill_on_drop(true).spawn().with_context(|| format!("No se inició {}", agente.id()))?;
        let pid = hijo.id().context("El trabajador no tiene PID")?;
        let entrada = hijo.stdin.take().context("El trabajador no tiene entrada")?;
        let mut salida = BufReader::new(hijo.stdout.take().context("El trabajador no tiene salida")?);
        let inicio: Acuse = timeout(Duration::from_secs(5), leer(&mut salida)).await
            .context("El trabajador no confirmó el canal")??;
        let Acuse::Inicio(ficha) = inicio else { return Err(anyhow!("Acuse de inicio inválido")) };
        ensure!(ficha == ficha_proceso(agente,pid,ollama,generacion), "El trabajador confirmó una identidad o configuración distintas");
        eprintln!("SIRCLE_TRABAJADOR {}", serde_json::to_string(&ficha)?);
        Ok(Self { hijo, entrada, salida, ficha, orden:0 })
    }

    async fn intercambiar(&mut self, peticion: &Peticion) -> Result<Acuse> {
        let observacion = trazas::observacion();
        let inicio = observacion.as_ref().map(|_| Instant::now());
        let cpu = observacion.as_ref().and_then(|_| trazas::cpu_proceso_ns(self.ficha.pid));
        let enviados = escribir_con_longitud(&mut self.entrada, peticion).await?;
        let acuse = leer_respuesta_unica(&mut self.salida).await;
        if let (Some(observacion), Some(inicio)) = (observacion, inicio) {
            observacion.registrar("ipc", serde_json::json!({
                "agente": self.ficha.agente, "peticion_bytes": enviados,
                "acuse_bytes": acuse.as_ref().ok().map(|(_, bytes)| *bytes),
                "cpu_trabajador_ns": cpu.and_then(|inicio| trazas::delta_cpu(
                    Some(inicio), trazas::cpu_proceso_ns(self.ficha.pid),
                )),
                "duracion_ns": trazas::nanos(inicio.elapsed()), "exito": acuse.is_ok(),
            }));
        }
        acuse.map(|(acuse, _)| acuse)
    }

    async fn cerrar(mut self) {
        let _ = self.hijo.kill().await;
    }
}

pub fn ficha_proceso(agente: Agente, pid: u32, ollama: &str, generacion: Option<String>) -> ProcesoActivo {
    let protocolo = generacion.as_ref().map(|_| VERSION_PROTOCOLO);
    ProcesoActivo {
        agente, pid, canal: format!("stdin/stdout:{}", agente.id()),
        ollama: ollama.into(), modelo: MODELO.into(), digest: DIGEST_MODELO.into(),
        generacion,protocolo,
    }
}

pub async fn escribir<W: AsyncWrite + Unpin>(salida: &mut W, mensaje: &impl Serialize) -> Result<()> {
    escribir_con_longitud(salida, mensaje).await.map(|_| ())
}

async fn escribir_con_longitud<W: AsyncWrite + Unpin>(salida: &mut W, mensaje: &impl Serialize) -> Result<usize> {
    let mut buffer = SobreIpc(Vec::new());
    serde_json::to_writer(&mut buffer, mensaje)?;
    let mut bytes = buffer.0;
    bytes.push(b'\n');
    salida.write_all(&bytes).await?;
    salida.flush().await?;
    Ok(bytes.len())
}

struct SobreIpc(Vec<u8>);

impl std::io::Write for SobreIpc {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        // Reservar un byte para el delimitador del encuadre.
        if bytes.len() >= LIMITE_MENSAJE as usize - self.0.len() {
            return Err(std::io::Error::other("El mensaje excede el límite del canal"));
        }
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

pub async fn leer<R: AsyncBufRead + Unpin, T: DeserializeOwned>(entrada: &mut R) -> Result<T> {
    leer_con_longitud(entrada).await.map(|(mensaje, _)| mensaje)
}

async fn leer_con_longitud<R: AsyncBufRead + Unpin, T: DeserializeOwned>(entrada: &mut R) -> Result<(T, usize)> {
    let mut bytes = Vec::new();
    let leidos = entrada.take(LIMITE_MENSAJE).read_until(b'\n', &mut bytes).await?;
    trazas::registrar_copia("ipc_lectura_trama", leidos);
    if leidos == 0 {
        return Err(std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "Canal cerrado").into());
    }
    ensure!(bytes.last() == Some(&b'\n'), "Mensaje sin terminador o demasiado largo");
    Ok((serde_json::from_slice(&bytes)?, leidos))
}

async fn leer_respuesta_unica<R: AsyncRead + Unpin, T: DeserializeOwned>(
    entrada: &mut BufReader<R>,
) -> Result<(T, usize)> {
    let respuesta = leer_con_longitud(entrada).await?;
    ensure!(entrada.buffer().is_empty(), "El trabajador emitió una segunda respuesta sin solicitud.");
    Ok(respuesta)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::Value;

    #[tokio::test]
    async fn rechaza_una_segunda_respuesta_en_el_mismo_intercambio() {
        let unica = b"{\"respuesta\":1}\n";
        assert_eq!(leer_respuesta_unica::<_, Value>(&mut BufReader::new(unica.as_slice())).await.unwrap().0,
            serde_json::json!({"respuesta":1}));

        let doble = b"{\"respuesta\":1}\n{\"respuesta\":2}\n";
        let error = leer_respuesta_unica::<_, Value>(&mut BufReader::new(doble.as_slice())).await.unwrap_err();
        assert!(error.to_string().contains("segunda respuesta"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn inicio_rechaza_y_cierra_un_hijo_que_no_saluda_en_cinco_segundos() {
        use std::{fs, os::unix::fs::PermissionsExt, time::{Duration, Instant}};
        use tokio::time::timeout;

        let temporal = tempfile::tempdir().unwrap();
        let ejecutable = temporal.path().join("hijo-sin-saludo.sh");
        fs::write(&ejecutable, "#!/bin/sh\nprintf '%s\\n' \"$$\" > \"${0%/*}/pid\"\nexec /bin/sleep 30\n").unwrap();
        let mut permisos = fs::metadata(&ejecutable).unwrap().permissions();
        permisos.set_mode(0o700);
        fs::set_permissions(&ejecutable, permisos).unwrap();

        let inicio = Instant::now();
        let resultado = timeout(Duration::from_secs(7), Proceso::iniciar(
            &ejecutable, Agente::Lr, "http://127.0.0.1:1", true,
        )).await.expect("el límite interno de saludo debe resolver antes de siete segundos");
        let error = resultado.err().expect("un hijo sin saludo no puede iniciar el canal");
        assert!(error.to_string().contains("El trabajador no confirmó el canal"), "{error:#}");
        assert!(inicio.elapsed() >= Duration::from_secs(5), "el límite configurado de 5 s se respetó");
        let pid = fs::read_to_string(temporal.path().join("pid")).unwrap();
        let terminado = timeout(Duration::from_secs(1), async {
            loop {
                let vivo = std::process::Command::new("/bin/kill")
                    .args(["-0", pid.trim()])
                    .status().unwrap().success();
                if !vivo { break; }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        }).await;
        assert!(terminado.is_ok(), "el hijo que excede el saludo debe cerrarse al devolver el error");
    }
}
