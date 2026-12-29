use axum::{Json, extract::{Path, Query, State}, http::{HeaderMap, StatusCode, header}, response::{IntoResponse, Response}};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    app::{errores::ErrorApi, estado::Estado},
    modules::{entrevista::{hechos, turnos}, escenarios::formal::FichaLr, evaluacion::entregas, examenes::ordenes,
        razonamiento::{evidencias, hipotesis}, valoracion::{hallazgos, mediciones}},
    shared::{autorizacion, operaciones},
    shared::ficha_aprobada::{self, Orientacion, Sugerencia},
};

use super::intento::Intento;

#[derive(Serialize)]
pub struct VistaIntento {
    #[serde(flatten)]
    intento: Intento,
    #[serde(flatten)]
    contenido: Option<SeccionesClinicas>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mediciones: Option<Vec<mediciones::Medicion>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    turnos: Option<Vec<turnos::Turno>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    exploraciones: Option<Vec<hallazgos::Exploracion>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ordenes: Option<Vec<ordenes::Orden>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    apuntes: Option<Vec<evidencias::Apunte>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    evidencias: Option<Vec<evidencias::Evidencia>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    borrador: Option<hipotesis::Borrador>,
    #[serde(skip_serializing_if = "Option::is_none")]
    entrega: Option<entregas::Acuse>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    operaciones: Vec<OperacionVista>,
}

