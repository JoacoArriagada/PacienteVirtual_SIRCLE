use axum::http::{HeaderMap, StatusCode};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde::{Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};

use crate::app::errores::ErrorApi;

const SEGUNDOS_RESERVA: u64 = 30;
const PLAZO_ENTREVISTA_MS: u64 = 40_000;

pub struct Operacion<'a> {
    identidad: &'a str,
    ambito: &'a str,
    clave: &'a str,
    huella: String,
}

impl<'a> Operacion<'a> {
    pub fn nueva(
        identidad: &'a str, ambito: &'a str, cabeceras: &'a HeaderMap,
        accion: &str, contenido: &impl Serialize,
    ) -> Result<Self, ErrorApi> {
        Self::con_clave(identidad, ambito, clave(cabeceras)?, accion, contenido)
    }

    pub(crate) fn con_clave(
        identidad: &'a str, ambito: &'a str, clave: &'a str, accion: &str, contenido: &impl Serialize,
    ) -> Result<Self, ErrorApi> {
        let cuerpo = serde_json::to_vec(contenido).map_err(ErrorApi::interno)?;
        let mut huella = Sha256::new();
        huella.update(accion.as_bytes());
        huella.update(b"\n");
        huella.update(cuerpo);
        Ok(Self { identidad, ambito, clave, huella: format!("{:x}", huella.finalize()) })
    }

    pub fn recuperar<T: DeserializeOwned>(&self, db: &Transaction<'_>) -> Result<Option<T>, ErrorApi> {
        let anterior = db.query_row(
            "SELECT huella, respuesta FROM operaciones WHERE identidad_id=?1 AND ambito=?2 AND clave=?3
             UNION ALL SELECT huella, NULL FROM reservas_operaciones WHERE identidad_id=?1 AND ambito=?2 AND clave=?3",
            params![self.identidad, self.ambito, self.clave],
            |fila| Ok((fila.get::<_, String>(0)?, fila.get::<_, Option<String>>(1)?)),
        ).optional()?;
        if let Some((huella, respuesta)) = anterior {
            if huella != self.huella {
                return Err(ErrorApi::nuevo(StatusCode::CONFLICT, "La clave ya se usó con otro contenido."));
            }
            return respuesta
                .map(|respuesta| serde_json::from_str(&respuesta).map_err(ErrorApi::interno))
                .transpose();
        }
        Ok(None)
    }

