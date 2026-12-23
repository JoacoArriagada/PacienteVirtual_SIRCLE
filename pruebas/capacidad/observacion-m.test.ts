import assert from "node:assert/strict";
import test from "node:test";
import { leerEventosObservadorM, nuevaMuestraObservada, resumirObservacionM } from "./observacion-m.ts";

test("correlaciona HTTP, IPC, SQLite y latencias por operación sin sacar métricas ausentes", () => {
  const muestra = "0123456789abcdef0123456789abcdef";
  const log = [
    `backend | SIRCLE_OBSERVACION {"id":"arranque-1","etapa":"recepcion","muestra":"${muestra}","monotono_ns":1000000}`,
    `backend | SIRCLE_OBSERVACION {"id":"arranque-1","etapa":"sqlite","cpu_hilo_ns":1700000,"monotono_ns":4000000}`,
    `backend | SIRCLE_OBSERVACION {"id":"arranque-1","etapa":"ipc","peticion_bytes":64,"acuse_bytes":32,"monotono_ns":6000000}`,
    `backend | SIRCLE_OBSERVACION {"id":"arranque-1","etapa":"sqlite_escritura","espera_ns":2000000,"exito":true,"monotono_ns":7000000}`,
    `backend | SIRCLE_OBSERVACION {"id":"arranque-1","etapa":"sqlite_commit","duracion_ns":3000000,"exito":true,"monotono_ns":9000000}`,
    `backend | SIRCLE_OBSERVACION {"id":"arranque-1","etapa":"respuesta","http":201,"monotono_ns":11000000}`,
  ].join("\n");
  const salida = resumirObservacionM({
    resultados: [{ referencia: "m-1-lr-rapida-1", identidad: "id-ficticia", intento: "intento-ficticio",
      agente: "lr", accion: "entrevista", inicio: 10, terminal: 21, confirmado: 21,
      acuse: "operacion-ficticia", util: true,
      envios: [{ metodo: "POST", estado: 201, enviado: 10, recibido: 21 }] }],
    solicitudes: [{ referencia: "m-1-lr-rapida-1", muestra, metodo: "POST", estado: 201, duracionMs: 11,
      cuerpoSolicitudBytes: 89, cuerpoRespuestaBytes: 143 }],
    logObservador: log,
    muestrasRecursos: [
      { monotonoMs: 100.25, servicios: [{ nombre: "api", cpu: { valor: { usage_usec: 50 } }, memoria: { valor: 2048 },
        picoKernel: { valor: 4096 },
        pssProcesos: [{ pid: 12, pss: { valor: 1024 } }] }], observador: { rssBytes: 4096 } },
      { monotonoMs: 1100.75, servicios: [{ nombre: "api", cpu: { valor: { usage_usec: 175 } }, memoria: { valor: 3072 },
        picoKernel: { valor: 8192 },
        pssProcesos: [{ pid: 12, pss: { valor: 1536 } }] }], observador: { rssBytes: 4608 } },
    ],
  });
  assert.equal(salida.validez.rendimientoFisico, false);
  assert.equal(salida.operaciones[0].bytesCuerpoHttpSolicitud, 89);
  assert.equal(salida.operaciones[0].bytesCuerpoHttpRespuesta, 143);
  assert.deepEqual(salida.operaciones[0].latenciaServidorPorSolicitudMs, [10]);
  assert.equal(salida.operaciones[0].bytesIpcPeticion.suma, 64);
  assert.equal(salida.operaciones[0].bytesIpcAcuse.suma, 32);
  assert.equal(salida.operaciones[0].esperasBeginImmediate.ns.suma, 2_000_000);
  assert.equal(salida.operaciones[0].commitsSqlite.ns.suma, 3_000_000);
  assert.equal(salida.operaciones[0].cpuSqliteAtribuibleNs.suma, 1_700_000);
  assert.equal(salida.operaciones[0].sondeosEscritor, null);
  assert.equal(salida.operaciones[0].sondeosSqliteObservados, null);
  assert.equal(salida.operaciones[0].copiasBytes, null);
  assert.equal(salida.recursosServicio.porServicio[0].cpuDeltaObservadoUsec, 125);
  assert.equal(salida.recursosServicio.porServicio[0].memoriaActualMaxMuestreadaBytes, 3072);
  assert.equal(salida.recursosServicio.porServicio[0].memoriaPicoKernelCgroupBytes, 8192);
  assert.deepEqual(salida.recursosServicio.intervaloMonotonoMs, [100.25, 1100.75]);
  assert.equal(salida.recursosServicio.pssMaximoMuestreadoBytesPorProceso[0].maximoBytes, 1536);
  assert.equal(salida.recursosServicio.rssObservadorMaximoBytes, 4608);
  assert.equal(JSON.stringify(salida).includes("operacion-ficticia"), false);
});