#[derive(Serialize)]
struct OperacionVista {
    operacion_id: String,
    estado: &'static str,
    accion: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    motivo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    recuperacion_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConsultaOperacion {
    operacion_id: Option<String>,
}

pub async fn consultar_operacion(
    State(app): State<Estado>,
    Path(id): Path<String>,
    Query(consulta): Query<ConsultaOperacion>,
    cabeceras: HeaderMap,
) -> Result<Response, ErrorApi> {
    app.consultar(move |db| {
        let tx = db.transaction()?;
        let (identidad, intento) = autorizacion::intento_propio(&tx, &cabeceras, &id)?;
        autorizacion::pre_resuelto(&intento)?;
        let clave = cabeceras.contains_key("idempotency-key")
            .then(|| operaciones::clave(&cabeceras)).transpose()?;
        let identificador = consulta.operacion_id.as_deref();
        if clave.is_some() == identificador.is_some() || identificador.is_some_and(|id| !operaciones::id_opaco_valido(id)) {
            return Err(ErrorApi::nuevo(StatusCode::UNPROCESSABLE_ENTITY, "Indica solo la clave o el identificador de la operación."));
        }
        let mut acuses = tx.prepare(
            "SELECT respuesta FROM operaciones WHERE identidad_id=?1 AND ambito=?2 AND
             ((?3 IS NOT NULL AND clave=?3) OR
              (?4 IS NOT NULL AND json_extract(respuesta,'$.operacion_id')=?4)) LIMIT 2",
        )?;
        let mut filas = acuses.query(params![identidad.id, id, clave, identificador])?;
        let recuperable = clave.is_some() && intento.estado == "atencion" && intento.fase == "inicial";
        let mut propias = reservas_propias(&tx, &identidad.id, &id, clave, identificador,
            recuperable.then_some(intento.revision))?.into_iter();
        if let Some(fila) = filas.next()? {
            let texto: String = fila.get(0)?;
            if filas.next()?.is_some() || propias.next().is_some() {
                return Err(ErrorApi::nuevo(StatusCode::CONFLICT, "La operación necesita conciliación manual."));
            }
            let acuse: Value = serde_json::from_str(&texto).map_err(ErrorApi::interno)?;
            return Ok((StatusCode::OK, [(header::CACHE_CONTROL, "no-store")], Json(acuse)).into_response());
        }
        let reserva = propias.next()
            .ok_or_else(|| ErrorApi::nuevo(StatusCode::NOT_FOUND, "Operación no encontrada."))?;
        if propias.next().is_some() {
            return Err(ErrorApi::nuevo(StatusCode::CONFLICT, "La operación necesita conciliación manual."));
        }
        let cuerpo = Json(reserva);
        if cuerpo.estado == "resuelta" {
            Ok((StatusCode::OK, [(header::CACHE_CONTROL, "no-store")], cuerpo).into_response())
        } else {
            Ok((StatusCode::ACCEPTED, [(header::CACHE_CONTROL, "no-store"), (header::RETRY_AFTER, "1")], cuerpo).into_response())
        }
    }).await
}

fn reservas_propias(
    db: &Connection, identidad: &str, id: &str, clave: Option<&str>, identificador: Option<&str>,
    revision_recuperable: Option<i64>,
) -> rusqlite::Result<Vec<OperacionVista>> {
    let mut consulta = db.prepare(
        "SELECT r.operacion_id,r.vence,r.vence>unixepoch(),e.motivo,
                CASE WHEN r.revision=?5 AND r.vence=0 AND e.estado='resuelta'
                       AND (e.motivo='fin_tras_incertidumbre' OR
                            (e.motivo='rechazo_sin_envio' AND ?6>=r.llegada_ms+40000))
                       AND e.fin_ms IS NOT NULL AND e.invalidada_ms IS NULL
                     THEN e.id END
         FROM reservas_operaciones r LEFT JOIN ejecuciones e ON e.toma_id=r.toma_id
         WHERE r.identidad_id=?1 AND r.ambito=?2 AND (?3 IS NULL OR r.clave=?3)
           AND (?4 IS NULL OR r.operacion_id=?4)
         ORDER BY (r.vence>0) DESC, r.llegada_ms DESC, r.clave LIMIT 25",
    )?;
    consulta.query_map(params![identidad, id, clave, identificador, revision_recuperable,
        crate::shared::trazas::ahora_ms() as i64], |fila| {
        let vence: i64 = fila.get(1)?;
        let vigente: bool = fila.get(2)?;
        Ok(OperacionVista {
            operacion_id: fila.get(0)?,
            estado: if vigente { "en_curso" } else if vence > 0 { "incierta" } else { "resuelta" },
            accion: "entrevista",
            motivo: fila.get(3)?,
            recuperacion_id: fila.get(4)?,
        })
    })?.collect()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConsultaPaginaOperaciones {
    despues_de: Option<String>,
    limite: Option<u32>,
}

#[derive(Serialize)]
pub struct PaginaOperaciones {
    operaciones: Vec<OperacionVista>,
    siguiente: Option<String>,
}

pub async fn listar_operaciones(
    State(app): State<Estado>,
    Path(id): Path<String>,
    Query(consulta): Query<ConsultaPaginaOperaciones>,
    cabeceras: HeaderMap,
) -> Result<Json<PaginaOperaciones>, ErrorApi> {
    app.consultar(move |db| {
        let tx = db.transaction()?;
        let (identidad, intento) = autorizacion::intento_propio(&tx, &cabeceras, &id)?;
        autorizacion::pre_resuelto(&intento)?;
        let limite = consulta.limite.unwrap_or(25);
        if !(1..=100).contains(&limite) || consulta.despues_de.as_deref().is_some_and(|id| !operaciones::id_opaco_valido(id)) {
            return Err(ErrorApi::nuevo(StatusCode::UNPROCESSABLE_ENTITY, "La página de operaciones no es válida."));
        }
        let mut sql = tx.prepare(
            "WITH propias(operacion_id,vence,motivo) AS (
               SELECT r.operacion_id,r.vence,e.motivo FROM reservas_operaciones r
               LEFT JOIN ejecuciones e ON e.toma_id=r.toma_id WHERE r.identidad_id=?1 AND r.ambito=?2
               UNION ALL
               SELECT json_extract(respuesta,'$.operacion_id'),NULL,NULL FROM operaciones
               WHERE identidad_id=?1 AND ambito=?2
             )
             SELECT operacion_id,vence,coalesce(vence>unixepoch(),0),motivo FROM propias
             WHERE operacion_id IS NOT NULL AND (?3 IS NULL OR operacion_id>?3) ORDER BY operacion_id LIMIT ?4",
        )?;
        let filas = sql.query_map(params![identidad.id, id, consulta.despues_de, limite+1], |fila| {
            let vence: Option<i64> = fila.get(1)?;
            let vigente: bool = fila.get(2)?;
            let estado = match vence {
                None => "confirmada",
                Some(_) if vigente => "en_curso",
                Some(0) => "resuelta",
                Some(_) => "incierta",
            };
            Ok(OperacionVista {
                operacion_id: fila.get(0)?, estado, accion: "entrevista", motivo: fila.get(3)?, recuperacion_id: None,
            })
        })?;
        let mut operaciones = filas.collect::<rusqlite::Result<Vec<_>>>()?;
        let siguiente = if operaciones.len() > limite as usize {
            operaciones.pop();
            operaciones.last().map(|operacion| operacion.operacion_id.clone())
        } else {
            None
        };
        Ok(Json(PaginaOperaciones { operaciones, siguiente }))
    }).await
}

#[derive(Serialize)]
struct SeccionesClinicas {
    introduccion: Value,
    ficha: Value,
    indicaciones: Vec<String>,
    ayuda: Orientacion,
    sugerencias: Vec<Sugerencia>,
    respiraciones_simuladas: Option<i64>,
}

pub async fn leer(
    State(app): State<Estado>,
    Path(id): Path<String>,
    cabeceras: HeaderMap,
) -> Result<Json<VistaIntento>, ErrorApi> {
    app.consultar_lectura(move |db| {
        let tx = db.transaction()?;
        let (identidad, intento) = autorizacion::intento_propio(&tx, &cabeceras, &id)?;
        let abierto = intento.pre != "pendiente";
        let mediciones = abierto.then(|| mediciones::historico(&tx, &id, None)).transpose()?;
        let contenido = (abierto && intento.caso == "P01" && intento.fase == "inicial")
            .then(|| vista_inicial_lr(&tx, &intento, mediciones.as_deref().unwrap_or_default())).transpose()?.flatten();
        let turnos = abierto.then(|| turnos::historico(&tx, &id)).transpose()?;
        let exploraciones = abierto.then(|| hallazgos::historico(&tx, &id)).transpose()?;
        let ordenes = abierto.then(|| ordenes::historico(&tx, &id)).transpose()?;
        let apuntes = abierto.then(|| evidencias::apuntes(&tx, &id)).transpose()?;
        let evidencias = abierto.then(|| evidencias::listar(
            &tx, &id, contenido.as_ref().map(|secciones| &secciones.ayuda),
        )).transpose()?;
        let borrador = abierto.then(|| hipotesis::ultimo(&tx, &id)).transpose()?.flatten();
        let entrega = entregas::recuperar_acuse(&tx, &id)?;
        let operaciones = if abierto { reservas_propias(&tx, &identidad.id, &id, None, None, None)? } else { Vec::new() };
        Ok(Json(VistaIntento { intento, contenido, mediciones, turnos, exploraciones, ordenes, apuntes, evidencias, borrador, entrega, operaciones }))
    }).await
}

fn vista_inicial_lr(
    db: &Connection, intento: &Intento, mediciones: &[mediciones::Medicion],
) -> Result<Option<SeccionesClinicas>, ErrorApi> {
    let triaje: Option<(String, String)> = db.query_row(
        "SELECT l.valor, l.unidad FROM intentos i
         JOIN versiones_clinicas v ON v.id=i.version_caso_id AND v.estado IN ('ensayo','aprobada')
         JOIN lecturas_versionadas l ON l.version_caso_id=v.id AND l.fase=i.fase
         JOIN revisiones_fuente r ON r.id=l.revision_fuente_id
         JOIN fichas_lr_verificadas p ON p.revision_fuente_id=r.id AND p.sha256=r.sha256
         WHERE i.id=?1 AND l.instrumento='presion'",
        [&intento.intento_id],
        |fila| Ok((fila.get(0)?, fila.get(1)?)),
    ).optional()?;
    let Some((presion, unidad)) = triaje else { return Ok(None) };
    let ficha = if intento.tipo == "formal" {
        let contenido: String = db.query_row(
            "SELECT json_extract(a.contenido,'$.ficha') FROM aprobaciones_clinicas a
             JOIN intentos i ON i.version_caso_id=a.version_id WHERE i.id=?1",
            [&intento.intento_id], |fila| fila.get(0),
        )?;
        serde_json::from_str::<FichaLr>(&contenido).map_err(ErrorApi::interno)?
    } else {
        FichaLr::inicial("Servicio de urgencias. Práctica técnica con material de ensayo.", "Triaje de ensayo de LR")
    };
    let presion: Value = serde_json::from_str(&presion).map_err(ErrorApi::interno)?;
    let lectura = format!("{}/{} {unidad}", presion["sistolica"], presion["diastolica"]);
    let respiraciones_simuladas = db.query_row(
        "SELECT json_extract(l.valor, '$.frecuencia')
         FROM intentos i JOIN lecturas_versionadas l ON l.version_caso_id=i.version_caso_id AND l.fase=i.fase
         WHERE i.id=?1 AND l.instrumento='respiracion'",
        [&intento.intento_id],
        |fila| fila.get(0),
    ).optional()?;
    let ids_sugeridos = hechos::ids_lr(db, intento)?;
    Ok(Some(SeccionesClinicas {
        introduccion: json!({
            "paciente": ficha.paciente, "edad": ficha.edad, "motivo": ficha.motivo, "contexto": ficha.contexto,
        }),
        ficha: json!({
            "fuente": ficha.fuente, "fase": "inicial",
            "datos": [{ "etiqueta": "Presión inicial", "valor": lectura }],
            "hallazgos": mediciones.iter().filter(|medicion| medicion.en_ficha).collect::<Vec<_>>(),
        }),
        indicaciones: ficha.indicaciones,
        ayuda: ficha_aprobada::ORIENTACION_INICIAL_LR,
        sugerencias: ficha_aprobada::sugerencias_autorizadas(|id| ids_sugeridos.iter().any(|disponible| disponible == id)),
        respiraciones_simuladas,
    }))
}