    pub(crate) fn reservar(
        &self, db: &Transaction<'_>, revision: i64, llegada_ms: u64, cabeceras: &HeaderMap,
    ) -> Result<Option<String>, ErrorApi> {
        let esperada = revision_esperada(cabeceras)?;
        let recuperacion = if let Some(valor) = cabeceras.get("x-recuperar-toma") {
            Some(valor.to_str().ok().filter(|id| id_opaco_valido(id)).ok_or_else(||
                ErrorApi::nuevo(StatusCode::UNPROCESSABLE_ENTITY, "El identificador de recuperación no es válido."))?)
        } else {
            None
        };
        let activa = db.query_row(
            "SELECT identidad_id,clave,vence>unixepoch() FROM reservas_operaciones WHERE ambito=?1 AND vence>0",
            [self.ambito], |fila| Ok((fila.get::<_, String>(0)?, fila.get::<_, String>(1)?, fila.get::<_, bool>(2)?)),
        ).optional()?;
        if let Some((identidad, clave, vigente)) = activa {
            if identidad == self.identidad && clave == self.clave && vigente && recuperacion.is_none() {
                return Ok(None);
            }
            return Err(ErrorApi::nuevo(StatusCode::CONFLICT, "El intento tiene una operación pendiente de conciliación."));
        }
        let revision_anterior = db.query_row(
            "SELECT revision FROM reservas_operaciones WHERE identidad_id=?1 AND ambito=?2 AND clave=?3",
            params![self.identidad, self.ambito, self.clave], |fila| fila.get::<_, Option<i64>>(0),
        ).optional()?.flatten();
        verificar_revision(revision, esperada)?;
        verificar_revision(revision, revision_anterior)?;
        let permiso = db.query_row(
            "SELECT e.id FROM reservas_operaciones r JOIN ejecuciones e ON r.toma_id=e.toma_id
             WHERE r.identidad_id=?1 AND r.ambito=?2 AND r.clave=?3 AND r.huella=?4 AND r.revision=?5
               AND r.vence=0 AND e.estado='resuelta'
               AND (e.motivo='fin_tras_incertidumbre' OR
                    (e.motivo='rechazo_sin_envio' AND ?6>=r.llegada_ms+?7))
               AND e.fin_ms IS NOT NULL AND e.invalidada_ms IS NULL",
            params![self.identidad, self.ambito, self.clave, self.huella, revision, llegada_ms, PLAZO_ENTREVISTA_MS],
            |fila| fila.get::<_, String>(0),
        ).optional()?;
        if recuperacion != permiso.as_deref() || (permiso.is_some() && esperada != Some(revision)) {
            return Err(ErrorApi::nuevo(StatusCode::CONFLICT, "Confirma una recuperación autorizada de esta operación.")
                .con_codigo("recuperacion_requerida"));
        }
        Ok(db.query_row(
            "INSERT INTO reservas_operaciones (identidad_id,ambito,clave,huella,toma_id,vence,revision,llegada_ms,operacion_id)
             VALUES (?1,?2,?3,?4,lower(hex(randomblob(16))),unixepoch()+?5,?6,?7,?8)
             ON CONFLICT(identidad_id,ambito,clave) DO UPDATE SET toma_id=excluded.toma_id,vence=excluded.vence,
                 revision=coalesce(reservas_operaciones.revision,excluded.revision),
                 llegada_ms=coalesce(reservas_operaciones.llegada_ms,excluded.llegada_ms)
             WHERE reservas_operaciones.vence=0 AND reservas_operaciones.huella=excluded.huella
             RETURNING toma_id",
            params![self.identidad, self.ambito, self.clave, self.huella, SEGUNDOS_RESERVA, revision, llegada_ms, self.id()],
            |fila| fila.get(0),
        ).optional()?)
    }

    pub(crate) fn renovar_reserva(db: &Connection, toma: &str) -> rusqlite::Result<bool> {
        let filas = db.execute(
            "UPDATE reservas_operaciones SET vence=unixepoch()+?2 WHERE toma_id=?1 AND vence>unixepoch()",
            params![toma, SEGUNDOS_RESERVA],
        )?;
        Ok(filas == 1)
    }