test("cuenta eventos inválidos y rechaza muestras HTTP ambiguas", () => {
  const lectura = leerEventosObservadorM("SIRCLE_OBSERVACION {mal\nSIRCLE_OBSERVACION {}\ntexto ajeno");
  assert.equal(lectura.eventos.length, 0);
  assert.equal(lectura.invalidos, 2);
  const muestra = nuevaMuestraObservada();
  assert.match(muestra, /^[a-f0-9]{32}$/);
  const base = { resultados: [{ referencia: "r", identidad: "i", intento: "t", agente: "lr", accion: "entrevista",
    inicio: null, terminal: null, confirmado: null, acuse: null, util: null, envios: [] }],
    logObservador: "", solicitudes: [{ referencia: "r", muestra, metodo: "GET" as const, estado: 200,
      duracionMs: 1, cuerpoSolicitudBytes: 0, cuerpoRespuestaBytes: 0 }] };
  assert.throws(() => resumirObservacionM({ ...base,
    solicitudes: [...base.solicitudes, { ...base.solicitudes[0] }] }), /duplicada/);
});

test("vincula el trabajo asíncrono y la recepción docente al acuse durable de la entrega", () => {
  const entrega = "entrega-ficticia";
  const alta = "a".repeat(32);
  const detalle = "b".repeat(32);
  const evento = (id: string, etapa: string, ms: number, campos: object = {}) =>
    "SIRCLE_OBSERVACION " + JSON.stringify({ id, etapa, monotono_ns: ms * 1_000_000, ...campos });
  const salida = resumirObservacionM({
    resultados: [{ referencia: "m-1-entrega", identidad: "fixture", intento: "intento", agente: "lr",
      accion: "entrega", inicio: 0, terminal: 10, confirmado: 10, acuse: entrega, util: null, envios: [] }],
    solicitudes: [
      { referencia: "m-1-entrega", muestra: alta, metodo: "POST", estado: 201,
        duracionMs: 10, cuerpoSolicitudBytes: 16, cuerpoRespuestaBytes: 32 },
      { referencia: "m-1-entrega", muestra: detalle, canal: "docente", metodo: "GET", estado: 200,
        duracionMs: 20, cuerpoSolicitudBytes: 0, cuerpoRespuestaBytes: 35 },
    ],
    logObservador: [
      evento("alta", "recepcion", 1, { muestra: alta }),
      evento("alta", "materializacion_entrega", 2, { instantanea_bytes: 45 }),
      evento("alta", "sqlite", 3, { cpu_hilo_ns: 420_000, cpu_bloqueante_ns: 450_000,
        sondeos_busy_callback: 6, copias_sqlite_transient_bytes: 41 }),
      evento("alta", "cpu_tarea", 4, { cpu_ns: 120_000 }),
      evento("alta", "copias_integridad_entrega", 3, { bytes_copiados: 27 }),
      evento("alta", "commit_entrega", 4, { entrega }),
      evento("alta", "respuesta", 5, { http: 201 }),
      evento("evaluacion", "seleccion_evaluacion", 15, { entrega }),
      evento("evaluacion", "sqlite_escritura", 20, { espera_ns: 100 }),
      evento("evaluacion", "toma_evaluacion", 25, { entrega }),
      evento("evaluacion", "ipc", 50, { peticion_bytes: 73, duracion_ns: 35, cpu_trabajador_ns: 710_000 }),
      evento("evaluacion", "sqlite", 60, { sondeos_busy_callback: 0, copias_sqlite_transient_bytes: 9,
        cpu_bloqueante_ns: 23_000 }),
      evento("evaluacion", "copia_aplicacion", 80, { bytes_copiados: 5 }),
      evento("evaluacion", "commit_evaluacion", 100, { entrega }),
      evento("evaluacion", "cpu_tarea", 101, { cpu_ns: 17_000 }),
      evento("detalle", "recepcion", 1010, { muestra: detalle }),
      evento("detalle", "respuesta", 1020, { http: 200 }),
    ].join("\n"),
    visibilidad: [{ referencia: "m-1-entrega", detalleMuestra: detalle, deteccionMs: 1022 }],
  });
  const operacion = salida.operaciones[0];
  assert.equal(operacion.instantaneaEntregaSerializadaBytes.suma, 45);
  assert.equal(operacion.cpuSqliteAtribuibleNs.suma, 420_000);
  assert.equal(operacion.sondeosSqliteObservados, 6);
  assert.equal(operacion.sondeosEscritor, 6);
  assert.equal(operacion.copiasIntegridadEntregaBytes.suma, 27);
  assert.equal(operacion.copiasSqliteTransientBytes, 50);
  assert.equal(operacion.copiasAplicacionBytes, 32);
  assert.equal(operacion.copiasBytes, 82);
  assert.equal(operacion.cpuAplicacionNs, 610_000);
  assert.equal(operacion.cpuAtribuibleOperacionNs, 1_320_000);
  assert.equal(operacion.intentosEscrituraObservados, 1);
  assert.equal(operacion.bytesIpcPeticion.suma, 73);
  assert.equal(operacion.tiempoIpcNs.suma, 35);
  assert.equal(operacion.evaluacion?.desdeAcuseDurableHastaBorradorMs, 96);
  assert.equal(operacion.evaluacion?.seleccionHastaTomaMs, 10);
  assert.equal(operacion.visibilidad?.respuestaServidorDesdeCommitMs, 1016);
  assert.equal(operacion.visibilidad?.cotaRecepcionPositivaDesdeCommitMs, 1036);
  assert.equal(salida.observabilidadServidor.solicitudesCorrelacionadas, 2);
  assert.equal(salida.observabilidadServidor.eventosSinReferencia, 0);
});
