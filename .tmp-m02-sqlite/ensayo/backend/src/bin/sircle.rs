use std::{io::Read,net::SocketAddr, path::{Path,PathBuf}};

use clap::{Parser, Subcommand};
use sircle::{agentes::mensajes::Agente, app::{estado::Estado, router::router, trabajadores},
    modules::{entrevista::{catalogo,ollama::Ollama}, escenarios::{formal, importacion}, evaluacion::{publicacion, rubricas, trabajos}, intentos::intento}, sqlite};
use tokio::net::TcpListener;

#[derive(Parser)]
#[command(about = "Servicio local de Paciente Virtual SIRCLE")]
struct Cli {
    #[command(subcommand)]
    comando: Comando,
}

#[derive(Subcommand)]
enum Comando {
    /// Servir la API local.
    Servir {
        #[arg(long, default_value = "127.0.0.1:8081")]
        direccion: SocketAddr,
        #[arg(long)]
        db: Option<PathBuf>,
    },
    /// Migrar SQLite e importar los originales del catálogo.
    Preparar {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        fuentes: PathBuf,
        #[arg(long)]
        rubrica_ensayo: bool,
        #[arg(long)]
        actividad_formal: Option<PathBuf>,
        #[arg(long)]
        preflight_compose: bool,
    },
    /// Exportar para revisión el material clínico, educativo y la rúbrica de LR.
    MaterialFormal {
        #[arg(long)]
        db: PathBuf,
        #[arg(long, default_value = "lr-v1")]
        version_clinica: String,
        #[arg(long, default_value = "lr-educativo-v1")]
        version_instrumento: String,
        #[arg(long, default_value = "1")]
        version_rubrica: String,
    },
    /// Calcular las huellas del material formal después de editar el borrador.
    HuellasFormales {
        #[arg(long)]
        archivo: PathBuf,
    },
    /// Generar una copia consistente de SQLite, incluso con la API activa.
    Respaldar {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        destino: PathBuf,
    },
    /// Omitir el pre en un intento técnico local.
    ResolverPreEnsayo {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        intento: String,
    },
    /// Marcar el post de una entrega en una prueba local de publicación.
    ResolverPostEnsayo {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        intento: String,
        #[arg(long)]
        estado: String,
    },
    /// Cargar una rúbrica privada de ensayo con su constancia opcional.
    CargarRubricaEnsayo {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        archivo: PathBuf,
    },
    /// Seleccionar la rúbrica aprobada para nuevos intentos de ensayo.
    HabilitarRubricaEnsayo {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        rubrica_id: i64,
    },
    /// Importar una definición y su revisión clínica para seleccionar en nuevos ensayos.
    CargarCatalogoEnsayo {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        definicion: PathBuf,
        #[arg(long)]
        revisiones: PathBuf,
    },
    /// Conciliar una barrera tras verificar la parada registrada de Ollama y su nueva generación.
    ConciliarMotor {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        marca_anterior: PathBuf,
        #[arg(long)]
        inspeccion_parada: PathBuf,
        #[arg(long)]
        ollama_url: String,
    },
    #[command(hide = true)]
    Trabajador {
        #[arg(long)]
        agente: Agente,
        #[arg(long)]
        ollama_url: String,
        #[arg(long)]
        generacion_canal: Option<String>,
    },
}

