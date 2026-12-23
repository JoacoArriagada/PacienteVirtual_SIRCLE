#![cfg(feature = "dobles-m02")]

use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Stdio,
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::{Json, Router, extract::State, routing::{get, post}};
use reqwest::{Client, StatusCode, header};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use sircle::{
    agentes::supervisor::Supervisor,
    app::{estado::Estado, router::router},
    modules::{
        entrevista::ollama::{DIGEST_MODELO, MODELO, Ollama},
        escenarios::importacion,
        evaluacion::trabajos,
        intentos::intento,
    },
    shared::trazas::Observador,
    sqlite,
};
use tokio::{net::TcpListener, process::Command, task::JoinHandle, time::{sleep, timeout}};

const LR: &str = "lr-ensayo";
const DAN: &str = "dan-ensayo";
const LR_DICE: &str = "Empecé a notar que me faltaba el aire hace dos días.";
const DAN_DICE: &str = "Me empezó a faltar el aire hace cuatro horas, mientras trabajaba en el jardín.";
const LATENCIA_DOBLE_MS: u64 = 150;
const COSTE_DOBLE_MS: u64 = 2_000;

type Llamadas = Arc<Mutex<Vec<&'static str>>>;

async fn doble(State(llamadas): State<Llamadas>, Json(pedido): Json<Value>) -> Json<Value> {
    let criterios = &pedido["format"]["properties"]["resultados"]["properties"];
    let (agente, salida) = if let Some(criterios) = criterios.as_object() {
        let resultados: Map<_, _> = criterios.iter().map(|(id, esquema)| {
            let citas: Vec<_> = esquema["properties"]["e"]["items"]["enum"].get(0)
                .into_iter().cloned().collect();
            let juicio = if citas.is_empty() { "omision" } else { "acierto" };
            (id.clone(), json!({"a":"Se cotejó el registro.","e":citas,"j":juicio,
                "x":"El registro se limita a los actos documentados.","m":"Vincula el hallazgo con una decisión."}))
        }).collect();
        ("evaluador", json!({"resultados":resultados}))
    } else {
        let candidatos = pedido["format"]["properties"]["hecho_id"]["enum"].as_array().unwrap();
        let dan = candidatos.iter().any(|hecho| hecho == "p03-inicio");
        let (agente, hecho) = if dan { ("dan_sparks", "p03-inicio") } else { ("lr", "lr-inicio") };
        (agente, json!({"hecho_id":hecho}))
    };
    llamadas.lock().unwrap().push(agente);
    sleep(Duration::from_millis(LATENCIA_DOBLE_MS)).await;
    Json(json!({"model":MODELO,"done":true,"done_reason":"stop","prompt_eval_count":80,"eval_count":12,
        "message":{"content":salida.to_string()}}))
}

struct Banco {
    temporal: tempfile::TempDir,
    base: PathBuf,
    observaciones: PathBuf,
    origen: String,
    motor: String,
    llamadas: Llamadas,
    cliente: Client,
    supervisor: Supervisor,
    servicios: [JoinHandle<()>; 3],
}

