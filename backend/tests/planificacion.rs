use std::time::{Duration, Instant};

use sircle::{
    agentes::mensajes::Agente,
    app::planificacion::{Colas, DisposicionMotor, LlegadaIa, Rechazo},
};

fn llegada(instante: Instant, n: i64, agente: Agente) -> LlegadaIa {
    LlegadaIa { secuencia:n, agente, intento_id:format!("intento-{n}"), ejecucion_id:format!("ejecucion-{n}"),
        recibido:instante, vence:instante+Duration::from_secs(40), coste:Duration::from_secs(3) }
}

#[test]
fn las_dos_plazas_pendientes_suman_entrevistas_y_evaluacion_durable() {
    let t = Instant::now();
    for (primero, segundo, tercero) in [
        (Agente::Lr, Agente::Evaluador, Agente::Nannu),
        (Agente::Evaluador, Agente::DanSparks, Agente::Lr),
    ] {
        let mut colas = Colas::default();
        colas.set_motor(DisposicionMotor::Operativo);
        colas.admitir(llegada(t, 1, primero), t).unwrap();
        colas.admitir(llegada(t, 2, segundo), t).unwrap();
        assert_eq!(colas.admitir(llegada(t, 3, tercero), t), Err(Rechazo::Saturacion));
    }
}

#[test]
fn cola_llena_devuelve_429_operativo_y_503_si_se_activa_proteccion() {
    let t = Instant::now();
    let mut colas = Colas::default();
    colas.set_motor(DisposicionMotor::Operativo);
    colas.admitir(llegada(t, 1, Agente::Lr), t).unwrap();
    colas.admitir(llegada(t, 2, Agente::Nannu), t).unwrap();
    assert_eq!(colas.admitir(llegada(t, 3, Agente::DanSparks), t), Err(Rechazo::Saturacion));
    colas.set_motor(DisposicionMotor::Protegido);
    assert_eq!(colas.admitir(llegada(t, 4, Agente::DanSparks), t), Err(Rechazo::Proteccion));
}

#[test]
fn respeta_fifo_entre_canales_y_preserva_antiguedad_de_un_canal_caido() {
    let t = Instant::now();
    let mut colas = Colas::default();
    colas.set_motor(DisposicionMotor::Operativo);
    colas.admitir(llegada(t,1,Agente::Lr),t).unwrap();
    let activa = colas.elegir(t).unwrap();
    assert_eq!(activa.ejecucion_id(),"ejecucion-1");
    colas.admitir(llegada(t,3,Agente::Nannu),t).unwrap();
    colas.admitir(llegada(t,2,Agente::DanSparks),t).unwrap();
    assert_eq!(colas.admitir(llegada(t,4,Agente::Lr),t), Err(Rechazo::Saturacion));

    colas.set_motor(DisposicionMotor::Protegido);
    assert_eq!(colas.admitir(llegada(t,4,Agente::Lr),t), Err(Rechazo::Proteccion));
    assert!(colas.elegir(t).is_none());
    colas.set_motor(DisposicionMotor::Operativo);
    colas.canal(Agente::DanSparks,false);
    colas.liberar(activa).unwrap();
    let nannu = colas.elegir(t).unwrap();
    assert_eq!(nannu.ejecucion_id(),"ejecucion-3");
    colas.admitir(llegada(t,4,Agente::Lr),t).unwrap();
    colas.liberar(nannu).unwrap();
    colas.canal(Agente::DanSparks,true);
    assert_eq!(colas.elegir(t).unwrap().ejecucion_id(),"ejecucion-2");
}

#[test]
fn sql_en_orden_inverso_y_empate_de_llegada_legada_conservan_la_secuencia() {
    let t = Instant::now();
    let mut colas = Colas::default();
    colas.set_motor(DisposicionMotor::Operativo);
    colas.admitir(llegada(t, 1, Agente::Lr), t).unwrap();
    let activa = colas.elegir(t).unwrap();

    // La consulta de secuencia 3 termina primero; ambas operaciones mantienen
    // la misma hora de llegada, como las filas legadas con creado_en empatado.
    colas.admitir(llegada(t, 3, Agente::Nannu), t).unwrap();
    colas.admitir(llegada(t, 2, Agente::DanSparks), t).unwrap();
    colas.liberar(activa).unwrap();

    let primera = colas.elegir(t).unwrap();
    assert_eq!(primera.ejecucion_id(), "ejecucion-2");
    colas.liberar(primera).unwrap();
    assert_eq!(colas.elegir(t).unwrap().ejecucion_id(), "ejecucion-3");
}

#[test]
fn deniega_sin_calibracion_o_cuando_el_coste_impide_el_plazo() {
    let t = Instant::now();
    let mut colas = Colas::default();
    assert_eq!(colas.admitir(llegada(t,1,Agente::Lr),t),Err(Rechazo::Indisponible));
    colas.set_motor(DisposicionMotor::Operativo);
    let mut cara = llegada(t,2,Agente::Lr);
    cara.coste = Duration::from_secs(39);
    colas.admitir(cara,t).unwrap();
    let activa = colas.elegir(t).unwrap();
    assert_eq!(colas.admitir(llegada(t,3,Agente::DanSparks),t),Err(Rechazo::Plazo));
    assert_eq!(colas.admitir(llegada(t,4,Agente::DanSparks),t+Duration::from_secs(39)),Err(Rechazo::Proteccion));
    colas.liberar(activa).unwrap();
}