    pub(crate) fn vigente(&self, db: &Connection, toma: &str, revision: i64) -> rusqlite::Result<bool> {
        db.query_row(
            "SELECT EXISTS(SELECT 1 FROM reservas_operaciones
             WHERE toma_id=?1 AND identidad_id=?2 AND ambito=?3 AND clave=?4 AND huella=?5
               AND revision=?6 AND vence>unixepoch())",
            params![toma,self.identidad,self.ambito,self.clave,self.huella,revision], |r| r.get(0),
        )
    }

    /// La barrera se confirma antes de enviar Autorizar por el pipe. La
    /// generación de canal y la del motor pertenecen a esa ejecución.
    pub(crate) fn autorizar_ejecucion(
        &self, db: &Transaction<'_>, ejecucion: &str, toma: &str, revision: i64,
        generacion_canal: u64, generacion_motor: u64,
    ) -> Result<bool, ErrorApi> {
        if !self.vigente(db,toma,revision)? {
            return Ok(false);
        }
        let filas = db.execute(
            "UPDATE ejecuciones SET estado='enviando',generacion_canal=?5,generacion_motor=?6,ruta='inferencia'
             WHERE id=?1 AND toma_id=?2 AND intento_id=?3 AND revision=?4
               AND estado='pendiente' AND invalidada_ms IS NULL
               AND NOT EXISTS(SELECT 1 FROM ejecuciones WHERE estado IN ('enviando','autorizada','incierta'))",
            params![ejecucion,toma,self.ambito,revision,generacion_canal,generacion_motor],
        )?;
        Ok(filas==1)
    }

    pub(crate) fn registrar_ejecucion(
        db: &Transaction<'_>, toma: &str, agente: &str, secuencia: Option<i64>, en_cola: bool, recibida_ms: u64,
    ) -> Result<(String,i64,u64), ErrorApi> {
        let ejecucion = db.query_row(
            "INSERT INTO ejecuciones
             (id,operacion_id,toma_id,intento_id,revision,agente,clase,secuencia,llegada_ms,limite_ms,estado)
             SELECT lower(hex(randomblob(16))),r.operacion_id,r.toma_id,r.ambito,r.revision,?2,'entrevista',
                    coalesce(?4,(SELECT coalesce(max(secuencia),0)+1 FROM ejecuciones)),r.llegada_ms,
                    CASE WHEN ?5 AND ?6>=r.llegada_ms+?3 THEN coalesce(
                        (SELECT min(e.limite_ms) FROM ejecuciones e
                         WHERE e.intento_id=r.ambito AND e.operacion_id=r.operacion_id AND e.limite_ms>r.llegada_ms+?3),
                        ?6+?3) ELSE r.llegada_ms+?3 END,
                    CASE WHEN ?5 THEN 'pendiente' ELSE 'reservada' END
             FROM reservas_operaciones r WHERE r.toma_id=?1 RETURNING id,secuencia,limite_ms",
            params![toma, agente, PLAZO_ENTREVISTA_MS,secuencia,en_cola,recibida_ms],
            |fila| Ok((fila.get(0)?,fila.get(1)?,fila.get(2)?)),
        ).optional()?;
        ejecucion.ok_or_else(|| ErrorApi::interno("No hay una reserva que vincular a la ejecución."))
    }

    pub(crate) fn resolver_reserva(db: &mut Connection, toma: &str, fin_verificado: bool) -> rusqlite::Result<()> {
        Self::resolver_reserva_con_motivo(db,toma,fin_verificado,false)
    }

    pub(crate) fn resolver_admision_sin_envio(db: &mut Connection, toma: &str) -> rusqlite::Result<()> {
        Self::resolver_reserva_con_motivo(db,toma,true,true)
    }

    fn resolver_reserva_con_motivo(db: &mut Connection, toma: &str, fin_verificado: bool, rechazo_admision: bool) -> rusqlite::Result<()> {
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        Self::resolver_reserva_en(&tx, toma, fin_verificado, rechazo_admision)?;
        tx.commit()
    }

    pub(crate) fn resolver_reserva_en(tx: &Transaction<'_>, toma: &str, fin_verificado: bool, rechazo_admision: bool) -> rusqlite::Result<()> {
        tx.execute(
            "UPDATE ejecuciones
             SET estado=CASE WHEN ?2 THEN 'resuelta' ELSE 'incierta' END,
                 fin_ms=CASE WHEN ?2 THEN coalesce(fin_ms,max(llegada_ms,?3)) ELSE fin_ms END,
                 motivo=CASE
                     WHEN NOT ?2 THEN 'fin_no_acreditado'
                     WHEN invalidada_ms IS NOT NULL THEN 'entrega_confirmada'
                     WHEN ?4 AND estado='pendiente' AND generacion_canal IS NULL THEN 'rechazo_sin_envio'
                     WHEN estado='incierta' OR EXISTS(SELECT 1 FROM reservas_operaciones
                          WHERE toma_id=?1 AND vence>0 AND vence<=unixepoch()) THEN 'fin_tras_incertidumbre'
                     ELSE 'resultado_descartado' END
             WHERE toma_id=?1 AND estado IN ('reservada','pendiente','autorizada','enviando','finalizada','incierta')",
            params![toma, fin_verificado, crate::shared::trazas::ahora_ms(),rechazo_admision],
        )?;
        tx.execute(
            "UPDATE reservas_operaciones SET vence=CASE WHEN ?2 THEN 0 ELSE min(vence,unixepoch()) END
             WHERE toma_id=?1 AND vence>0", params![toma, fin_verificado],
        )?;
        Ok(())
    }

    pub(crate) fn registrar_fin(
        &self, db: &Transaction<'_>, toma: &str, revision: i64, ruta: &str,
    ) -> Result<(), ErrorApi> {
        let filas = db.execute(
            "UPDATE ejecuciones SET estado='finalizada',ruta=?6,fin_ms=max(llegada_ms,?7)
             WHERE toma_id=?1 AND revision=?5 AND estado IN ('reservada','enviando') AND invalidada_ms IS NULL
               AND EXISTS(SELECT 1 FROM reservas_operaciones WHERE toma_id=?1 AND identidad_id=?2
                          AND ambito=?3 AND huella=?4 AND revision=?5 AND vence>unixepoch())",
            params![toma, self.identidad, self.ambito, self.huella, revision, ruta, crate::shared::trazas::ahora_ms()],
        )?;
        if filas != 1 {
            return Err(ErrorApi::nuevo(StatusCode::SERVICE_UNAVAILABLE, "Ya no está vigente la toma de esta entrevista."));
        }
        Ok(())
    }

    pub(crate) fn confirmar_reserva(
        &self, db: &Transaction<'_>, toma: &str, respuesta: &impl Serialize,
    ) -> Result<(), ErrorApi> {
        let filas = db.execute(
            "DELETE FROM reservas_operaciones WHERE toma_id=?1 AND identidad_id=?2 AND ambito=?3 AND clave=?4
             AND huella=?5 AND vence>unixepoch()", params![toma, self.identidad, self.ambito, self.clave, self.huella],
        )?;
        if filas != 1 {
            return Err(ErrorApi::nuevo(StatusCode::SERVICE_UNAVAILABLE, "La operación venció. Reintenta con la misma clave."));
        }
        let filas = db.execute(
            "UPDATE ejecuciones SET estado='confirmada'
             WHERE toma_id=?1 AND estado='finalizada' AND fin_ms IS NOT NULL AND invalidada_ms IS NULL", [toma],
        )?;
        if filas != 1 {
            return Err(ErrorApi::interno("No hay exactamente una ejecución finalizada que confirmar."));
        }
        self.confirmar(db, respuesta)
    }

    pub fn id(&self) -> String {
        id_publico(self.identidad, self.ambito, self.clave, &self.huella)
    }

    pub fn confirmar(&self, db: &Transaction<'_>, respuesta: &impl Serialize) -> Result<(), ErrorApi> {
        let respuesta = serde_json::to_string(respuesta).map_err(ErrorApi::interno)?;
        db.execute(
            "INSERT INTO operaciones (identidad_id, ambito, clave, huella, respuesta) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![self.identidad, self.ambito, self.clave, self.huella, respuesta],
        )?;
        Ok(())
    }
}