impl Banco {
    async fn iniciar() -> Self {
        assert_eq!(std::env::var("SIRCLE_M02_HTTP_DOBLE").as_deref(), Ok("1"));
        let llamadas = Llamadas::default();
        let motor = Router::new()
            .route("/api/tags", get(|| async { Json(json!({"models":[{"name":MODELO,"digest":DIGEST_MODELO}]})) }))
            .route("/sircle/motor/preparado", get(|| async { Json(json!({"modelo":MODELO,"digest":DIGEST_MODELO,
                "generacion":"67bae062-17d1-44c5-90ba-ff31262edb99","carga_sin_generacion":true})) }))
            .route("/_sircle/ensayo/doble", get(|| async { Json(json!({"modo":"doble"})) }))
            .route("/api/chat", post(doble)).with_state(llamadas.clone());
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let motor_url = format!("http://{}", listener.local_addr().unwrap());
        let motor = tokio::spawn(async move { axum::serve(listener, motor).await.unwrap() });

        let temporal = tempfile::tempdir().unwrap();
        let base = temporal.path().join("prueba.sqlite");
        let observaciones = temporal.path().join("observador.jsonl");
        let registro = Mutex::new(fs::File::create_new(&observaciones).unwrap());
        let observador = Observador::nuevo(move |evento| {
            writeln!(registro.lock().unwrap(), "SIRCLE_OBSERVACION {evento}").unwrap();
        });
        importacion::preparar_con_material(&base, &raiz().join("datos"), true, None).unwrap();
        preparar_asignaciones(&base);
        let supervisor = Supervisor::iniciar_controlado(Path::new(env!("CARGO_BIN_EXE_sircle")), &motor_url)
            .await.unwrap();
        let estado = Estado::con_base(base.clone()).unwrap().con_epoca_persistida().unwrap()
            .con_catalogo_ensayo().con_trabajadores(supervisor.clone())
            .con_ollama(Ollama::nueva(&motor_url).unwrap()).con_observador(observador);
        estado.habilitar_doble_http(Duration::from_millis(COSTE_DOBLE_MS)).await.unwrap();
        let cola = tokio::spawn(trabajos::cola(estado.clone()));
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let origen = format!("http://{}", listener.local_addr().unwrap());
        let api = tokio::spawn(async move { axum::serve(listener, router(estado)).await.unwrap() });
        let cliente = Client::builder().no_proxy().timeout(Duration::from_secs(10)).build().unwrap();

        let marca = cliente.get(format!("{motor_url}/_sircle/ensayo/doble")).send().await.unwrap();
        assert_eq!(marca.error_for_status().unwrap().json::<Value>().await.unwrap()["modo"], "doble");
        let readiness = cliente.get(format!("{origen}/api/estado")).send().await.unwrap();
        let readiness = readiness.error_for_status().unwrap().json::<Value>().await.unwrap();
        for campo in ["base", "modelo", "despacho"] {
            assert_eq!(readiness[campo]["disponible"], true, "{readiness}");
        }
        Self { temporal, base, observaciones, origen, motor: motor_url, llamadas, cliente, supervisor,
            servicios: [cola, api, motor] }
    }

    async fn sesion(&self, identidad: &str) -> String {
        let respuesta = self.cliente.post(format!("{}/api/sesiones", self.origen))
            .json(&json!({"identidad":identidad})).send().await.unwrap();
        assert_eq!(respuesta.status(), StatusCode::CREATED);
        respuesta.headers()[header::SET_COOKIE].to_str().unwrap().split(';').next().unwrap().to_owned()
    }

    async fn abrir(&self, identidad: &str, actividad: &str) -> Alumno {
        let cookie = self.sesion(identidad).await;
        let alta = self.post("/api/intentos", &cookie, "m-alta", json!({"actividad_id":actividad})).await;
        let id = alta["intento_id"].as_str().unwrap();
        {
            let mut db = sqlite::abrir_existente(&self.base).unwrap();
            intento::resolver_pre_ensayo(&mut db, id).unwrap();
        }
        let revision = self.cliente.get(format!("{}/api/intentos/{id}", self.origen))
            .header(header::COOKIE, &cookie).send().await.unwrap().error_for_status().unwrap()
            .json::<Value>().await.unwrap()["revision"].as_i64().unwrap();
        Alumno { identidad: identidad.into(), cookie, intento: id.into(), revision }
    }

    async fn post(&self, ruta: &str, cookie: &str, clave: &str, cuerpo: Value) -> Value {
        let respuesta = self.cliente.post(format!("{}{ruta}", self.origen))
            .header(header::COOKIE, cookie).header("idempotency-key", clave)
            .json(&cuerpo).send().await.unwrap();
        let estado = respuesta.status();
        let salida = respuesta.json::<Value>().await.unwrap();
        assert_eq!(estado, StatusCode::CREATED, "{ruta}: {salida}");
        salida
    }