#[test]
fn la_evaluacion_urgente_puede_ir_antes_si_ambos_plazos_siguen_siendoviables() {
    let t = Instant::now();
    let mut colas = Colas::default();
    colas.set_motor(DisposicionMotor::Operativo);
    let mut evaluacion = llegada(t, 1, Agente::Evaluador);
    evaluacion.coste = Duration::from_secs(2);
    evaluacion.vence = t + Duration::from_secs(3);
    colas.admitir(evaluacion, t).unwrap();

    let mut entrevista = llegada(t, 2, Agente::Lr);
    entrevista.coste = Duration::from_secs(5);
    entrevista.vence = t + Duration::from_secs(40);
    colas.admitir(entrevista, t).unwrap();

    let primera = colas.elegir(t).unwrap();
    assert_eq!(primera.ejecucion_id(), "ejecucion-1");
    colas.liberar(primera).unwrap();
    let segunda = colas.elegir(t + Duration::from_secs(2)).unwrap();
    assert_eq!(segunda.ejecucion_id(), "ejecucion-2");
}

#[test]
fn una_llegada_que_termina_sql_antes_no_desplaza_a_una_espera_ya_admitida_fuera_de_plazo() {
    let t = Instant::now();
    let mut colas = Colas::default();
    colas.set_motor(DisposicionMotor::Operativo);
    let mut activo = llegada(t, 1, Agente::Lr);
    activo.coste = Duration::from_secs(5);
    colas.admitir(activo, t).unwrap();
    let permiso = colas.elegir(t).unwrap();
    let mut admitida = llegada(t, 3, Agente::DanSparks);
    admitida.coste = Duration::from_secs(20);
    admitida.vence = t + Duration::from_secs(25);
    colas.admitir(admitida, t).unwrap();
    let mut atrasada_en_sql = llegada(t, 2, Agente::Nannu);
    atrasada_en_sql.coste = Duration::from_secs(1);
    assert_eq!(colas.admitir(atrasada_en_sql, t), Err(Rechazo::Plazo));
    colas.liberar(permiso).unwrap();
    assert_eq!(colas.elegir(t + Duration::from_secs(5)).unwrap().ejecucion_id(), "ejecucion-3");
}

#[test]
fn el_evaluador_usa_el_unico_permiso_sin_perder_la_entrevista_admitida() {
    let t = Instant::now();
    let mut cola = Colas::default();
    cola.set_motor(DisposicionMotor::Operativo);
    cola.admitir(llegada(t,1,Agente::Nannu),t).unwrap();
    let activa=cola.elegir(t).unwrap();
    cola.admitir(llegada(t,2,Agente::DanSparks),t).unwrap();
    let mut evaluacion=llegada(t,3,Agente::Evaluador);
    evaluacion.vence=t+Duration::from_secs(7);
    evaluacion.coste=Duration::from_secs(4);
    cola.admitir(evaluacion,t).unwrap();
    assert!(cola.elegir(t+Duration::from_secs(3)).is_none());
    cola.liberar(activa).unwrap();
    let evaluacion=cola.elegir(t+Duration::from_secs(3)).unwrap();
    assert_eq!(evaluacion.ejecucion_id(),"ejecucion-3");
    assert!(cola.elegir(t+Duration::from_secs(7)).is_none());
    cola.liberar(evaluacion).unwrap();
    assert_eq!(cola.elegir(t+Duration::from_secs(7)).unwrap().ejecucion_id(),"ejecucion-2");
}

#[test]
fn tras_el_plazo_alternan_evaluaciones_y_entrevistas_elegibles() {
    let t = Instant::now();
    let mut cola = Colas::default();
    cola.set_motor(DisposicionMotor::Operativo);
    let evaluar = |n| {
        let mut carga = llegada(t, n, Agente::Evaluador);
        carga.vence = t;
        carga.coste = Duration::from_secs(5);
        carga
    };
    cola.admitir(llegada(t, 1, Agente::Lr), t).unwrap();
    cola.admitir(evaluar(2), t).unwrap();
    let primero = cola.elegir(t).unwrap();
    assert_eq!(primero.ejecucion_id(), "ejecucion-2");
    cola.liberar(primero).unwrap();
    cola.admitir(evaluar(3), t).unwrap();
    let segundo = cola.elegir(t+Duration::from_secs(5)).unwrap();
    assert_eq!(segundo.ejecucion_id(), "ejecucion-1");
    cola.liberar(segundo).unwrap();
    assert_eq!(cola.elegir(t+Duration::from_secs(8)).unwrap().ejecucion_id(), "ejecucion-3");
}

#[test]
fn retira_solo_la_espera_sin_holgura_y_reutiliza_su_cupo() {
    let inicio = Instant::now();
    let mut cola = Colas::default();
    cola.set_motor(DisposicionMotor::Operativo);
    let mut corta = llegada(inicio, 1, Agente::Lr);
    corta.vence = inicio + Duration::from_secs(6);
    cola.admitir(corta, inicio).unwrap();
    cola.admitir(llegada(inicio, 2, Agente::Nannu), inicio).unwrap();

    let limite = inicio + Duration::from_secs(3);
    assert!(cola.retirar_vencidas(limite).is_empty());

    let tarde = limite + Duration::from_millis(1);
    let vencidas = cola.retirar_vencidas(tarde);
    assert_eq!(vencidas.len(), 1);
    assert_eq!(vencidas[0].ejecucion_id, "ejecucion-1");
    assert!(cola.retirar_vencidas(tarde).is_empty());
    cola.admitir(llegada(tarde, 3, Agente::DanSparks), tarde).unwrap();
    assert_eq!(cola.elegir(tarde).unwrap().ejecucion_id(), "ejecucion-2");
}