pub(crate) fn id_publico(identidad: &str, ambito: &str, clave: &str, huella: &str) -> String {
    let mut hash = Sha256::new();
    for parte in [identidad, ambito, clave, huella] {
        hash.update((parte.len() as u64).to_be_bytes());
        hash.update(parte.as_bytes());
    }
    format!("{:x}", hash.finalize())[..32].to_owned()
}

pub(crate) fn id_opaco_valido(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub fn resolver_barrera_de_motor_parado(
    db:&mut Connection,anterior:u64,nueva:u64,fin_iso:&str,
) -> anyhow::Result<usize> {
    anyhow::ensure!(anterior!=nueva,"La generación nueva debe diferir de la anterior.");
    let tx=db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let fecha=tx.query_row("SELECT CAST(unixepoch(?1,'subsec')*1000 AS INTEGER)",[fin_iso],|r|r.get::<_,Option<u64>>(0))?
        .ok_or_else(||anyhow::anyhow!("El registro de parada carece de una fecha verificable."))?;
    anyhow::ensure!(fecha<=crate::shared::trazas::ahora_ms(),"La fecha de parada está en el futuro.");
    let barrera=tx.query_row(
        "SELECT id,toma_id FROM ejecuciones WHERE generacion_motor=?1 AND llegada_ms<=?2
         AND estado IN ('autorizada','enviando','incierta')",params![anterior,fecha],
        |r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?)),
    ).optional()?;
    let Some((ejecucion,toma))=barrera else { return Ok(0) };
    let vigente:bool=tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM reservas_operaciones WHERE toma_id=?1 AND vence>unixepoch())
             OR EXISTS(SELECT 1 FROM trabajos_evaluacion WHERE toma_id=?1 AND vence>unixepoch())",[&toma],|r|r.get(0),
    )?;
    anyhow::ensure!(!vigente,"La toma sigue vigente. Detén el backend y espera su vencimiento antes de conciliar.");
    tx.execute("UPDATE reservas_operaciones SET vence=0 WHERE toma_id=?1",[&toma])?;
    tx.execute(
        "UPDATE trabajos_evaluacion SET estado='pendiente',toma_id=NULL,vence=NULL,reintentar_desde=0,manual=1,ultimo_error='revision_tecnica'
         WHERE toma_id=?1 AND estado='en_curso' AND NOT EXISTS(SELECT 1 FROM evaluaciones WHERE entrega_id=trabajos_evaluacion.entrega_id)",[toma],
    )?;
    let actualizadas=tx.execute("UPDATE ejecuciones SET estado='resuelta',fin_ms=?2,
        motivo=CASE WHEN invalidada_ms IS NULL THEN 'fin_tras_incertidumbre' ELSE 'entrega_confirmada' END WHERE id=?1",
        params![ejecucion,fecha])?;
    tx.commit()?;
    Ok(actualizadas)
}

