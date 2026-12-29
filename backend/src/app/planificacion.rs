use std::{collections::{BTreeMap, VecDeque}, sync::{Arc, Mutex}, time::{Duration, Instant}};

use serde_json::Value;
use tokio::sync::{Notify,oneshot};

use crate::{
    agentes::mensajes::Agente,
    shared::presupuesto::Presupuesto,
};
use super::{calibracion::{Configuracion,Ensayo,Regimen},recursos::{Guardia,Muestra}};

const MAX_PENDIENTES: usize = 2;
const PAUSA_ENTRE_DESPACHOS: Duration = Duration::from_secs(4);
type EventoPlanificador = (&'static str, Value);

fn emitir(eventos: Vec<EventoPlanificador>) {
    for (etapa, detalle) in eventos {
        if let Some(observacion) = crate::shared::trazas::observacion() {
            observacion.registrar(etapa, detalle);
        } else {
            crate::shared::trazas::evento("SIRCLE_PLANIFICADOR", &serde_json::json!({"etapa":etapa,"detalle":detalle}));
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DisposicionMotor {
    #[default]
    NoVerificado,
    Protegido,
    Operativo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rechazo {
    Indisponible,
    Proteccion,
    Saturacion,
    Plazo,
    IntentoOcupado,
    EntradaExcesiva,
}

#[derive(Clone, Debug)]
pub struct LlegadaIa {
    pub secuencia: i64,
    pub agente: Agente,
    pub intento_id: String,
    pub ejecucion_id: String,
    pub recibido: Instant,
    pub vence: Instant,
    pub coste: Duration,
}

#[derive(Debug)]
struct Autorizada {
    llegada: LlegadaIa,
    inicio: Instant,
    limite_inicio: Instant,
}

#[derive(Debug)]
pub struct Permiso(Arc<Autorizada>);

impl Permiso {
    pub fn ejecucion_id(&self) -> &str { &self.0.llegada.ejecucion_id }

    pub(crate) fn agente(&self) -> Agente { self.0.llegada.agente }

    pub(crate) fn vence(&self) -> Instant { self.0.limite_inicio }

    pub(crate) fn intento_id(&self) -> &str { &self.0.llegada.intento_id }
}

#[derive(Default)]
struct Coordinacion {
    colas: Colas,
    receptores: BTreeMap<String, oneshot::Sender<Result<Permiso, Rechazo>>>,
    contraste: Option<ContrasteAutorizado>,
    #[cfg(feature="dobles-m02")]
    doble_http: Option<(u64, Duration)>,
    #[cfg(feature="dobles-m02")]
    doble_planificacion_test: bool,
    regimen: Option<Arc<Regimen>>,
    ensayo: Option<Arc<Ensayo>>,
    guardia: Option<Guardia>,
    fin_incierto: bool,
    coste_excedido: bool,
}

pub(crate) struct ContrasteAutorizado {
    agente: Agente,
    huella: String,
    entrada_total: u32,
    presupuesto: Arc<Presupuesto>,
    coste: Duration,
    generacion_motor: u64,
}

pub(crate) struct ControlDespacho {
    pub(crate) entrada_total: u32,
    pub(crate) presupuesto: Arc<Presupuesto>,
    pub(crate) generacion_motor: u64,
    pub(crate) acotada: bool,
}

impl Coordinacion {
    fn avanzar(&mut self, ahora: Instant, eventos: &mut Vec<EventoPlanificador>) -> Result<(), Rechazo> {
        self.comprobar_cota_activa(ahora);
        let f=if self.guardias(ahora).is_err() || self.colas.motor==DisposicionMotor::Protegido {
            Some(Rechazo::Proteccion)
        } else if !self.calibracion_vigente() {
            self.colas.set_motor(DisposicionMotor::NoVerificado);
            Some(Rechazo::Indisponible)
        } else { None };
        if let Some(causa)=f {
            for cola in &mut self.colas.pendientes { cola.clear(); }
            self.colas.evaluacion.take();
            for (_,receptor) in std::mem::take(&mut self.receptores) {
                let _=receptor.send(Err(causa));
            }
            return Ok(());
        }
        self.receptores.retain(|id, receptor| {
            if receptor.is_closed() {
                self.colas.retirar(id);
                eventos.push(("cancelacion_espera",serde_json::json!({"ejecucion_id":id})));
                false
            } else {
                true
            }
        });
        for vencida in self.colas.retirar_vencidas(ahora) {
            eventos.push(("expiracion_espera",serde_json::json!({
                "ejecucion_id":&vencida.ejecucion_id,"clase":clase(vencida.agente),"secuencia":vencida.secuencia,
                "motivo":"plazo_inviable"
            })));
            if let Some(receptor) = self.receptores.remove(&vencida.ejecucion_id) {
                let _ = receptor.send(Err(Rechazo::Plazo));
            }
        }
        while let Some(permiso) = self.colas.elegir_con_eventos(ahora,eventos) {
            if let Some(receptor) = self.receptores.remove(permiso.ejecucion_id()) {
                match receptor.send(Ok(permiso)) {
                    Ok(()) => {
                        if let Some(activo)=&self.colas.activo {
                            eventos.push(("permiso_global_asignado",serde_json::json!({
                                "ejecucion_id":activo.llegada.ejecucion_id,"clase":clase(activo.llegada.agente),
                                "secuencia":activo.llegada.secuencia,"pendientes":self.colas.pendientes_totales()
                            })));
                        }
                        break;
                    }
                    Err(Ok(sin_entregar)) => {
                        eventos.push(("cancelacion_espera",serde_json::json!({"ejecucion_id":sin_entregar.ejecucion_id()})));
                        eventos.push(("liberacion_permiso",serde_json::json!({
                            "ejecucion_id":sin_entregar.ejecucion_id(),"clase":clase(sin_entregar.agente()),
                            "secuencia":sin_entregar.0.llegada.secuencia,"motivo":"solicitante_cancelado_antes_de_consumir"
                        })));
                        self.colas.liberar(sin_entregar)?;
                    }
                    Err(Err(error)) => return Err(error),
                }
            } else {
                eventos.push(("cancelacion_espera",serde_json::json!({"ejecucion_id":permiso.ejecucion_id()})));
                eventos.push(("liberacion_permiso",serde_json::json!({
                    "ejecucion_id":permiso.ejecucion_id(),"clase":clase(permiso.agente()),
                    "secuencia":permiso.0.llegada.secuencia,"motivo":"receptor_ausente"
                })));
                self.colas.liberar(permiso)?;
            }
        }
        Ok(())
    }

    fn comprobar_cota_activa(&mut self, ahora: Instant) {
        if self.regimen.is_some() && self.colas.activo.as_ref().is_some_and(|activo| {
            ahora.saturating_duration_since(activo.inicio) > activo.llegada.coste
        }) {
            self.coste_excedido = true;
            self.colas.set_motor(DisposicionMotor::Protegido);
        }
    }

    fn guardias(&self, ahora: Instant) -> Result<(),Rechazo> {
        if self.guardia.as_ref().and_then(|g|g.impedimento(ahora)).is_some() { Err(Rechazo::Proteccion) }
        else { Ok(()) }
    }

    fn calibracion_vigente(&self) -> bool {
        let ahora=crate::shared::trazas::ahora_ms();
        self.regimen.as_ref().is_none_or(|r|r.vigente(ahora)) && self.ensayo.as_ref().is_none_or(|e|e.vigente(ahora))
    }
}

#[derive(Default)]
pub(crate) struct Planificador {
    estado: Mutex<Coordinacion>,
    aviso: Notify,
    fin: Notify,
    trabajo: Notify,
}

impl Planificador {
    pub(crate) async fn solicitar(&self, mut llegada: LlegadaIa) -> Result<Permiso, Rechazo> {
        let vence = llegada.vence;
        let clave = llegada.ejecucion_id.clone();
        let agente = llegada.agente;
        let inicio = Instant::now();
        let (entregar, mut recibir) = oneshot::channel();
        let mut eventos=Vec::new();
        let encolado = (|| {
            let ahora = Instant::now();
            let mut estado = self.estado.lock().map_err(|_| Rechazo::Proteccion)?;
            estado.avanzar(ahora,&mut eventos)?;
            estado.guardias(ahora)?;
            if let Some(c) = &estado.contraste {
                if c.agente != llegada.agente || estado.colas.activo.is_some() {
                    return Err(Rechazo::Indisponible);
                }
                llegada.coste = c.coste;
            } else if let Some(regimen)=&estado.regimen {
                llegada.coste=regimen.coste(llegada.agente);
            } else if let Some(ensayo)=&estado.ensayo {
                if ensayo.agente!=llegada.agente || ensayo.intento_id!=llegada.intento_id || estado.colas.activo.is_some() {
                    return Err(Rechazo::Indisponible);
                }
                llegada.coste=ensayo.plazo();
            } else {
                #[cfg(feature="dobles-m02")]
                if let Some((_, coste)) = estado.doble_http
                    && (std::env::var("SIRCLE_M02_HTTP_DOBLE").as_deref() == Ok("1")
                        || estado.doble_planificacion_test)
                {
                    llegada.coste=coste;
                }
            }
            estado.colas.admitir(llegada,ahora)?;
            estado.receptores.insert(clave.clone(),entregar);
            estado.avanzar(ahora,&mut eventos)?;
            Ok(estado.colas.pendientes_totales())
        })();
        emitir(eventos);
        emitir(vec![("admision_planificador",serde_json::json!({
                "ejecucion_id":clave, "agente":agente.id(), "pendientes_totales":encolado.as_ref().ok(),
                "motivo":encolado.as_ref().err().map(Rechazo::codigo),
            }))]);
        encolado?;
        let resultado = loop {
            let proximo = {
                let estado = self.estado.lock().map_err(|_| Rechazo::Proteccion)?;
                let ahora = Instant::now();
                let siguiente = estado.colas.proximo_despacho.filter(|t| *t > ahora)
                    .unwrap_or(ahora + Duration::from_secs(1));
                if agente == Agente::Evaluador { siguiente } else { siguiente.min(vence) }
            };
            tokio::select! {
                r = &mut recibir => break r.map_err(|_| Rechazo::Proteccion)?,
                _ = tokio::time::sleep_until(proximo.into()) => {
                    let mut eventos=Vec::new();
                    let avance={
                        let mut estado=self.estado.lock().map_err(|_| Rechazo::Proteccion)?;
                        estado.avanzar(Instant::now(),&mut eventos)
                    };
                    emitir(eventos);
                    avance?;
                    if agente != Agente::Evaluador && Instant::now() >= vence {
                        break recibir.await.map_err(|_| Rechazo::Proteccion)?;
                    }
                }
                _ = self.aviso.notified() => {}
            }
        };
        emitir(vec![("salida_cola",serde_json::json!({
                "ejecucion_id":clave, "agente":agente.id(),
                "espera_ns":crate::shared::trazas::nanos(inicio.elapsed()),
                "motivo":resultado.as_ref().err().map(Rechazo::codigo),
            }))]);
        resultado
    }

    pub(crate) fn fin_acreditado(&self, permiso: Permiso) -> Result<(), Rechazo> {
        let datos=serde_json::json!({"ejecucion_id":permiso.ejecucion_id(),"clase":clase(permiso.agente()),
            "secuencia":permiso.0.llegada.secuencia});
        let mut eventos=Vec::new();
        let resultado=(|| {
            let mut estado = self.estado.lock().map_err(|_| Rechazo::Proteccion)?;
            let ahora=Instant::now();
            estado.comprobar_cota_activa(ahora);
            estado.colas.liberar(permiso)?;
            eventos.push(("liberacion_permiso",datos.clone()));
            estado.avanzar(ahora,&mut eventos)
        })();
        if let Err(causa)=resultado {
            eventos.push(("liberacion_rechazada",serde_json::json!({"detalle":datos,"motivo":causa.codigo()})));
        }
        emitir(eventos);
        resultado?;
        self.aviso.notify_one();
        self.trabajo.notify_one();
        self.fin.notify_one();
        Ok(())
    }

    pub(crate) fn suspender(&self) {
        let mut eventos=vec![("planificador_suspendido",serde_json::json!({"motivo":"proteccion_activa"}))];
        if let Ok(mut estado) = self.estado.lock() {
            estado.colas.set_motor(DisposicionMotor::Protegido);
            let _=estado.avanzar(Instant::now(),&mut eventos);
        }
        emitir(eventos);
    }

    pub(crate) fn inmovilizar(&self) {
        let mut eventos=vec![("planificador_inmovilizado",serde_json::json!({"motivo":"fin_fisico_incierto"}))];
        if let Ok(mut estado)=self.estado.lock() {
            estado.fin_incierto=true;
            estado.colas.set_motor(DisposicionMotor::Protegido);
            let _=estado.avanzar(Instant::now(),&mut eventos);
        }
        emitir(eventos);
        self.fin.notify_one();
    }

    pub(crate) async fn esperar_fin(&self) -> bool {
        loop {
            let fin=self.fin.notified();
            {
                let Ok(estado)=self.estado.lock() else { return false };
                if estado.fin_incierto { return false; }
                if estado.colas.activo.is_none() { return true; }
            }
            fin.await;
        }
    }

    pub(crate) fn consumir_control(&self, permiso: &Permiso, huella: &str, pedido:impl FnOnce()->serde_json::Value) -> Result<ControlDespacho, Rechazo> {
        let mut estado = self.estado.lock().map_err(|_| Rechazo::Proteccion)?;
        estado.guardias(Instant::now())?;
        estado.colas.comprobar_motor()?;
        if !estado.colas.activo.as_ref().is_some_and(|activo| Arc::ptr_eq(activo,&permiso.0))
            || permiso.vence() <= Instant::now()
        {
            return Err(Rechazo::Proteccion);
        }
        if let Some(regimen)=estado.regimen.clone() {
            drop(estado);
            if !regimen.vigente(crate::shared::trazas::ahora_ms()) { return Err(Rechazo::Indisponible); }
            let presupuesto=regimen.presupuesto(permiso.agente(),&pedido()).map_err(rechazo_presupuesto)?;
            return Ok(ControlDespacho { entrada_total:presupuesto.entrada(),presupuesto:Arc::new(presupuesto),
                generacion_motor:regimen.generacion,acotada:true });
        }
        if let Some(ensayo)=estado.ensayo.clone() {
            if ensayo.agente!=permiso.agente() || ensayo.intento_id!=permiso.intento_id() || ensayo.huella!=huella
                || !estado.calibracion_vigente() { return Err(Rechazo::Indisponible); }
            estado.colas.set_motor(DisposicionMotor::NoVerificado);
            drop(estado);
            let presupuesto=ensayo.presupuesto(&pedido()).map_err(rechazo_presupuesto)?;
            return Ok(ControlDespacho { entrada_total:presupuesto.entrada(),presupuesto:Arc::new(presupuesto),
                generacion_motor:ensayo.generacion,acotada:true });
        }
        #[cfg(feature="dobles-m02")]
        if let Some((generacion_motor, _))=estado.doble_http.filter(|_| {
            std::env::var("SIRCLE_M02_HTTP_DOBLE").as_deref() == Ok("1")
        }) {
            use crate::shared::presupuesto::{self,Clase};
            let clase=if permiso.agente()==Agente::Evaluador { Clase::Evaluacion } else { Clase::Entrevista };
            let ventana=if permiso.agente()==Agente::Evaluador { 4096 } else { 2048 };
            let presupuesto=presupuesto::comprobar(clase,Some(ventana),32,Some(80)).map_err(rechazo_presupuesto)?;
            let _solicitud_doble=pedido();
            return Ok(ControlDespacho { entrada_total:80,presupuesto:Arc::new(presupuesto),generacion_motor,acotada:false });
        }
        let valido = estado.contraste.as_ref().is_some_and(|c| c.agente==permiso.agente() && c.huella==huella);
        if !valido {
            return Err(Rechazo::Indisponible);
        }
        let contraste = estado.contraste.take().ok_or(Rechazo::Indisponible)?;
        estado.colas.set_motor(DisposicionMotor::NoVerificado);
        Ok(ControlDespacho {
            entrada_total:contraste.entrada_total,presupuesto:contraste.presupuesto,generacion_motor:contraste.generacion_motor,acotada:false,
        })
    }

    pub(crate) fn control_disponible(&self, agente: Agente) -> bool {
        self.estado.lock().is_ok_and(|estado| estado.guardias(Instant::now()).is_ok() && estado.colas.comprobar_motor().is_ok()
            && (agente != Agente::Evaluador || estado.colas.evaluador_disponible)
            && (estado.contraste.as_ref().is_some_and(|c| c.agente==agente)
                || estado.regimen.is_some() || estado.ensayo.as_ref().is_some_and(|e|e.agente==agente)
                || {
                    #[cfg(feature="dobles-m02")]
                    { estado.doble_http.is_some()
                        && std::env::var("SIRCLE_M02_HTTP_DOBLE").as_deref() == Ok("1") }
                    #[cfg(not(feature="dobles-m02"))]
                    { false }
                })
            && estado.calibracion_vigente())
    }

    #[cfg(feature="dobles-m02")]
    pub(crate) fn habilitar_doble_http(&self, generacion:u64, coste:Duration) -> Result<(),Rechazo> {
        if std::env::var("SIRCLE_M02_HTTP_DOBLE").as_deref() != Ok("1") {
            return Err(Rechazo::Indisponible);
        }
        if coste.is_zero() || coste >= Duration::from_secs(40) {
            return Err(Rechazo::Plazo);
        }
        let mut estado=self.estado.lock().map_err(|_|Rechazo::Proteccion)?;
        if estado.guardia.is_some() || estado.fin_incierto || estado.coste_excedido
            || estado.colas.activo.is_some() || estado.contraste.is_some()
            || estado.regimen.is_some() || estado.ensayo.is_some()
            || estado.colas.motor==DisposicionMotor::Protegido
        {
            return Err(Rechazo::Proteccion);
        }
        estado.doble_http=Some((generacion, coste));
        estado.colas.set_motor(DisposicionMotor::Operativo);
        self.aviso.notify_one();
        self.trabajo.notify_one();
        Ok(())
    }

    pub(crate) fn disponible_para_reactivar(&self) -> bool {
        self.estado.lock().is_ok_and(|estado| estado.guardias(Instant::now()).is_ok() && estado.colas.comprobar_motor().is_ok()
            && estado.colas.evaluador_disponible && estado.ensayo.is_none() && estado.calibracion_vigente()
            && (estado.regimen.is_some() || cfg!(feature="dobles-m02")
                && estado.contraste.as_ref().is_some_and(|c|c.agente==Agente::Evaluador)))
    }

    pub(crate) fn autorizar_canal(&self, permiso:&Permiso) -> bool {
        let ahora=Instant::now();
        self.estado.lock().is_ok_and(|estado| estado.guardias(ahora).is_ok()
            && estado.colas.motor!=DisposicionMotor::Protegido && permiso.vence()>ahora
            && estado.calibracion_vigente()
            && estado.colas.activo.as_ref().is_some_and(|activo| Arc::ptr_eq(activo,&permiso.0)))
    }

    pub(crate) fn iniciar_guardas(&self, pausado: bool) {
        if let Ok(mut estado)=self.estado.lock() {
            estado.guardia=Some(Guardia::nueva(pausado));
            estado.colas.pausa=if pausado { PAUSA_ENTRE_DESPACHOS } else { Duration::ZERO };
        }
    }

    #[cfg(feature = "dobles-m02")]
    pub(crate) fn iniciar_guardia_doble(&self) {
        self.iniciar_guardas(false);
        if let Ok(mut estado) = self.estado.lock() {
            estado.colas.set_motor(DisposicionMotor::Operativo);
            estado.doble_http = Some((1, Duration::from_secs(1)));
            estado.doble_planificacion_test = true;
        }
    }

    #[cfg(feature = "dobles-m02")]
    pub(crate) fn observar_doble(&self, sana: bool) {
        let muestra = sana.then(|| super::recursos::Muestra::sana_para_doble(Instant::now()));
        self.observar_recursos(muestra);
    }

    #[cfg(feature = "dobles-m02")]
    pub(crate) fn invalidar_muestra_doble_sin_avanzar(&self) {
        if let Ok(mut estado) = self.estado.lock()
            && let Some(guardia) = &mut estado.guardia
        {
            guardia.observar(None, Instant::now());
        }
    }

    #[cfg(feature = "dobles-m02")]
    pub(crate) fn pendientes_doble(&self) -> usize {
        self.estado.lock().map(|estado| estado.colas.pendientes_totales()).unwrap_or(0)
    }

    pub(crate) fn observar_recursos(&self, muestra: Option<Muestra>) {
        let mut eventos=Vec::new();
        if let Ok(mut estado)=self.estado.lock() {
            let ahora=Instant::now();
            if let Some(guardia)=&mut estado.guardia { guardia.observar(muestra,ahora); }
            let _=estado.avanzar(ahora,&mut eventos);
            self.aviso.notify_one();
        }
        emitir(eventos);
    }

    pub(crate) fn generacion_requerida(&self) -> Option<u64> {
        let estado = self.estado.lock().ok()?;
        estado.regimen.as_ref().map(|r| r.generacion)
            .or_else(|| estado.ensayo.as_ref().map(|e| e.generacion))
    }

    pub(crate) fn impedimento(&self) -> Option<&'static str> {
        let Ok(estado)=self.estado.lock() else { return Some("proteccion_activa") };
        estado.guardia.as_ref().and_then(|g|g.impedimento(Instant::now())).or(match estado.colas.motor {
            DisposicionMotor::Operativo if estado.ensayo.is_some() => Some("ensayo_restringido"),
            DisposicionMotor::Operativo => None,
            DisposicionMotor::NoVerificado => Some("calibracion_pendiente"),
            DisposicionMotor::Protegido if estado.coste_excedido && !estado.fin_incierto => Some("recalibracion_requerida"),
            DisposicionMotor::Protegido => Some("conciliacion_pendiente"),
        })
    }

    pub(crate) fn avisar_trabajo(&self) { self.trabajo.notify_one(); }

    pub(crate) fn observar_canal(&self, agente: Agente, disponible: bool) {
        let mut eventos=Vec::new();
        if let Ok(mut estado) = self.estado.lock() {
            if estado.colas.canal(agente, disponible).is_some() {
                eventos.push(("estado_canal",serde_json::json!({"agente":agente.id(),"disponible":disponible,
                    "pendientes":estado.colas.pendientes_totales()})));
            }
            let _ = estado.avanzar(Instant::now(),&mut eventos);
        }
        emitir(eventos);
    }

    pub(crate) fn intento_evaluacion_ensayo(&self) -> Option<String> {
        let estado = self.estado.lock().ok()?;
        estado.ensayo.as_ref().map(|ensayo| ensayo.intento_id.clone())
    }

    pub(crate) fn instalar_calibracion(&self,configuracion:Configuracion) -> Result<(),Rechazo> {
        let mut estado=self.estado.lock().map_err(|_|Rechazo::Proteccion)?;
        if estado.guardia.is_none() || estado.colas.motor==DisposicionMotor::Protegido || estado.fin_incierto
            || estado.colas.activo.is_some() || estado.contraste.is_some() || estado.regimen.is_some() || estado.ensayo.is_some() {
            return Err(Rechazo::Proteccion);
        }
        estado.guardias(Instant::now())?;
        match configuracion {
            Configuracion::Ordinaria(regimen) => estado.regimen=Some(Arc::new(regimen)),
            Configuracion::Ensayo(ensayo) => estado.ensayo=Some(Arc::new(ensayo)),
        }
        estado.colas.set_motor(DisposicionMotor::Operativo);
        self.aviso.notify_one();
        self.trabajo.notify_one();
        Ok(())
    }

    #[cfg(feature="dobles-m02")]
    pub(crate) fn armar_doble(&self, agente:Agente,huella:String,entrada_total:u32,generacion_motor:u64) -> anyhow::Result<()> {
        use crate::shared::presupuesto::{self,Clase};

        let (clase,ventana)=if agente==Agente::Evaluador { (Clase::Evaluacion,4096) } else { (Clase::Entrevista,2048) };
        let presupuesto=presupuesto::comprobar(clase,Some(ventana),32,Some(entrada_total))
            .map_err(|error| anyhow::anyhow!("Presupuesto del doble inválido: {error:?}"))?;
        let mut estado=self.estado.lock().map_err(|_| anyhow::anyhow!("Planificador no verificable"))?;
        anyhow::ensure!(estado.colas.activo.is_none() && estado.contraste.is_none() && !estado.fin_incierto
            && estado.colas.motor!=DisposicionMotor::Protegido && estado.guardia.is_none(),"El planificador no admite el control de doble");
        estado.contraste=Some(ContrasteAutorizado { agente,huella,entrada_total,presupuesto:Arc::new(presupuesto),
            coste:Duration::from_secs(35),generacion_motor });
        estado.colas.set_motor(DisposicionMotor::Operativo);
        self.aviso.notify_one();
        self.trabajo.notify_one();
        Ok(())
    }

    pub(crate) async fn esperar_trabajo(&self) {
        let _ = tokio::time::timeout(Duration::from_secs(1),self.trabajo.notified()).await;
    }
}

fn rechazo_presupuesto(error: crate::shared::presupuesto::ErrorPresupuesto) -> Rechazo {
    if error==crate::shared::presupuesto::ErrorPresupuesto::EntradaExcesiva { Rechazo::EntradaExcesiva }
    else { Rechazo::Indisponible }
}

impl Rechazo {
    pub(crate) fn codigo(&self) -> &'static str {
        match self {
            Self::Indisponible => "planificador_no_habilitado",
            Self::Proteccion => "proteccion_activa",
            Self::Saturacion => "cola_saturada",
            Self::Plazo => "plazo_inviable",
            Self::IntentoOcupado => "intento_ocupado",
            Self::EntradaExcesiva => "reformular_entrevista",
        }
    }
}

#[derive(Debug)]
pub struct Colas {
    pendientes: [VecDeque<LlegadaIa>;3],
    evaluacion: Option<LlegadaIa>,
    activo: Option<Arc<Autorizada>>,
    canales: [bool;3],
    evaluador_disponible: bool,
    motor: DisposicionMotor,
    clase_anterior: Option<Agente>,
    pausa: Duration,
    proximo_despacho: Option<Instant>,
}

impl Default for Colas {
    fn default() -> Self {
        Self {
            pendientes:Default::default(),evaluacion:None,activo:None,canales:[true;3],evaluador_disponible:true,
            motor:DisposicionMotor::NoVerificado,clase_anterior:None,pausa:Duration::ZERO,proximo_despacho:None,
        }
    }
}

impl Colas {
    pub fn set_motor(&mut self, estado: DisposicionMotor) { self.motor = estado; }

    pub fn canal(&mut self, agente: Agente, operativo: bool) -> Option<bool> {
        if let Some(posicion) = posicion(agente) {
            let cambio=(self.canales[posicion]!=operativo).then_some(operativo);
            self.canales[posicion] = operativo;
            cambio
        } else {
            let cambio=(self.evaluador_disponible!=operativo).then_some(operativo);
            self.evaluador_disponible = operativo;
            cambio
        }
    }

    fn pendientes_totales(&self) -> usize {
        self.pendientes.iter().map(VecDeque::len).sum::<usize>()
            + usize::from(self.evaluacion.is_some())
    }

    pub fn admitir(&mut self, llegada: LlegadaIa, ahora: Instant) -> Result<(), Rechazo> {
        self.comprobar_motor()?;
        let restante = match &self.activo {
            Some(activa) => {
                let ejecutado = ahora.saturating_duration_since(activa.inicio);
                activa.llegada.coste.checked_sub(ejecutado).filter(|c| !c.is_zero())
                    .ok_or(Rechazo::Proteccion)?.saturating_add(self.pausa)
            }
            None => self.proximo_despacho.map_or(Duration::ZERO, |fin| fin.saturating_duration_since(ahora)),
        };
        if self.activo.as_ref().is_some_and(|a| a.llegada.intento_id == llegada.intento_id) ||
            self.pendientes.iter().flatten().any(|p| p.intento_id == llegada.intento_id) ||
            self.evaluacion.as_ref().is_some_and(|p| p.intento_id == llegada.intento_id)
        {
            return Err(Rechazo::IntentoOcupado);
        }
        if llegada.recibido>ahora || llegada.coste.is_zero() {
            return Err(Rechazo::Plazo);
        }
        if llegada.agente==Agente::Evaluador {
            if !self.evaluador_disponible {
                return Err(Rechazo::Indisponible);
            }
            if self.pendientes_totales() >= MAX_PENDIENTES {
                return Err(Rechazo::Saturacion);
            }
            if self.evaluacion.is_some() {
                return Err(Rechazo::Saturacion);
            }
            self.evaluacion=Some(llegada);
            return Ok(());
        }
        let puesto = posicion(llegada.agente).filter(|puesto| self.canales[*puesto])
            .ok_or(Rechazo::Indisponible)?;
        if self.pendientes_totales() >= MAX_PENDIENTES {
            return Err(Rechazo::Saturacion);
        }
        let anteriores = self.pendientes.iter().zip(self.canales).filter(|(_,canal)| *canal)
            .flat_map(|(cola,_)| cola).filter(|p| p.secuencia < llegada.secuencia && p.vence > ahora);
        let precedente = anteriores.fold(restante,
            |total,p| total.saturating_add(p.coste).saturating_add(self.pausa));
        let coste = precedente.saturating_add(llegada.coste);
        if !alcanza(ahora,coste,llegada.vence) {
            return Err(Rechazo::Plazo);
        }
        // Una recepción anterior puede terminar SQL después de otras ya
        // admitidas. Insertarla delante no debe hacer inviables sus plazos.
        let mut posteriores = self.pendientes.iter().zip(self.canales).filter(|(_,canal)| *canal)
            .flat_map(|(cola,_)| cola).filter(|p| p.secuencia > llegada.secuencia && p.vence > ahora)
            .collect::<Vec<_>>();
        posteriores.sort_by_key(|p| p.secuencia);
        let mut fin = coste;
        for pendiente in posteriores {
            fin=fin.saturating_add(self.pausa).saturating_add(pendiente.coste);
            if !alcanza(ahora,fin,pendiente.vence) {
                return Err(Rechazo::Plazo);
            }
        }
        if let Some(cabeza)=self.evaluacion.as_ref().filter(|cabeza| cabeza.vence>ahora) {
            let entrevista_antes=alcanza(ahora,
                fin.saturating_add(self.pausa).saturating_add(cabeza.coste),cabeza.vence);
            let fin_evaluacion=cabeza.coste.saturating_add(precedente);
            let evaluacion_antes=alcanza(ahora,fin_evaluacion,cabeza.vence)
                && alcanza(ahora,fin_evaluacion.saturating_add(self.pausa).saturating_add(llegada.coste),llegada.vence);
            if !entrevista_antes && !evaluacion_antes {
                return Err(Rechazo::Plazo);
            }
        }
        let cola = &mut self.pendientes[puesto];
        let insercion = cola.partition_point(|p| p.secuencia < llegada.secuencia);
        cola.insert(insercion, llegada);
        Ok(())
    }

    pub fn retirar_vencidas(&mut self, ahora: Instant) -> Vec<LlegadaIa> {
        let mut vencidas = Vec::new();
        for cola in &mut self.pendientes {
            for posicion in (0..cola.len()).rev() {
                let pendiente = &cola[posicion];
                if !alcanza(ahora, pendiente.coste, pendiente.vence)
                    && let Some(pendiente) = cola.remove(posicion)
                {
                    vencidas.push(pendiente);
                }
            }
        }
        vencidas
    }

    fn retirar(&mut self, ejecucion: &str) {
        if self.evaluacion.as_ref().is_some_and(|p| p.ejecucion_id == ejecucion) {
            self.evaluacion.take();
            return;
        }
        for cola in &mut self.pendientes {
            if let Some(posicion) = cola.iter().position(|p| p.ejecucion_id == ejecucion) {
                cola.remove(posicion);
                return;
            }
        }
    }

    pub fn elegir(&mut self, ahora: Instant) -> Option<Permiso> {
        self.elegir_con_eventos(ahora,&mut Vec::new())
    }

    fn elegir_con_eventos(&mut self, ahora: Instant, eventos:&mut Vec<EventoPlanificador>) -> Option<Permiso> {
        if self.activo.is_some() || self.comprobar_motor().is_err()
            || self.proximo_despacho.is_some_and(|fin| ahora < fin)
        {
            return None;
        }
        let omitidas=self.pendientes.iter().enumerate()
            .filter(|(indice,cola)| !cola.is_empty() && !self.canales[*indice])
            .filter_map(|(_,cola)|cola.front())
            .map(|llegada|(llegada.ejecucion_id.clone(),llegada.agente,llegada.secuencia))
            .collect::<Vec<_>>();
        let entrevista = self.pendientes.iter().enumerate()
            .filter(|(i,_)| self.canales[*i])
            .filter_map(|(puesto,cola)| cola.front().map(|p| (puesto,p)))
            .filter(|(_,p)| alcanza(ahora,p.coste,p.vence))
            .min_by_key(|(_,p)| p.secuencia);
        let evaluacion = self.evaluacion.as_ref().filter(|_| self.evaluador_disponible);
        let elegir_evaluacion = match (evaluacion,entrevista) {
            (Some(_),None) => true,
            (Some(eval),Some((_,entrevista))) => {
                let suma = eval.coste.saturating_add(self.pausa).saturating_add(entrevista.coste);
                let primero_entrevista = alcanza(ahora,suma,eval.vence);
                let primero_evaluacion = alcanza(ahora,eval.coste,eval.vence) && alcanza(ahora,suma,entrevista.vence);
                if primero_entrevista { false }
                else if primero_evaluacion { true }
                else if eval.vence<=ahora { self.clase_anterior!=Some(Agente::Evaluador) }
                else { eval.vence<=entrevista.vence }
            }
            (None,_) => false,
        };
        let llegada = if elegir_evaluacion { self.evaluacion.take()? } else {
            self.pendientes[entrevista?.0].pop_front()?
        };
        for (ejecucion_id,agente,secuencia) in omitidas {
            eventos.push(("salto_canal_indisponible",serde_json::json!({
                "ejecucion_id":ejecucion_id,"clase":clase(agente),"secuencia":secuencia
            })));
        }
        if llegada.agente==Agente::Evaluador {
            let restante=llegada.vence.saturating_duration_since(ahora);
            if llegada.coste>=Duration::from_secs(240) || !alcanza(ahora,llegada.coste,llegada.vence) {
                eventos.push(("evaluacion_plazo_inviable",serde_json::json!({
                    "ejecucion_id":llegada.ejecucion_id,"secuencia":llegada.secuencia,
                    "coste_ms":llegada.coste.as_millis(),"plazo_restante_ms":restante.as_millis(),
                    "coste_alcanza_240s":llegada.coste>=Duration::from_secs(240),"sin_preempcion":true
                })));
            }
            if llegada.vence<=ahora {
                eventos.push(("evaluacion_fuera_de_plazo",serde_json::json!({
                    "ejecucion_id":llegada.ejecucion_id,"secuencia":llegada.secuencia
                })));
            }
        }
        let limite_inicio = if llegada.agente==Agente::Evaluador {
            // Es una vigencia de autorización, independiente del objetivo
            // original de visibilidad. Un resultado tardío sigue siéndolo.
            ahora.checked_add(Duration::from_secs(10))?
        } else {
            llegada.vence
        };
        let activa = Arc::new(Autorizada { llegada, inicio:ahora,limite_inicio });
        self.activo = Some(Arc::clone(&activa));
        Some(Permiso(activa))
    }

    pub fn liberar(&mut self, permiso: Permiso) -> Result<(), Rechazo> {
        self.liberar_en(permiso, Instant::now())
    }

    fn liberar_en(&mut self, permiso: Permiso, ahora: Instant) -> Result<(), Rechazo> {
        if !self.activo.as_ref().is_some_and(|actual| Arc::ptr_eq(actual,&permiso.0)) {
            return Err(Rechazo::Proteccion);
        }
        self.clase_anterior=Some(permiso.agente());
        self.activo = None;
        self.proximo_despacho = (!self.pausa.is_zero()).then(|| ahora + self.pausa);
        Ok(())
    }

    fn comprobar_motor(&self) -> Result<(), Rechazo> {
        match self.motor {
            DisposicionMotor::Operativo => Ok(()),
            DisposicionMotor::NoVerificado => Err(Rechazo::Indisponible),
            DisposicionMotor::Protegido => Err(Rechazo::Proteccion),
        }
    }
}

fn posicion(agente: Agente) -> Option<usize> {
    match agente {
        Agente::Lr => Some(0),
        Agente::Nannu => Some(1),
        Agente::DanSparks => Some(2),
        Agente::Evaluador => None,
    }
}

fn clase(agente:Agente) -> &'static str {
    if agente==Agente::Evaluador { "evaluacion" } else { "entrevista" }
}

fn alcanza(ahora: Instant, coste: Duration, plazo: Instant) -> bool {
    ahora.checked_add(coste).is_some_and(|fin| fin <= plazo)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn t070_reproduce_la_competencia_con_la_misma_oferta_costes_y_fallo() {
        let t = Instant::now();
        let entrada = |secuencia, agente, coste_ms, plazo_s| LlegadaIa {
            secuencia,
            agente,
            intento_id: format!("t070-intento-{secuencia}"),
            ejecucion_id: format!("t070-ejecucion-{secuencia}"),
            recibido: t,
            vence: t + Duration::from_secs(plazo_s),
            coste: Duration::from_millis(coste_ms),
        };
        let mut colas = Colas::default();
        colas.set_motor(DisposicionMotor::Operativo);

        colas.admitir(entrada(1, Agente::Lr, 400, 40), t).unwrap();
        let lr = colas.elegir(t).unwrap();
        assert_eq!(lr.ejecucion_id(), "t070-ejecucion-1");
        colas.admitir(entrada(2, Agente::DanSparks, 600, 40), t).unwrap();
        colas.canal(Agente::Nannu, false);
        assert_eq!(colas.admitir(entrada(3, Agente::Nannu, 500, 40), t), Err(Rechazo::Indisponible));
        colas.admitir(entrada(4, Agente::Evaluador, 900, 240), t).unwrap();
        assert_eq!(colas.admitir(entrada(5, Agente::Lr, 400, 40), t), Err(Rechazo::Saturacion));

        colas.liberar_en(lr, t + Duration::from_millis(400)).unwrap();
        let dan = colas.elegir(t + Duration::from_millis(400)).unwrap();
        assert_eq!(dan.ejecucion_id(), "t070-ejecucion-2");
        colas.liberar_en(dan, t + Duration::from_millis(1_000)).unwrap();
        let evaluador = colas.elegir(t + Duration::from_millis(1_000)).unwrap();
        assert_eq!(evaluador.ejecucion_id(), "t070-ejecucion-4");
        colas.liberar_en(evaluador, t + Duration::from_millis(1_900)).unwrap();
        colas.canal(Agente::Nannu, true);
        let mut recuperada = entrada(6, Agente::Nannu, 500, 40);
        recuperada.recibido = t + Duration::from_millis(1_900);
        recuperada.vence = t + Duration::from_millis(41_900);
        colas.admitir(recuperada.clone(), t + Duration::from_millis(1_900)).unwrap();
        assert_eq!(colas.elegir(t + Duration::from_millis(1_900)).unwrap().ejecucion_id(), "t070-ejecucion-6");

        println!("SIRCLE_T070_METRICAS {}", serde_json::json!([
            {"secuencia":1,"canal":"lr","llegada_ms":0,"banda_coste_ms":400,"inicio_ms":0,"resultado":"fin_acreditado"},
            {"secuencia":2,"canal":"dan_sparks","llegada_ms":0,"banda_coste_ms":600,"inicio_ms":400,"resultado":"fin_acreditado"},
            {"secuencia":3,"canal":"nannu","llegada_ms":0,"banda_coste_ms":500,"inicio_ms":null,"resultado":"canal_indisponible"},
            {"secuencia":4,"canal":"evaluador","llegada_ms":0,"banda_coste_ms":900,"inicio_ms":1000,"resultado":"fin_acreditado"},
            {"secuencia":5,"canal":"lr","llegada_ms":0,"banda_coste_ms":400,"inicio_ms":null,"resultado":"limite_dos_pendientes"},
            {"secuencia":6,"canal":"nannu","llegada_ms":1900,"banda_coste_ms":500,"inicio_ms":1900,"resultado":"fin_acreditado_tras_recuperacion"}
        ]));
    }

    #[test]
    fn evaluacion_inviable_se_registra_sin_preemptar_una_inferencia_admitida() {
        let t=Instant::now();
        let mut colas=Colas::default();
        colas.set_motor(DisposicionMotor::Operativo);
        let entrevista=LlegadaIa { secuencia:1,agente:Agente::Lr,intento_id:"t078-entrevista".into(),
            ejecucion_id:"t078-ejecucion-entrevista".into(),recibido:t,vence:t+Duration::from_secs(40),
            coste:Duration::from_secs(5) };
        colas.admitir(entrevista,t).unwrap();
        let activa=colas.elegir(t).unwrap();
        let evaluacion=LlegadaIa { secuencia:2,agente:Agente::Evaluador,intento_id:"t078-entrega".into(),
            ejecucion_id:"t078-ejecucion-evaluacion".into(),recibido:t,vence:t+Duration::from_secs(240),
            coste:Duration::from_secs(240) };
        colas.admitir(evaluacion,t).unwrap();

        assert!(colas.elegir(t+Duration::from_secs(1)).is_none(),"la llegada urgente no preempta al activo");
        assert_eq!(colas.activo.as_ref().unwrap().llegada.ejecucion_id,"t078-ejecucion-entrevista");

        let fin=t+Duration::from_secs(5);
        colas.liberar_en(activa,fin).unwrap();
        let mut eventos=Vec::new();
        let despacho=colas.elegir_con_eventos(fin,&mut eventos).unwrap();
        assert_eq!(despacho.ejecucion_id(),"t078-ejecucion-evaluacion");
        let (_,detalle)=eventos.iter().find(|(etapa,_)| *etapa=="evaluacion_plazo_inviable").unwrap();
        assert_eq!(detalle["coste_ms"],240_000);
        assert_eq!(detalle["plazo_restante_ms"],235_000);
        assert_eq!(detalle["coste_alcanza_240s"],true);
        assert_eq!(detalle["sin_preempcion"],true);

        let mut al_limite=Colas::default();
        al_limite.set_motor(DisposicionMotor::Operativo);
        al_limite.admitir(LlegadaIa { secuencia:3,agente:Agente::Evaluador,intento_id:"t078-limite".into(),
            ejecucion_id:"t078-ejecucion-limite".into(),recibido:t,vence:t+Duration::from_secs(240),
            coste:Duration::from_secs(240) },t).unwrap();
        let mut eventos_en_limite=Vec::new();
        al_limite.elegir_con_eventos(t,&mut eventos_en_limite).unwrap();
        let (_,detalle)=eventos_en_limite.iter().find(|(etapa,_)| *etapa=="evaluacion_plazo_inviable").unwrap();
        assert_eq!(detalle["plazo_restante_ms"],240_000,"la igualdad deja holgura cero y no se acredita");
        assert_eq!(detalle["coste_alcanza_240s"],true);
    }

    #[test]
    fn la_proteccion_precede_a_la_saturacion_con_dos_pendientes() {
        let t = Instant::now();
        let llegada = |n, agente| LlegadaIa {
            secuencia: n,
            agente,
            intento_id: format!("precedencia-{n}"),
            ejecucion_id: format!("precedencia-ejecucion-{n}"),
            recibido: t,
            vence: t + Duration::from_secs(40),
            coste: Duration::from_secs(5),
        };
        let mut colas = Colas::default();
        colas.set_motor(DisposicionMotor::Operativo);
        colas.admitir(llegada(1, Agente::Lr), t).unwrap();
        colas.admitir(llegada(2, Agente::Nannu), t).unwrap();
        assert_eq!(colas.admitir(llegada(3, Agente::DanSparks), t), Err(Rechazo::Saturacion));
        colas.set_motor(DisposicionMotor::Protegido);
        assert_eq!(colas.admitir(llegada(4, Agente::DanSparks), t), Err(Rechazo::Proteccion));
    }

    #[tokio::test]
    async fn la_cola_despierta_al_terminar_la_pausa_sin_nuevas_llegadas() {
        let plan = Planificador::default();
        let t = Instant::now();
        let llegada = |n| LlegadaIa { secuencia:n, agente:Agente::Lr, intento_id:format!("i-{n}"),
            ejecucion_id:format!("e-{n}"), recibido:t, vence:t+Duration::from_secs(5), coste:Duration::from_millis(10) };
        {
            let mut estado = plan.estado.lock().unwrap();
            estado.colas.set_motor(DisposicionMotor::Operativo);
            estado.colas.pausa = Duration::from_millis(50);
        }
        let primero = plan.solicitar(llegada(1)).await.unwrap();
        let segundo = plan.solicitar(llegada(2));
        tokio::pin!(segundo);
        tokio::select! { _ = &mut segundo => panic!("Debe esperar"), _ = tokio::task::yield_now() => {} }
        plan.fin_acreditado(primero).unwrap();
        let permiso = tokio::time::timeout(Duration::from_millis(500), segundo).await.unwrap().unwrap();
        assert_eq!(permiso.ejecucion_id(), "e-2");
        plan.fin_acreditado(permiso).unwrap();
    }

    #[test]
    fn el_regimen_pausado_reserva_cuatro_segundos_desde_el_fin() {
        let t = Instant::now();
        let segundos = |s| Duration::from_secs(s);
        let llegada = |n, vence| LlegadaIa {
            secuencia:n, agente:Agente::Lr, intento_id:format!("intento-{n}"),
            ejecucion_id:format!("ejecucion-{n}"), recibido:t, vence:t+segundos(vence), coste:segundos(1),
        };
        for pausa in [Duration::ZERO, PAUSA_ENTRE_DESPACHOS] {
            let mut colas = Colas { pausa, ..Colas::default() };
            colas.set_motor(DisposicionMotor::Operativo);
            colas.admitir(llegada(1, 10), t).unwrap();
            let activa = colas.elegir(t).unwrap();
            if !pausa.is_zero() {
                assert_eq!(colas.admitir(llegada(2, 5), t), Err(Rechazo::Plazo));
            }
            colas.admitir(llegada(3, 12), t).unwrap();
            let fin = t + segundos(1);
            colas.liberar_en(activa, fin).unwrap();
            if !pausa.is_zero() {
                assert!(colas.elegir(fin + segundos(3)).is_none());
            }
            assert_eq!(colas.elegir(fin + pausa).unwrap().ejecucion_id(), "ejecucion-3");
        }
    }

    #[tokio::test]
    async fn la_proteccion_desaloja_pendientes_y_retiene_la_inferencia_activa() {
        let plan=Planificador::default();
        let t=Instant::now();
        let entrada=|secuencia,agente| LlegadaIa { secuencia,agente,intento_id:format!("propio-{secuencia}"),
            ejecucion_id:format!("ejecucion-{secuencia}"),recibido:t,vence:t+Duration::from_secs(40),coste:Duration::from_secs(5) };
        {
            let mut estado=plan.estado.lock().unwrap();
            estado.colas.set_motor(DisposicionMotor::Operativo);
        }
        plan.iniciar_guardas(false);
        plan.observar_recursos(Some(Muestra::sana(t-Duration::from_secs(1))));
        plan.observar_recursos(Some(Muestra::sana(t)));
        let permiso=plan.solicitar(entrada(1,Agente::Lr)).await.unwrap();
        let dan=plan.solicitar(entrada(2,Agente::DanSparks));
        let nannu=plan.solicitar(entrada(3,Agente::Nannu));
        tokio::pin!(dan,nannu);
        tokio::select! { _ = &mut dan => panic!("Dan debe esperar"), _=tokio::task::yield_now()=>{} }
        tokio::select! { _ = &mut nannu => panic!("Nannu debe esperar"), _=tokio::task::yield_now()=>{} }
        assert!(matches!(plan.solicitar(entrada(4,Agente::Lr)).await,Err(Rechazo::Saturacion)));
        plan.observar_recursos(None);
        assert!(matches!(dan.await,Err(Rechazo::Proteccion)));
        assert!(matches!(nannu.await,Err(Rechazo::Proteccion)));
        assert!(matches!(plan.solicitar(entrada(4,Agente::Lr)).await,Err(Rechazo::Proteccion)));
        assert!(!plan.autorizar_canal(&permiso));
        let drenaje=plan.esperar_fin();
        tokio::pin!(drenaje);
        tokio::select! { _ = &mut drenaje => panic!("La toma sigue activa"), _=tokio::task::yield_now()=>{} }
        plan.fin_acreditado(permiso).unwrap();
        assert!(drenaje.await);
        plan.observar_recursos(Some(Muestra::sana(Instant::now())));
        assert!(matches!(plan.solicitar(entrada(4,Agente::Lr)).await,Err(Rechazo::Proteccion)));
        tokio::task::yield_now().await;
        plan.observar_recursos(Some(Muestra::sana(Instant::now())));
        let permiso = plan.solicitar(entrada(4,Agente::Lr)).await.unwrap();
        assert_eq!(permiso.ejecucion_id(), "ejecucion-4");
        plan.fin_acreditado(permiso).unwrap();
    }

    #[tokio::test]
    async fn apagado_suspende_admision_y_drena_hasta_fin_acreditado() {
        use crate::app::estado::Estado;

        let app = Estado::default();
        let plan = &app.planificador;
        plan.estado.lock().unwrap().colas.set_motor(DisposicionMotor::Operativo);
        let ahora = Instant::now();
        let llegada = |secuencia| LlegadaIa {
            secuencia,
            agente: Agente::Lr,
            intento_id: format!("apagado-{secuencia}"),
            ejecucion_id: format!("apagado-ejecucion-{secuencia}"),
            recibido: ahora,
            vence: ahora + Duration::from_secs(20),
            coste: Duration::from_secs(5),
        };
        let activo = plan.solicitar(llegada(1)).await.unwrap();

        let cerrar = app.clone();
        let drenaje = tokio::spawn(async move { cerrar.drenar_inferencia().await });
        for _ in 0..100 {
            if plan.estado.lock().unwrap().colas.motor == DisposicionMotor::Protegido {
                break;
            }
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        assert_eq!(plan.estado.lock().unwrap().colas.motor, DisposicionMotor::Protegido);
        assert!(!drenaje.is_finished(), "el apagado no debe pasar por encima del permiso activo");
        assert!(matches!(plan.solicitar(llegada(2)).await, Err(Rechazo::Proteccion)));

        plan.fin_acreditado(activo).unwrap();
        assert!(tokio::time::timeout(Duration::from_secs(1), drenaje).await.unwrap().unwrap());
    }

    #[tokio::test]
    async fn la_guardia_reabre_con_activo_y_solo_acepta_reintento_con_cupo() {
        let plan=Planificador::default();
        plan.estado.lock().unwrap().colas.set_motor(DisposicionMotor::Operativo);
        let entrada=|secuencia| {
            let recibido=Instant::now();
            LlegadaIa { secuencia,agente:Agente::Lr,intento_id:format!("guardia-{secuencia}"),
                ejecucion_id:format!("guardia-ejecucion-{secuencia}"),recibido,
                vence:recibido+Duration::from_secs(60),coste:Duration::from_secs(5) }
        };
        plan.iniciar_guardas(false);
        plan.observar_recursos(Some(Muestra::sana(Instant::now())));
        tokio::time::sleep(Duration::from_millis(2)).await;
        plan.observar_recursos(Some(Muestra::sana(Instant::now())));
        let activo=plan.solicitar(entrada(1)).await.unwrap();

        plan.observar_recursos(None);
        assert!(matches!(plan.solicitar(entrada(2)).await,Err(Rechazo::Proteccion)));
        tokio::time::sleep(Duration::from_millis(2)).await;
        plan.observar_recursos(Some(Muestra::sana(Instant::now())));
        assert!(matches!(plan.solicitar(entrada(2)).await,Err(Rechazo::Proteccion)),
            "una sola lectura no debe abrir la guarda");
        tokio::time::sleep(Duration::from_millis(2)).await;
        plan.observar_recursos(Some(Muestra::sana(Instant::now())));

        let primero=plan.solicitar(entrada(2));
        tokio::pin!(primero);
        tokio::select! { _=&mut primero => panic!("la inferencia activa conserva el permiso global"), _=tokio::task::yield_now()=>{} }
        let segundo=plan.solicitar(entrada(3));
        tokio::pin!(segundo);
        tokio::select! { _=&mut segundo => panic!("la segunda plaza debe quedar pendiente"), _=tokio::task::yield_now()=>{} }
        assert!(matches!(plan.solicitar(entrada(4)).await,Err(Rechazo::Saturacion)),
            "al acabar la guarda la cola conserva el límite efectivo de dos");

        plan.observar_recursos(None);
        assert!(matches!(primero.await,Err(Rechazo::Proteccion)));
        assert!(matches!(segundo.await,Err(Rechazo::Proteccion)));
        assert!(!plan.autorizar_canal(&activo), "la caída protege, pero no libera la inferencia activa");
        plan.fin_acreditado(activo).unwrap();

        tokio::time::sleep(Duration::from_millis(2)).await;
        plan.observar_recursos(Some(Muestra::sana(Instant::now())));
        assert!(matches!(plan.solicitar(entrada(5)).await,Err(Rechazo::Proteccion)));
        tokio::time::sleep(Duration::from_millis(2)).await;
        plan.observar_recursos(Some(Muestra::sana(Instant::now())));
        let recuperada=plan.solicitar(entrada(5)).await.unwrap();
        assert_eq!(recuperada.ejecucion_id(),"guardia-ejecucion-5");
        plan.fin_acreditado(recuperada).unwrap();
    }

    #[tokio::test]
    async fn una_espera_cancelada_devuelve_cupo_sin_liberar_al_activo() {
        let plan = Planificador::default();
        let t = Instant::now();
        let entrada = |n, agente| LlegadaIa { secuencia:n, agente, intento_id:format!("i-{n}"),
            ejecucion_id:format!("e-{n}"), recibido:t, vence:t+Duration::from_secs(40), coste:Duration::from_secs(5) };
        plan.estado.lock().unwrap().colas.set_motor(DisposicionMotor::Operativo);
        let activo = plan.solicitar(entrada(1, Agente::Lr)).await.unwrap();
        let dan = plan.solicitar(entrada(2, Agente::DanSparks));
        tokio::pin!(dan);
        tokio::select! { _ = &mut dan => panic!("Dan debe esperar"), _ = tokio::task::yield_now() => {} }
        {
            let cancelada = plan.solicitar(entrada(3, Agente::Nannu));
            tokio::pin!(cancelada);
            tokio::select! { _ = &mut cancelada => panic!("Nannu debe esperar"), _ = tokio::task::yield_now() => {} }
            assert!(matches!(plan.solicitar(entrada(4,Agente::Lr)).await, Err(Rechazo::Saturacion)));
        }
        let nueva = plan.solicitar(entrada(4,Agente::Lr));
        tokio::pin!(nueva);
        tokio::select! { _ = &mut nueva => panic!("Debe entrar en espera sin desplazar al activo"), _ = tokio::task::yield_now() => {} }
        plan.fin_acreditado(activo).unwrap();
        let anterior = dan.await.unwrap();
        assert_eq!(anterior.ejecucion_id(), "e-2");
        plan.fin_acreditado(anterior).unwrap();
        let posterior = nueva.await.unwrap();
        assert_eq!(posterior.ejecucion_id(), "e-4");
        plan.fin_acreditado(posterior).unwrap();
    }

    #[tokio::test]
    async fn un_control_minimo_solo_se_consume_en_su_ejecucion_con_dato_exacto() {
        let plan = Planificador::default();
        let ahora = Instant::now();
        let llamada = LlegadaIa { secuencia:1,agente:Agente::Lr,intento_id:"propio".into(),
            ejecucion_id:"prueba".into(),recibido:ahora,vence:ahora+Duration::from_secs(30),coste:Duration::ZERO };
        assert!(matches!(plan.solicitar(llamada.clone()).await,Err(Rechazo::Indisponible)));
        assert!(!plan.control_disponible(Agente::Lr));
        {
            let mut estado=plan.estado.lock().unwrap();
            estado.colas.set_motor(DisposicionMotor::Operativo);
            estado.contraste=Some(ContrasteAutorizado { agente:Agente::Lr,huella:"huella-de-ensayo".into(),
                entrada_total:20,presupuesto:Arc::new(crate::shared::presupuesto::comprobar(
                    crate::shared::presupuesto::Clase::Entrevista,Some(2048),64,Some(20),
                ).unwrap()),coste:Duration::from_secs(1),generacion_motor:1 });
        }
        assert!(plan.control_disponible(Agente::Lr));
        assert!(!plan.control_disponible(Agente::DanSparks));
        {
            let estado=plan.estado.lock().unwrap();
            assert!(estado.colas.activo.is_none(),"la elegibilidad previa no emite permiso");
            assert!(estado.receptores.is_empty(),"la elegibilidad previa no encola la operación");
        }
        let permiso=plan.solicitar(llamada.clone()).await.unwrap();
        assert!(matches!(plan.solicitar(llamada.clone()).await,Err(Rechazo::Indisponible)));
        let sin_render=|| panic!("El vector exacto no recompone el prompt");
        assert!(matches!(plan.consumir_control(&permiso,"otra-huella",sin_render),Err(Rechazo::Indisponible)));
        assert_eq!(plan.consumir_control(&permiso,"huella-de-ensayo",sin_render).unwrap().entrada_total,20);
        assert!(plan.consumir_control(&permiso,"huella-de-ensayo",sin_render).is_err());
        plan.fin_acreditado(permiso).unwrap();
        assert!(matches!(plan.solicitar(llamada).await,Err(Rechazo::Indisponible)));
    }

    #[tokio::test]
    async fn exceso_evaluador_se_detecta_bajo_permiso_y_no_produce_control_de_envio() {
        use crate::{
            app::calibracion::Configuracion,
            shared::presupuesto::{Clase,ErrorPresupuesto,ResultadoSinPresupuesto},
        };
        use sha2::{Digest,Sha256};
        use serde_json::json;

        let ahora_ms=crate::shared::trazas::ahora_ms();
        let carpeta=tempfile::tempdir().unwrap();
        let ruta=carpeta.path().join("calibracion-evaluacion.json");
        let banda=|ventana| json!({"ventana_efectiva":ventana,"margen":32,"frio_ms":vec![100;10],
            "residente_ms":vec![100;10],"incertidumbre_ms":25});
        let archivo=json!({"digest":crate::modules::entrevista::ollama::DIGEST_MODELO,
            "plantilla_gguf_sha256":crate::shared::presupuesto::PLANTILLA_GGUF_QWEN35_SHA256,
            "entorno":"fixture:red:pausado","presupuesto_mib":8192,"vigente_hasta_ms":ahora_ms+60_000,
            "evidencia_sha256":"c".repeat(64),"control":{"modo":"ordinario",
                "entrevista_corta":banda(2048),"entrevista_completa":banda(2048),"evaluacion":banda(4096)}});
        let bytes=serde_json::to_vec(&archivo).unwrap();
        std::fs::write(&ruta,&bytes).unwrap();
        let huella=format!("{:x}",Sha256::digest(&bytes));
        let Configuracion::Ordinaria(regimen)=Configuracion::leer(
            &ruta,&huella,"fixture:red:pausado",8192,9,ahora_ms).unwrap() else { panic!("Régimen esperado") };

        let plan=Planificador::default();
        {
            let mut estado=plan.estado.lock().unwrap();
            estado.colas.set_motor(DisposicionMotor::Operativo);
            estado.regimen=Some(Arc::new(regimen));
        }
        let ahora=Instant::now();
        let permiso=plan.solicitar(LlegadaIa { secuencia:1,agente:Agente::Evaluador,
            intento_id:"entrega-sintetica".into(),ejecucion_id:"toma-sintetica".into(),
            recibido:ahora,vence:ahora+Duration::from_secs(240),coste:Duration::ZERO }).await.unwrap();
        let salida=plan.consumir_control(&permiso,"huella-entrega",|| json!({
            "model":crate::modules::entrevista::ollama::MODELO,"think":false,"truncate":false,"shift":false,
            "messages":[{"role":"system","content":"Evalúa sin completar datos ausentes."},
                {"role":"user","content":"evidencia clínica sintética ".repeat(160)}]}));
        assert!(matches!(salida,Err(Rechazo::EntradaExcesiva)),
            "la cota se evalúa después de conceder el permiso y no autoriza un despacho excesivo");
        assert_eq!(ErrorPresupuesto::EntradaExcesiva.resolucion(Clase::Evaluacion),ResultadoSinPresupuesto::RevisarEvaluacion);
        plan.fin_acreditado(permiso).unwrap();
    }

    #[tokio::test]
    async fn deniega_presupuesto_desconocido_y_calibracion_caducada() {
        use crate::{
            app::calibracion::Configuracion,
            shared::presupuesto::{self,Clase,ErrorPresupuesto},
        };
        use sha2::{Digest,Sha256};
        use serde_json::json;

        assert_eq!(presupuesto::comprobar(Clase::Entrevista,Some(2048),24,None),
            Err(ErrorPresupuesto::EntradaDesconocida));

        let ahora=crate::shared::trazas::ahora_ms();
        let carpeta=tempfile::tempdir().unwrap();
        let ruta=carpeta.path().join("calibracion-vencida.json");
        let banda=|ventana| json!({"ventana_efectiva":ventana,"margen":24,"frio_ms":vec![1000;10],
            "residente_ms":vec![1000;10],"incertidumbre_ms":25});
        let datos=json!({"digest":crate::modules::entrevista::ollama::DIGEST_MODELO,
            "plantilla_gguf_sha256":crate::shared::presupuesto::PLANTILLA_GGUF_QWEN35_SHA256,
            "entorno":"fixture:red:pausado","presupuesto_mib":8192,"vigente_hasta_ms":ahora+10,
            "evidencia_sha256":"a".repeat(64),"control":{"modo":"ordinario",
                "entrevista_corta":banda(2048),"entrevista_completa":banda(2048),"evaluacion":banda(4096)}});
        let bytes=serde_json::to_vec(&datos).unwrap();
        std::fs::write(&ruta,&bytes).unwrap();
        let huella=format!("{:x}",Sha256::digest(&bytes));
        let Configuracion::Ordinaria(regimen)=Configuracion::leer(
            &ruta,&huella,"fixture:red:pausado",8192,1,ahora).unwrap() else { panic!("Régimen esperado") };
        tokio::time::sleep(Duration::from_millis(20)).await;

        let plan=Planificador::default();
        {
            let mut estado=plan.estado.lock().unwrap();
            estado.regimen=Some(Arc::new(regimen));
            estado.colas.set_motor(DisposicionMotor::Operativo);
        }
        let inicio=Instant::now();
        let llegada=LlegadaIa { secuencia:1,agente:Agente::Lr,intento_id:"ciclo-vencido".into(),
            ejecucion_id:"ejecucion-vencida".into(),recibido:inicio,vence:inicio+Duration::from_secs(30),
            coste:Duration::from_secs(1) };
        assert!(matches!(plan.solicitar(llegada).await,Err(Rechazo::Indisponible)));
        assert!(!plan.control_disponible(Agente::Lr));
    }

    #[test]
    fn una_cota_activa_superada_protege_sin_recalibrar_el_regimen_en_curso() {
        use crate::app::calibracion::Configuracion;
        use sha2::{Digest,Sha256};
        use serde_json::json;

        let ahora_ms=crate::shared::trazas::ahora_ms();
        let carpeta=tempfile::tempdir().unwrap();
        let ruta=carpeta.path().join("calibracion-vigente.json");
        let banda=|ventana| json!({"ventana_efectiva":ventana,"margen":24,"frio_ms":vec![100;10],
            "residente_ms":vec![100;10],"incertidumbre_ms":25});
        let datos=json!({"digest":crate::modules::entrevista::ollama::DIGEST_MODELO,
            "plantilla_gguf_sha256":crate::shared::presupuesto::PLANTILLA_GGUF_QWEN35_SHA256,
            "entorno":"fixture:red:pausado","presupuesto_mib":8192,"vigente_hasta_ms":ahora_ms+60_000,
            "evidencia_sha256":"b".repeat(64),"control":{"modo":"ordinario",
                "entrevista_corta":banda(2048),"entrevista_completa":banda(2048),"evaluacion":banda(4096)}});
        let bytes=serde_json::to_vec(&datos).unwrap();
        std::fs::write(&ruta,&bytes).unwrap();
        let huella=format!("{:x}",Sha256::digest(&bytes));
        let Configuracion::Ordinaria(regimen)=Configuracion::leer(
            &ruta,&huella,"fixture:red:pausado",8192,7,ahora_ms).unwrap() else { panic!("Régimen esperado") };
        let coste=regimen.coste(Agente::Lr);
        assert_eq!(coste,Duration::from_millis(125));

        let plan=Planificador::default();
        let inicio=Instant::now();
        {
            let mut estado=plan.estado.lock().unwrap();
            estado.colas.set_motor(DisposicionMotor::Operativo);
            estado.colas.admitir(LlegadaIa { secuencia:1,agente:Agente::Lr,intento_id:"control".into(),
                ejecucion_id:"control-activo".into(),recibido:inicio,vence:inicio+Duration::from_secs(40),coste },inicio).unwrap();
            assert!(estado.colas.elegir(inicio).is_some());
            estado.regimen=Some(Arc::new(regimen));
        }

        let mut estado=plan.estado.lock().unwrap();
        estado.comprobar_cota_activa(inicio+coste+Duration::from_millis(1));
        assert_eq!(estado.colas.motor,DisposicionMotor::Protegido);
        assert!(estado.coste_excedido);
        assert!(estado.colas.activo.is_some(),"el desvío no libera la ejecución en curso");
        assert_eq!(estado.regimen.as_ref().unwrap().coste(Agente::Lr),coste,
            "la réplica en curso conserva su referencia y no se recalibra en caliente");
        let siguiente=LlegadaIa { secuencia:2,agente:Agente::DanSparks,intento_id:"siguiente".into(),
            ejecucion_id:"control-siguiente".into(),recibido:inicio+coste+Duration::from_millis(1),
            vence:inicio+Duration::from_secs(40),coste };
        assert_eq!(estado.colas.admitir(siguiente,inicio+coste+Duration::from_millis(1)),Err(Rechazo::Proteccion));
    }

    #[tokio::test]
    async fn registra_rechazo_salto_expiracion_y_liberacion_de_la_cola() {
        use crate::shared::trazas::{self,Observador};
        use serde_json::Value;

        fn llegada(secuencia:i64,agente:Agente,intento:&str,vence:Instant,coste:Duration)->LlegadaIa {
            let recibido=Instant::now();
            LlegadaIa { secuencia,agente,intento_id:intento.into(),ejecucion_id:format!("evento-{secuencia}"),
                recibido,vence,coste }
        }

        let registros=Arc::new(Mutex::new(Vec::<Value>::new()));
        let destino=Arc::clone(&registros);
        let observador=Observador::nuevo(move |evento| destino.lock().unwrap().push(evento));
        let observacion=observador.peticion();
        let plan=Arc::new(Planificador::default());
        plan.estado.lock().unwrap().colas.set_motor(DisposicionMotor::Operativo);
        let ahora=Instant::now();

        trazas::observar(Some(observacion.clone()),async {
            let activo=plan.solicitar(llegada(1,Agente::Lr,"intento-activo",ahora+Duration::from_secs(20),Duration::from_secs(1)))
                .await.unwrap();
            assert_eq!(activo.ejecucion_id(),"evento-1");
            assert!(matches!(plan.solicitar(llegada(9,Agente::Lr,"intento-activo",ahora+Duration::from_secs(20),
                Duration::from_secs(1))).await,Err(Rechazo::IntentoOcupado)));

            let plan_nannu=Arc::clone(&plan);
            let traza_nannu=observacion.clone();
            let nannu=tokio::spawn(async move { trazas::observar(Some(traza_nannu),async {
                plan_nannu.solicitar(llegada(2,Agente::Nannu,"intento-nannu",Instant::now()+Duration::from_secs(2),
                    Duration::from_millis(1))).await
            }).await });
            for _ in 0..100 {
                if registros.lock().unwrap().iter().any(|e|e["etapa"]=="admision_planificador" && e["ejecucion_id"]=="evento-2") { break; }
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
            assert!(registros.lock().unwrap().iter().any(|e|e["etapa"]=="admision_planificador" && e["ejecucion_id"]=="evento-2"));

            plan.observar_canal(Agente::Nannu,false);
            let plan_dan=Arc::clone(&plan);
            let traza_dan=observacion.clone();
            let dan=tokio::spawn(async move { trazas::observar(Some(traza_dan),async {
                plan_dan.solicitar(llegada(3,Agente::DanSparks,"intento-dan",Instant::now()+Duration::from_secs(20),
                    Duration::from_secs(4))).await
            }).await });
            for _ in 0..100 {
                if registros.lock().unwrap().iter().any(|e|e["etapa"]=="admision_planificador" && e["ejecucion_id"]=="evento-3") { break; }
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
            assert!(registros.lock().unwrap().iter().any(|e|e["etapa"]=="admision_planificador" && e["ejecucion_id"]=="evento-3"));

            plan.fin_acreditado(activo).unwrap();
            let dan=tokio::time::timeout(Duration::from_secs(2),dan).await.unwrap().unwrap().unwrap();
            assert_eq!(dan.ejecucion_id(),"evento-3");
            tokio::time::sleep(Duration::from_millis(2100)).await;
            assert!(matches!(tokio::time::timeout(Duration::from_secs(2),nannu).await.unwrap().unwrap(),Err(Rechazo::Plazo)));
            plan.fin_acreditado(dan).unwrap();
        }).await;

        let eventos=registros.lock().unwrap().clone();
        for etapa in ["admision_planificador","estado_canal","salto_canal_indisponible","permiso_global_asignado",
            "expiracion_espera","liberacion_permiso","salida_cola"] {
            assert!(eventos.iter().any(|evento|evento["etapa"]==etapa),"falta registrar {etapa}: {eventos:?}");
        }
        assert!(eventos.iter().any(|evento|evento["etapa"]=="admision_planificador"
            && evento["ejecucion_id"]=="evento-9" && evento["motivo"]=="intento_ocupado"));
    }

    #[cfg(feature="dobles-m02")]
    #[tokio::test]
    async fn revalidacion_fallida_cancela_el_reto_antes_de_autorizar() {
        use std::sync::{Arc,atomic::{AtomicUsize,Ordering}};

        use axum::{Json,Router,extract::State,routing::{get,post}};
        use crate::{
            agentes::{
                mensajes::{Cabecera,Pregunta,Solicitud},
                supervisor::{Acuse,Desenlace,Peticion,Supervisor},
            },
            modules::entrevista::ollama::{DIGEST_MODELO,MODELO},
        };
        use serde_json::json;
        use tokio::net::TcpListener;

        let posts=Arc::new(AtomicUsize::new(0));
        let doble=Router::new()
            .route("/api/tags",get(|| async { Json(json!({"models":[{"name":MODELO,"digest":DIGEST_MODELO}]})) }))
            .route("/api/chat",post(|State(posts):State<Arc<AtomicUsize>>,Json(_):Json<serde_json::Value>| async move {
                posts.fetch_add(1,Ordering::SeqCst);
                Json(json!({"model":MODELO,"done":true,"message":{"content":"{\"hecho_id\":\"lr-inicio\"}"}}))
            })).with_state(posts.clone());
        let listener=TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url=format!("http://{}",listener.local_addr().unwrap());
        let http=tokio::spawn(async move { axum::serve(listener,doble).await.unwrap() });
        let ejecutable=option_env!("CARGO_BIN_EXE_sircle").map(std::path::PathBuf::from)
            .filter(|ruta|ruta.is_file())
            .or_else(|| {
                let nombre=if cfg!(windows) { "sircle.exe" } else { "sircle" };
                std::env::current_exe().ok()?.ancestors().map(|directorio|directorio.join(nombre))
                    .find(|ruta|ruta.is_file())
            })
            .expect("No se encontró el ejecutable normal del trabajador en los ancestros del test");
        let supervisor=Supervisor::iniciar_controlado(&ejecutable,&url).await.unwrap();
        let pid_original=supervisor.inventario().await.into_iter().find(|f|f.agente==Agente::Lr).unwrap().pid;
        let ahora=Instant::now();
        let permiso=Permiso(Arc::new(Autorizada {
            llegada:LlegadaIa { secuencia:1,agente:Agente::Lr,intento_id:"intento-preparado".into(),
                ejecucion_id:"a".repeat(32),recibido:ahora,vence:ahora+Duration::from_secs(20),coste:Duration::from_secs(5) },
            inicio:ahora,limite_inicio:ahora+Duration::from_secs(20),
        }));
        let peticion=Peticion::Entrevistar(Solicitud {
            cabecera:Cabecera { operacion_id:"t074-revalidacion-fallida".into(),intento_id:"intento-preparado".into(),
                agente:Agente::Lr,caso:"P01".into(),version:"v1".into(),fase:"inicial".into(),hablante:"LR".into() },
            contenido:Pregunta { texto:"¿Cuándo empezó la disnea?".into(),candidatos:Vec::new(),memoria:Vec::new() },
        });
        let resultado=supervisor.enviar_autorizado(&permiso,"b".repeat(32),1,peticion,|_| async { false }).await;
        assert!(matches!(resultado,Desenlace::Cancelado));
        assert_eq!(posts.load(Ordering::SeqCst),0,"si la revalidación falla el worker debe recibir Cancelar antes de cualquier POST");
        assert!(matches!(supervisor.enviar(Agente::Lr,Peticion::Probar { operacion_id:"canal-revalidado".into() }).await.unwrap(),
            Acuse::Prueba { agente:Agente::Lr,.. }),"la cancelación verificada mantiene operativo el canal");
        assert_eq!(supervisor.inventario().await.into_iter().find(|f|f.agente==Agente::Lr).unwrap().pid,pid_original,
            "una cancelación reconocida debe conservar el mismo hijo");
        supervisor.apagar().await;
        http.abort();
    }
}