    async fn preparar_entrega(&self, identidad: &str) -> Alumno {
        let mut alumno = self.abrir(identidad, LR).await;
        let medicion = self.post(&format!("/api/intentos/{}/mediciones", alumno.intento), &alumno.cookie,
            "m-presion", json!({"instrumento":"presion","accion":"toma_completa"})).await;
        alumno.revision = medicion["revision"].as_i64().unwrap();
        alumno
    }

    async fn cerrar(self) {
        for tarea in self.servicios { tarea.abort(); }
        self.supervisor.apagar().await;
    }
}

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_owned()
}

fn preparar_asignaciones(base: &Path) {
    let mut db = sqlite::abrir_existente(base).unwrap();
    let tx = db.transaction().unwrap();
    tx.execute("UPDATE actividades SET habilitada=1 WHERE id=?1", [DAN]).unwrap();
    for (identidad, actividad) in [
        ("estudiante-m-dan", DAN),
        ("estudiante-m-entrega-1", LR),
        ("estudiante-m-entrega-2", LR),
        ("estudiante-m-entrega-3", LR),
    ] {
        tx.execute("INSERT INTO identidades VALUES (?1,'estudiante')", [identidad]).unwrap();
        tx.execute("INSERT INTO asignaciones VALUES (?1,?2,'docente-demo')",
            rusqlite::params![actividad, identidad]).unwrap();
    }
    tx.commit().unwrap();
}

struct Alumno {
    identidad: String,
    cookie: String,
    intento: String,
    revision: i64,
}

impl Alumno {
    fn oferta(&self, agente: &str) -> Value {
        json!({"identidad":self.identidad, "intento":self.intento,
            "sesion":self.identidad, "agente":agente, "revision":self.revision})
    }

    fn pregunta(&self, agente: &str, texto: &str) -> Value {
        let mut entrada = self.oferta(agente);
        let (hablante, respuesta) = if agente == "lr" { ("LR", LR_DICE) } else { ("Dan Sparks", DAN_DICE) };
        entrada["texto"] = json!(texto);
        entrada["esperado"] = json!({"hablante":hablante,"tipo_respuesta":"hecho","respuesta":respuesta});
        entrada
    }
}

fn ofertas_entrevista(lr: &Alumno, dan: &Alumno) -> Value {
    json!([
        {"agente":"lr",
            "rapidas":vec![lr.pregunta("lr","¿Desde cuándo le falta el aire?");10],
            "contextuales":vec![lr.pregunta("lr","¿Cuándo empezaste a notar que te faltaba el aire?");2]},
        {"agente":"dan_sparks",
            "rapidas":vec![dan.pregunta("dan_sparks","¿Cuándo empezó la falta de aire?");10],
            "contextuales":vec![dan.pregunta("dan_sparks","¿Recuerda cuándo comenzaron los síntomas respiratorios en el jardín?");2]},
    ])
}