pub(crate) fn verificar_revision(revision: i64, esperada: Option<i64>) -> Result<(), ErrorApi> {
    if esperada.is_some_and(|valor| valor != revision) {
        return Err(ErrorApi::nuevo(StatusCode::CONFLICT, "La revisión del intento cambió. Concilia antes de continuar.")
            .con_codigo("revision_obsoleta"));
    }
    Ok(())
}

pub(crate) fn verificar_exclusion(db: &Transaction<'_>, intento: &str) -> Result<(), ErrorApi> {
    let ocupada: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM reservas_operaciones WHERE ambito=?1 AND vence>0)",
        [intento], |fila| fila.get(0),
    )?;
    if ocupada {
        return Err(ErrorApi::nuevo(StatusCode::CONFLICT, "El intento tiene una operación pendiente de conciliación."));
    }
    Ok(())
}

pub(crate) fn avanzar_revision(db: &Transaction<'_>, intento: &str, revision: i64) -> Result<(), ErrorApi> {
    let filas = db.execute(
        "UPDATE intentos SET revision=revision+1 WHERE id=?1 AND revision=?2",
        params![intento, revision],
    )?;
    if filas != 1 {
        return Err(ErrorApi::nuevo(StatusCode::CONFLICT, "La revisión del intento cambió antes de guardar."));
    }
    Ok(())
}

pub fn revision_esperada(cabeceras: &HeaderMap) -> Result<Option<i64>, ErrorApi> {
    let Some(valor) = cabeceras.get("x-revision-esperada") else { return Ok(None) };
    valor.to_str().ok()
        .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|s| s.parse().ok())
        .map(Some)
        .ok_or_else(|| ErrorApi::nuevo(StatusCode::UNPROCESSABLE_ENTITY, "Indica una revisión válida."))
}

pub fn clave(cabeceras: &HeaderMap) -> Result<&str, ErrorApi> {
    cabeceras.get("idempotency-key")
        .and_then(|clave| clave.to_str().ok())
        .filter(|clave| !clave.trim().is_empty() && clave.len() <= 128)
        .ok_or_else(|| ErrorApi::nuevo(StatusCode::UNPROCESSABLE_ENTITY, "Indica una clave de operación válida."))
}
