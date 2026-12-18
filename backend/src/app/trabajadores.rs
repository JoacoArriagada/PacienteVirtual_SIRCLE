use anyhow::{Result, ensure};
use tokio::io::{BufReader, stdin, stdout};

use crate::{
    agentes::{
        autorizacion_ipc::{AutorizacionLocal, CanalAutorizado},
        evaluador::inferencia,
        mensajes::{self, Agente},
        supervisor::{self, Acuse, Peticion, Supervisor},
    },
    modules::entrevista::ollama::{ErrorConFin, FinFisicoIncierto, Ollama},
    shared::{contexto, trazas},
};

pub async fn iniciar(url: &str) -> Result<Supervisor> {
    Supervisor::iniciar_controlado(&std::env::current_exe()?, url).await
}

pub async fn ejecutar(agente: Agente, url: &str, generacion: Option<String>) -> Result<()> {
    ensure!(
        generacion.as_ref().is_some_and(|valor| !valor.is_empty())
            || (cfg!(debug_assertions) && std::env::var_os(supervisor::CANAL_DE_REGRESION).as_deref() == Some("1".as_ref())),
        "El trabajador requiere un canal autorizado.",
    );
    let motor = Ollama::nueva(url)?;
    let pid = std::process::id();
    let mut entrada = BufReader::new(stdin());
    let mut salida = stdout();
    let mut control = generacion.clone().map(|marca| CanalAutorizado::nuevo(agente,pid,marca));
    let mut pendiente = None;
    supervisor::escribir(&mut salida, &Acuse::Inicio(supervisor::ficha_proceso(agente,pid,url,generacion))).await?;
    loop {
        let peticion = match supervisor::leer(&mut entrada).await {
            Ok(peticion) => peticion,
            Err(error) if error.downcast_ref::<std::io::Error>()
                .is_some_and(|io| io.kind() == std::io::ErrorKind::UnexpectedEof) => return Ok(()),
            Err(error) => return Err(error),
        };
        let respuesta = if let Some(canal) = &mut control {
            procesar_controlada(agente,pid,&motor,canal,&mut pendiente,peticion).await
        } else {
            procesar(agente,pid,&motor,peticion,None).await
        };
        let acuse = match respuesta {
            Ok(acuse) => acuse,
            Err(error) if error.is::<FinFisicoIncierto>() => Acuse::FinIncierto,
            Err(error) => Acuse::Error { mensaje: format!("{error:#}") },
        };
        supervisor::escribir(&mut salida, &acuse).await?;
    }
}

async fn procesar_controlada(
    agente: Agente, pid: u32, motor: &Ollama, canal: &mut CanalAutorizado,
    pendiente: &mut Option<Box<Peticion>>, peticion: Peticion,
) -> Result<Acuse> {
    match peticion {
        Peticion::Preparar { datos, solicitud } => {
            let cabecera = match solicitud.as_ref() {
                Peticion::Entrevistar(s) if agente != Agente::Evaluador
                    && contexto::voz_autorizada(agente,&s.cabecera.caso,&s.cabecera.hablante) => &s.cabecera,
                Peticion::Evaluar(s) if agente == Agente::Evaluador => &s.cabecera,
                _ => anyhow::bail!("El tipo de solicitud no corresponde al canal."),
            };
            let reto = canal.preparar(datos,cabecera,&solicitud,trazas::ahora_ms())?;
            *pendiente = Some(solicitud);
            Ok(Acuse::Listo(reto))
        }
        Peticion::Cancelar(reto) => {
            pendiente.take();
            let datos = reto.datos.clone();
            canal.cancelar(reto)?;
            Ok(Acuse::SinEnvio(datos))
        }
        Peticion::Autorizar(reto) => {
            let solicitud = pendiente.take().ok_or_else(|| anyhow::anyhow!("No hay una preparación pendiente."))?;
            let datos = reto.datos.clone();
            let permiso = match canal.autorizar(reto,trazas::ahora_ms()) {
                Ok(permiso) => permiso,
                Err(_) => return Ok(Acuse::SinEnvio(datos)),
            };
            let resultado = match procesar(agente,pid,motor,*solicitud,Some(permiso)).await {
                Ok(resultado) => resultado,
                Err(error) => {
                    if let Some(causa) = error.downcast_ref::<ErrorConFin>() {
                        Acuse::Error { mensaje:causa.0.into() }
                    } else if error.is::<FinFisicoIncierto>() {
                        return Err(FinFisicoIncierto.into());
                    } else {
                        return Ok(Acuse::SinEnvio(datos));
                    }
                }
            };
            Ok(Acuse::FinAutorizado { datos, resultado:Box::new(resultado) })
        }
        Peticion::Probar { operacion_id } => Ok(Acuse::Prueba { agente, pid, operacion_id }),
        _ => anyhow::bail!("Este canal requiere preparación y autorización para inferir."),
    }
}

async fn procesar(
    agente: Agente, pid: u32, motor: &Ollama, peticion: Peticion, permiso: Option<AutorizacionLocal>,
) -> Result<Acuse> {
    match peticion {
        Peticion::Probar { operacion_id } => Ok(Acuse::Prueba { agente, pid, operacion_id }),
        Peticion::Entrevistar(solicitud) => {
            ensure!(agente == solicitud.cabecera.agente
                && contexto::voz_autorizada(agente, &solicitud.cabecera.caso, &solicitud.cabecera.hablante),
                "El canal no corresponde a la entrevista");
            trazas::evento("SIRCLE_TRABAJADOR_OPERACION", &serde_json::json!({
                "pid": pid, "agente": agente.id(), "operacion_id": solicitud.cabecera.operacion_id,
                "intento_id": solicitud.cabecera.intento_id, "inicio_unix_ms": trazas::ahora_ms(),
            }));
            Ok(Acuse::Entrevista(mensajes::entrevistar_controlada(motor,solicitud,permiso).await?))
        }
        Peticion::Evaluar(solicitud) => {
            ensure!(agente == Agente::Evaluador, "El canal no corresponde al evaluador");
            Ok(Acuse::Evaluacion(inferencia::ejecutar_controlada(motor,solicitud,permiso).await?))
        }
        _ => anyhow::bail!("La trama IPC no corresponde a una operación."),
    }
}

pub async fn senal_de_cierre() {
    #[cfg(unix)]
    {
        if let Ok(mut terminar) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            tokio::select! {
                _ = terminar.recv() => {},
                _ = tokio::signal::ctrl_c() => {},
            }
            return;
        }
    }
    let _ = tokio::signal::ctrl_c().await;
}