#[tokio::test]
#[ignore = "Requiere SIRCLE_M02_HTTP_DOBLE=1"]
async fn doble_http_marca_modo_y_atiende_entrevistas_y_entrega_por_rutas_ordinarias() {
    let banco = Banco::iniciar().await;
    let lr = banco.abrir("estudiante-lr", LR).await;
    let dan = banco.abrir("estudiante-m-dan", DAN).await;
    let actores = ofertas_entrevista(&lr, &dan);
    let comprobar_turno = |alumno: &Alumno, indice: usize, clase: &'static str| {
        let banco_ref = &banco;
        let pregunta = actores[indice][clase][0].clone();
        let ruta = format!("/api/intentos/{}/turnos", alumno.intento);
        let cookie = alumno.cookie.clone();
        async move {
            let turno = banco_ref.post(&ruta, &cookie, clase, json!({"texto":pregunta["texto"]})).await;
            for campo in ["hablante", "tipo_respuesta", "respuesta"] {
                assert_eq!(turno[campo], pregunta["esperado"][campo], "{clase}: {turno}");
            }
        }
    };
    for clase in ["rapidas", "contextuales"] {
        tokio::join!(comprobar_turno(&lr, 0_usize, clase), comprobar_turno(&dan, 1_usize, clase));
    }
    let alumno = banco.preparar_entrega("estudiante-m-entrega-1").await;
    banco.post(&format!("/api/intentos/{}/entrega", alumno.intento), &alumno.cookie,
        "m-entrega", json!({"revision_esperada":alumno.revision})).await;
    timeout(Duration::from_secs(10), async {
        loop {
            let db = sqlite::abrir_existente(&banco.base).unwrap();
            let borradores: i64 = db.query_row("SELECT count(*) FROM evaluaciones", [], |fila| fila.get(0)).unwrap();
            if borradores == 1 { break; }
            sleep(Duration::from_millis(20)).await;
        }
    }).await.expect("la cola debe publicar un borrador para el docente");
    let mut llamadas = banco.llamadas.lock().unwrap().clone();
    llamadas.sort_unstable();
    assert_eq!(llamadas, ["dan_sparks", "evaluador", "lr"]);
    banco.cerrar().await;
}