#[tokio::main(worker_threads = 2)]
async fn main() -> anyhow::Result<()> {
    match Cli::parse().comando {
        Comando::Servir { direccion, db } => {
            let mut estado = db.map(Estado::con_base).transpose()?.unwrap_or_default().con_epoca_persistida()?;
            if let Ok(version)=std::env::var("SIRCLE_CATALOGO_ENSAYO") {
                if version=="1" { estado=estado.con_version_catalogo_ensayo(catalogo::VERSION_ENSAYO)?; }
                else if !version.is_empty() && version!="0" { estado=estado.con_version_catalogo_ensayo(&version)?; }
            }
            let url = std::env::var("OLLAMA_URL").unwrap_or_else(|_| "http://127.0.0.1:11434".into());
            let listener = TcpListener::bind(direccion).await?;
            let supervisor = trabajadores::iniciar(&url).await?;
            let estado = estado.con_trabajadores(supervisor.clone()).con_ollama(Ollama::nueva(&url)?);
            let estado = if std::env::var("SIRCLE_OBSERVACION_ENSAYO").as_deref() == Ok("1") {
                estado.con_observador(sircle::shared::trazas::Observador::nuevo(|e| {
                    sircle::shared::trazas::evento("SIRCLE_OBSERVACION", &e)
                }))
            } else {
                estado
            };
            let vigilar_recursos=estado.vigilar_recursos();
            let vigilar_trabajadores = estado.vigilar_trabajadores();
            let cola = tokio::spawn(trabajos::cola(estado.clone()));
            let cierre=estado.clone();
            let aviso_cierre=cierre.clone();
            println!("SIRCLE API en http://{}", listener.local_addr()?);
            let resultado = axum::serve(listener, router(estado))
                .with_graceful_shutdown(async move {
                    trabajadores::senal_de_cierre().await;
                    aviso_cierre.cerrar_admision_inferencia();
                }).await;
            if !cierre.drenar_inferencia().await {
                eprintln!("SIRCLE se detiene con una ejecución pendiente de conciliación durable.");
            }
            cola.abort();
            vigilar_recursos.abort();
            if let Some(vigilancia) = vigilar_trabajadores { vigilancia.abort(); }
            supervisor.apagar().await;
            resultado?;
        }
        Comando::Preparar { db, fuentes, rubrica_ensayo, actividad_formal, preflight_compose } => {
            let archivo_local = fuentes.join("adaptaciones/lr/actividad-formal.local.json");
            let actividad_formal = actividad_formal.or_else(|| archivo_local.is_file().then_some(archivo_local));
            let inventario = importacion::preparar_con_material(&db, &fuentes, rubrica_ensayo, actividad_formal.as_deref())?;
            if preflight_compose { Estado::registrar_preflight_inicializador(&db); }
            println!("escenario\tfuente_id\trevision_id\tversion_id\tversion\trol\truta\tsha256");
            for fila in inventario {
                println!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    fila.escenario, fila.fuente_id, fila.revision_id, fila.version_id,
                    fila.version, fila.rol, fila.ruta, fila.sha256);
            }
        }
        Comando::MaterialFormal { db, version_clinica, version_instrumento, version_rubrica } => {
            let db = sqlite::abrir_existente(db)?;
            let material = formal::borrador(&db, version_clinica, version_instrumento, version_rubrica)?;
            println!("{}", serde_json::to_string_pretty(&material)?);
        }
        Comando::HuellasFormales { archivo } => {
            println!("{}", serde_json::to_string_pretty(&formal::huellas(&archivo)?)?);
        }
        Comando::Respaldar { db, destino } => sqlite::respaldar(&db, &destino)?,
        Comando::ResolverPreEnsayo { db, intento } => {
            intento::resolver_pre_ensayo(&mut sqlite::abrir_existente(db)?, &intento)?;
            println!("Pre de ensayo resuelto para {intento}");
        }
        Comando::ResolverPostEnsayo { db, intento, estado } => {
            publicacion::resolver_post_ensayo(&mut sqlite::abrir_existente(db)?, &intento, &estado)?;
            println!("Post de ensayo {estado} para {intento}");
        }
        Comando::CargarRubricaEnsayo { db, archivo } => {
            let registro = rubricas::cargar_archivo(&mut sqlite::abrir_existente(db)?, &archivo)?;
            println!("{}", serde_json::to_string(&registro)?);
        }
        Comando::HabilitarRubricaEnsayo { db, rubrica_id } => {
            rubricas::habilitar_ensayo(&sqlite::abrir_existente(db)?, rubrica_id)?;
            println!("Rúbrica {rubrica_id} habilitada para nuevos intentos de ensayo");
        }
        Comando::CargarCatalogoEnsayo { db, definicion, revisiones } => {
            let definicion=std::fs::read_to_string(definicion)?;
            let revisiones=std::fs::read_to_string(revisiones)?;
            let mut db=sqlite::abrir_existente(db)?;
            let tx=db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            catalogo::preparar_definicion(&tx,&definicion,&revisiones)?;
            tx.commit()?;
            println!("Catálogo de ensayo importado. La selección se aplica en el próximo arranque.");
        }
        Comando::ConciliarMotor { db,marca_anterior,inspeccion_parada,ollama_url } => {
            use sha2::{Digest,Sha256};

            let anterior=leer_evidencia(&marca_anterior,4096)?;
            let inspeccion=leer_evidencia(&inspeccion_parada,131072)?;
            let (anterior_id,nueva_id,fin)=Ollama::nueva(&ollama_url)?.verificar_recuperacion(&anterior,&inspeccion).await?;
            let afectadas=sircle::shared::operaciones::resolver_barrera_de_motor_parado(
                &mut sqlite::abrir_existente(db)?,anterior_id,nueva_id,&fin,
            )?;
            println!("{}",serde_json::json!({"conciliadas":afectadas,"generacion_anterior":anterior_id,
                "generacion_nueva":nueva_id,"fin_previo":fin,"inspeccion_sha256":format!("{:x}",Sha256::digest(inspeccion.as_bytes())),
                "marca_sha256":format!("{:x}",Sha256::digest(anterior.as_bytes()))}));
        }
        Comando::Trabajador { agente, ollama_url, generacion_canal } => trabajadores::ejecutar(agente,&ollama_url,generacion_canal).await?,
    }
    Ok(())
}

fn leer_evidencia(ruta:&Path,limite:u64) -> anyhow::Result<String> {
    anyhow::ensure!(ruta.is_file(),"Se requiere un archivo local de evidencia.");
    let mut texto=String::new();
    std::fs::File::open(ruta)?.take(limite+1).read_to_string(&mut texto)?;
    anyhow::ensure!(!texto.is_empty() && texto.len() as u64<=limite,"La evidencia está vacía o excede el límite.");
    Ok(texto)
}