#[tokio::test]
#[ignore = "Serie controlada M de 940 s. Requiere Node 24, SIRCLE_M02_HTTP_DOBLE, SIRCLE_M02_SHA y SIRCLE_M02_SALIDA."]
async fn serie_m_observada_en_tres_ventanas() {
    let revision = std::env::var("SIRCLE_M02_SHA").unwrap();
    assert!(revision.len() == 40 && revision.bytes().all(|c| c.is_ascii_hexdigit()));
    let escala_temporal: f64 = std::env::var("SIRCLE_M02_ESCALA_TIEMPO_PRUEBA")
        .map(|valor| valor.parse().expect("SIRCLE_M02_ESCALA_TIEMPO_PRUEBA debe ser numérico"))
        .unwrap_or(1.0);
    assert!(escala_temporal.is_finite() && (0.01..=1.0).contains(&escala_temporal));
    let salida = PathBuf::from(std::env::var_os("SIRCLE_M02_SALIDA").unwrap()).canonicalize().unwrap();
    assert!(salida.is_dir() && fs::read_dir(&salida).unwrap().next().is_none(),
        "Indica un directorio de evidencia vacío.");
    let banco = Banco::iniciar().await;
    assert_eq!(capturar_esquema(&banco.base, &salida), 29,
        "T090 fija como referencia el esquema SQLite user_version 29");
    let lr = banco.abrir("estudiante-lr", LR).await;
    let dan = banco.abrir("estudiante-m-dan", DAN).await;
    let mut sesiones = Map::new();
    sesiones.insert(lr.identidad.clone(), json!(lr.cookie));
    sesiones.insert(dan.identidad.clone(), json!(dan.cookie));
    let mut ventanas = Vec::new();
    for i in 1..=3 {
        let alumno = banco.preparar_entrega(&format!("estudiante-m-entrega-{i}")).await;
        sesiones.insert(alumno.identidad.clone(), json!(alumno.cookie));
        ventanas.push(json!({"actores":ofertas_entrevista(&lr, &dan),"entrega":alumno.oferta("lr")}));
    }
    let mut manifiesto = json!({"tipo":"ensayo_m_observado","revision":revision,"ventanas":ventanas,
        "servidor":banco.origen, "doble":{"healthUrl":format!("{}/_sircle/ensayo/doble", banco.motor)},
        "sesiones":sesiones, "logObservador":banco.observaciones,
        "docente":{"cookie":banco.sesion("docente-demo").await, "actividadesPorReferencia":{
            "m-1-entrega":LR,"m-2-entrega":LR,"m-3-entrega":LR}}});
    if escala_temporal < 1.0 {
        manifiesto["escalaTiempoPrueba"] = json!(escala_temporal);
    }
    if Path::new("/sys/fs/cgroup/cpu.stat").is_file() {
        manifiesto["fuentesRecursos"] = json!({"servicios":[{"nombre":"banco_m_compartido",
            "cgroup":"/sys/fs/cgroup","procesos":[std::process::id()]}],"temperatura":[],"energia":[]});
    }
    let oferta_fijada = resumen_oferta_m(&manifiesto["ventanas"], &revision);
    assert_eq!(oferta_fijada["total_entrevistas"], 72);
    assert_eq!(oferta_fijada["total_entregas"], 3);
    assert_eq!(oferta_fijada["sha256_oferta_logica"],
        "d48855427e47ec88f5b770ab21954bdfef16973e27b46fc6faa1cdeec897e1be");
    let texto_oferta = serde_json::to_string(&oferta_fijada).unwrap();
    for campo in ["texto", "respuesta", "identidad", "intento", "sesion", "cookie"] {
        assert!(!texto_oferta.contains(&format!("\"{campo}\":")),
            "la oferta pública no puede contener el campo {campo}");
    }
    guardar_json(&salida.join("oferta-fijada.json"), &oferta_fijada);
    let privado = banco.temporal.path().join("manifiesto-local.json");
    guardar_json(&privado, &manifiesto);
    let mut node = Command::new(std::env::var_os("SIRCLE_NODE").unwrap_or_else(|| "node".into()));
    node.current_dir(raiz()).arg("--experimental-strip-types")
        .arg("pruebas/capacidad/ensayo-m-observado.ts").arg("--manifiesto").arg(privado)
        .arg("--salida").arg(salida.join("medicion.json"))
        .arg("--metricas").arg(salida.join("metricas.csv"))
        .stdin(Stdio::null()).kill_on_drop(true);
    let timeout_s = if escala_temporal < 1.0 { 180 } else { 980 };
    let estado = timeout(Duration::from_secs(timeout_s), node.status()).await.unwrap().unwrap();
    fs::copy(&banco.observaciones, salida.join("observador.txt")).unwrap();
    let llamadas = banco.llamadas.lock().unwrap().clone();
    guardar_json(&salida.join("llamadas-doble.json"), &json!(llamadas));
    capturar_entregas(&banco.base, &salida);
    banco.cerrar().await;
    assert!(estado.success(), "el ejecutor M falló: {estado}");
    assert_eq!(llamadas.iter().filter(|a| **a == "lr").count(), 6);
    assert_eq!(llamadas.iter().filter(|a| **a == "dan_sparks").count(), 6);
    assert_eq!(llamadas.iter().filter(|a| **a == "evaluador").count(), 3);
    let medicion: Value = serde_json::from_slice(&fs::read(salida.join("medicion.json")).unwrap()).unwrap();
    let operaciones = medicion["resultadoCalendario"]["resultados"].as_array().unwrap();
    assert_eq!(operaciones.len(), 75);
    assert!(operaciones.iter().all(|o| o["confirmado"] == true));
    assert!(operaciones.iter().filter(|o| o["accion"] == "entrevista").all(|o| o["util"] == true));
    let observadas = medicion["observacion"]["operaciones"].as_array().unwrap();
    assert_eq!(observadas.iter().filter(|o| o["accion"] == "entrega" &&
        o["visibilidad"]["deteccionMs"].as_f64().is_some()).count(), 3);
    let metricas = fs::read_to_string(salida.join("metricas.csv")).unwrap();
    let mut lineas = metricas.lines();
    let encabezados: Vec<_> = lineas.next().unwrap().split(',').collect();
    let indice_cpu = encabezados.iter().position(|campo| *campo == "cpu_sqlite_atribuible_usec")
        .expect("el CSV debe exponer CPU SQLite atribuible");
    let indice_copias = encabezados.iter().position(|campo| *campo == "copias_bytes").unwrap();
    let indice_sondeos = encabezados.iter().position(|campo| *campo == "sondeos_internos_sqlite").unwrap();
    let indice_cpu_total = encabezados.iter().position(|campo| *campo == "cpu_atribuible_operacion_ns").unwrap();
    let filas: Vec<Vec<_>> = lineas.map(|linea| linea.split(',').collect()).collect();
    assert_eq!(filas.len(), 75, "el CSV debe conservar las 75 ofertas M");
    assert!(filas.iter().all(|fila| fila[indice_cpu].parse::<u64>().is_ok()),
        "cada operación M debe enlazar CPU de al menos una consulta SQLite");
    assert!(filas.iter().any(|fila| fila[indice_cpu].parse::<u64>().is_ok_and(|cpu| cpu > 0)),
        "la CPU de al menos una fase SQLite correlacionada debe ser observable");
    if cfg!(target_os = "linux") {
        assert!(filas.iter().all(|fila| fila[indice_cpu_total].parse::<u64>().is_ok_and(|cpu| cpu > 0)));
    }
    if cfg!(m02_sqlite_sondeos) {
        assert!(filas.iter().all(|fila| fila[indice_copias].parse::<u64>().is_ok_and(|bytes| bytes > 0)
            && fila[indice_sondeos].parse::<u64>().is_ok()));
        assert!(observadas.iter().all(|o| o["sondeosEscritor"].as_u64().is_some()
            && o["copiasSqliteTransientBytes"].as_u64().is_some()));
    } else {
        assert!(filas.iter().all(|fila| fila[indice_copias].is_empty() && fila[indice_sondeos].is_empty()),
            "un binario ordinario no debe producir ceros para señales nativas ausentes");
    }
}

fn guardar_json(path: &Path, valor: &Value) {
    let mut archivo = fs::File::create_new(path).unwrap();
    serde_json::to_writer_pretty(&mut archivo, valor).unwrap();
    writeln!(archivo).unwrap();
}

fn sha256_json(valor: &Value) -> String {
    format!("{:x}", Sha256::digest(serde_json::to_vec(valor).unwrap()))
}

fn resumen_oferta_m(ventanas: &Value, revision: &str) -> Value {
    let ventanas = ventanas.as_array().expect("M debe declarar tres ventanas");
    assert_eq!(ventanas.len(), 3);
    let mut resumen = Vec::new();
    let mut total_entrevistas = 0;
    let mut total_entregas = 0;
    for (indice, ventana) in ventanas.iter().enumerate() {
        let actores = ventana["actores"].as_array().expect("faltan actores M");
        let mut actores_resumidos = Vec::new();
        for actor in actores {
            let rapidas = actor["rapidas"].as_array().expect("faltan ofertas rápidas");
            let contextuales = actor["contextuales"].as_array().expect("faltan ofertas contextuales");
            let textos = |ofertas: &[Value]| {
                let mut valores: Vec<String> = ofertas.iter().map(|oferta| {
                    oferta["texto"].as_str().expect("la pregunta debe tener texto").to_owned()
                }).collect();
                valores.sort();
                valores
            };
            let preguntas_rapidas = textos(rapidas);
            let preguntas_contextuales = textos(contextuales);
            let mut oraculos: Vec<Value> = rapidas.iter().chain(contextuales.iter())
                .map(|oferta| oferta["esperado"].clone()).collect();
            oraculos.sort_by(|a, b| serde_json::to_vec(a).unwrap().cmp(&serde_json::to_vec(b).unwrap()));
            actores_resumidos.push(json!({
                "agente":actor["agente"],
                "rapidas":rapidas.len(),
                "contextuales":contextuales.len(),
                "sha256_preguntas_rapidas":sha256_json(&json!(preguntas_rapidas)),
                "sha256_preguntas_contextuales":sha256_json(&json!(preguntas_contextuales)),
                "sha256_oraculo":sha256_json(&json!(oraculos)),
            }));
            total_entrevistas += rapidas.len() + contextuales.len();
        }
        let entrega_agente = ventana["entrega"]["agente"].as_str().expect("falta actor de entrega");
        resumen.push(json!({
            "ventana":indice+1,
            "actores":actores_resumidos,
            "entregas":1,
            "entrega_agente":entrega_agente,
        }));
        total_entregas += 1;
    }
    let sha256_oferta_original_canonica = sha256_json(&json!(ventanas));
    let sha256_oferta_logica = sha256_json(&json!(resumen));
    json!({
        "revision":revision,
        "modo_inferencia":"doble_local",
        "sha256_oferta_original_canonica":sha256_oferta_original_canonica,
        "ventanas":resumen,
        "total_entrevistas":total_entrevistas,
        "total_entregas":total_entregas,
        "latencia_doble_ms":LATENCIA_DOBLE_MS,
        "coste_reservado_doble_ms":COSTE_DOBLE_MS,
        "saneamiento":"Sin prompts, respuestas, IDs de intento, cookies ni identidades; se conservan conteos y huellas canónicas para cotejar la oferta.",
        "sha256_oferta_logica":sha256_oferta_logica,
    })
}

fn capturar_esquema(base: &Path, salida: &Path) -> i64 {
    let db = sqlite::abrir_existente(base).unwrap();
    let user_version: i64 = db.pragma_query_value(None, "user_version", |fila| fila.get(0)).unwrap();
    let mut consulta = db.prepare(
        "SELECT type,name,tbl_name,sql FROM sqlite_master
         WHERE name NOT LIKE 'sqlite_%' ORDER BY type,name",
    ).unwrap();
    let objetos: Vec<Value> = consulta.query_map([], |fila| Ok(json!({
        "tipo": fila.get::<_, String>(0)?,
        "nombre": fila.get::<_, String>(1)?,
        "tabla": fila.get::<_, String>(2)?,
        "sql": fila.get::<_, Option<String>>(3)?,
    }))).unwrap().map(Result::unwrap).collect();
    let canonico = json!({"user_version":user_version,"objetos":objetos});
    let bytes = serde_json::to_vec(&canonico).unwrap();
    let sha256 = format!("{:x}", Sha256::digest(&bytes));
    guardar_json(&salida.join("esquema.json"), &json!({
        "user_version":user_version,"sha256_canonico":sha256,"objetos":objetos,
    }));
    user_version
}

fn capturar_entregas(base: &Path, salida: &Path) {
    let db = sqlite::abrir_existente(base).unwrap();
    let mut consulta = db.prepare(
        "SELECT id,intento_id,revision,version_rubrica,rubrica_sha256,confirmada_en,instantanea
         FROM entregas ORDER BY confirmada_en,id",
    ).unwrap();
    let filas: Vec<(String,String,i64,String,String,String,String)> = consulta.query_map([], |fila| Ok((
        fila.get(0)?, fila.get(1)?, fila.get(2)?, fila.get(3)?, fila.get(4)?, fila.get(5)?, fila.get(6)?,
    ))).unwrap().map(Result::unwrap).collect();
    assert_eq!(filas.len(), 3, "la serie M debe dejar tres entregas durables");
    let entregas: Vec<Value> = filas.iter().enumerate().map(|(indice, (entrega, intento, revision,
        version_rubrica, rubrica_sha256, confirmada_en, instantanea))| json!({
            "referencia":format!("m-{}-entrega",indice+1),
            "entrega_sha256":format!("{:x}",Sha256::digest(entrega.as_bytes())),
            "intento_sha256":format!("{:x}",Sha256::digest(intento.as_bytes())),
            "revision":revision,
            "version_rubrica":version_rubrica,
            "rubrica_sha256":rubrica_sha256,
            "confirmada_en":confirmada_en,
            "instantanea_bytes":instantanea.len(),
            "instantanea_sha256":format!("{:x}",Sha256::digest(instantanea.as_bytes())),
        })).collect();
    let bytes = serde_json::to_vec(&entregas).unwrap();
    let sha256 = format!("{:x}", Sha256::digest(&bytes));
    guardar_json(&salida.join("entregas.json"), &json!({"sha256_canonico":sha256,"entregas":entregas}));
}
