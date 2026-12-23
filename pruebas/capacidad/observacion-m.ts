import { randomBytes } from "node:crypto";

export type SolicitudHttpM = {
  referencia: string;
  muestra: string;
  canal?: "calendario" | "docente";
  metodo: "GET" | "POST";
  estado: number | null;
  duracionMs: number;
  cuerpoSolicitudBytes: number;
  cuerpoRespuestaBytes: number;
  inicioMonotonoMs?: number;
  finMonotonoMs?: number;
};

type EventoObservado = Record<string, unknown> & { id: string; etapa: string };
type ResultadoOperacion = {
  referencia: string;
  identidad: string;
  intento: string;
  agente: string;
  accion: string;
  inicio: number | null;
  terminal: number | null;
  confirmado: number | null;
  acuse: string | null;
  util: boolean | null;
  envios: readonly { metodo: "GET" | "POST"; estado: number | null; enviado: number; recibido: number }[];
};

function objeto(valor: unknown): Record<string, unknown> {
  return valor !== null && typeof valor === "object" && !Array.isArray(valor)
    ? valor as Record<string, unknown> : {};
}

function entero(valor: unknown): number | null {
  return typeof valor === "number" && Number.isSafeInteger(valor) && valor >= 0 ? valor : null;
}

function numero(valor: unknown): number | null {
  return typeof valor === "number" && Number.isFinite(valor) && valor >= 0 ? valor : null;
}

export function nuevaMuestraObservada(): string {
  return randomBytes(16).toString("hex");
}

export function leerEventosObservadorM(log: string) {
  const eventos: EventoObservado[] = [];
  let invalidos = 0;
  for (const linea of log.split(/\r?\n/)) {
    const marca = "SIRCLE_OBSERVACION ";
    const inicio = linea.indexOf(marca);
    if (inicio < 0) continue;
    try {
      const fila = objeto(JSON.parse(linea.slice(inicio + marca.length)));
      if (typeof fila.id !== "string" || fila.id.length === 0 || typeof fila.etapa !== "string" || fila.etapa.length === 0) {
        invalidos++;
        continue;
      }
      eventos.push(fila as EventoObservado);
    } catch {
      invalidos++;
    }
  }
  return { eventos, invalidos };
}

function resumirRecursos(muestras: readonly unknown[]) {
  const filas = muestras.map(objeto);
  const monotono = filas.flatMap(f => numero(f.monotonoMs) === null ? [] : [numero(f.monotonoMs)!]);
  const cpu = new Map<string, number[]>();
  const memoria = new Map<string, number[]>();
  const picosMemoria = new Map<string, number[]>();
  const pss = new Map<string, number[]>();
  let rssObservador: number[] = [];
  for (const fila of filas) {
    const servicios = Array.isArray(fila.servicios) ? fila.servicios.map(objeto) : [];
    for (const servicio of servicios) {
      const nombre = typeof servicio.nombre === "string" ? servicio.nombre : "servicio_sin_nombre";
      const contadores = objeto(objeto(servicio.cpu).valor);
      const uso = entero(contadores.usage_usec);
      if (uso !== null) cpu.set(nombre, [...(cpu.get(nombre) ?? []), uso]);
      const bytes = entero(objeto(servicio.memoria).valor);
      if (bytes !== null) memoria.set(nombre, [...(memoria.get(nombre) ?? []), bytes]);
      const pico = entero(objeto(servicio.picoKernel).valor);
      if (pico !== null) picosMemoria.set(nombre, [...(picosMemoria.get(nombre) ?? []), pico]);
      const procesos = Array.isArray(servicio.pssProcesos) ? servicio.pssProcesos.map(objeto) : [];
      for (const proceso of procesos) {
        const pid = entero(proceso.pid);
        const valor = entero(objeto(proceso.pss).valor);
        if (pid !== null && valor !== null) {
          const clave = `${nombre}:${pid}`;
          pss.set(clave, [...(pss.get(clave) ?? []), valor]);
        }
      }
    }
    const rss = entero(objeto(fila.observador).rssBytes);
    if (rss !== null) rssObservador.push(rss);
  }
  const servicios = new Set([...cpu.keys(), ...memoria.keys(), ...picosMemoria.keys()]);
  return {
    muestras: filas.length,
    intervaloMonotonoMs: monotono.length ? [Math.min(...monotono), Math.max(...monotono)] : null,
    porServicio: [...servicios].sort().map(nombre => {
      const c = cpu.get(nombre) ?? [];
      const m = memoria.get(nombre) ?? [];
      return { nombre, cpuUsoAcumuladoInicioUsec: c[0] ?? null, cpuUsoAcumuladoFinUsec: c.at(-1) ?? null,
        cpuDeltaObservadoUsec: c.length > 1 ? Math.max(0, c.at(-1)! - c[0]) : null,
        memoriaActualMaxMuestreadaBytes: m.length ? Math.max(...m) : null,
        memoriaPicoKernelCgroupBytes: (picosMemoria.get(nombre) ?? []).at(-1) ?? null,
        rssProcesoBytes: null };
    }),
    pssMaximoMuestreadoBytesPorProceso: [...pss].sort(([a], [b]) => a.localeCompare(b))
      .map(([proceso, muestrasPss]) => ({ proceso, maximoBytes: Math.max(...muestrasPss) })),
    rssObservadorMaximoBytes: rssObservador.length ? Math.max(...rssObservador) : null,
    nota: "CPU y memoria actual son agregados muestreados; memoriaPicoKernelCgroupBytes puede preceder la ventana. No se imputan a operaciones solapadas ni representan aceptación física.",
  };
}

export function resumirObservacionM(entrada: {
  resultados: readonly ResultadoOperacion[];
  solicitudes: readonly SolicitudHttpM[];
  logObservador: string;
  muestrasRecursos?: readonly unknown[];
  visibilidad?: readonly unknown[];
}) {
  const { eventos, invalidos } = leerEventosObservadorM(entrada.logObservador);
  const referencias = new Set(entrada.resultados.map(r => r.referencia));
  if (referencias.size !== entrada.resultados.length) throw new Error("Referencias M duplicadas");
  const muestraAReferencia = new Map<string, string>();
  const muestrasUnicas = new Set<string>();
  for (const solicitud of entrada.solicitudes) {
    if (!referencias.has(solicitud.referencia) || !/^[a-f0-9]{32}$/.test(solicitud.muestra) ||
        !Number.isFinite(solicitud.duracionMs) || solicitud.duracionMs < 0 ||
        !Number.isSafeInteger(solicitud.cuerpoSolicitudBytes) || solicitud.cuerpoSolicitudBytes < 0 ||
        !Number.isSafeInteger(solicitud.cuerpoRespuestaBytes) || solicitud.cuerpoRespuestaBytes < 0 ||
        muestrasUnicas.has(solicitud.muestra)) throw new Error("Solicitud HTTP M inválida o duplicada");
    muestrasUnicas.add(solicitud.muestra);
    muestraAReferencia.set(solicitud.muestra, solicitud.referencia);
  }

  const idAReferencia = new Map<string, string>();
  let recepcionesSinMuestra = 0;
  for (const evento of eventos.filter(e => e.etapa === "recepcion")) {
    const muestra = evento.muestra;
    if (typeof muestra !== "string" || !/^[a-f0-9]{32}$/.test(muestra)) {
      recepcionesSinMuestra++;
      continue;
    }
    const referencia = muestraAReferencia.get(muestra);
    if (referencia) {
      const previa = idAReferencia.get(evento.id);
      if (previa && previa !== referencia) throw new Error("Una observación de servidor se vinculó a dos referencias");
      idAReferencia.set(evento.id, referencia);
    }
  }
  const porEntrega = new Map(entrada.resultados.flatMap(o => o.accion === "entrega" && o.acuse
    ? [[o.acuse, o.referencia] as const] : []));
  for (const evento of eventos.filter(e => ["seleccion_evaluacion", "toma_evaluacion", "commit_evaluacion"].includes(e.etapa))) {
    const referencia = typeof evento.entrega === "string" ? porEntrega.get(evento.entrega) : undefined;
    if (referencia) {
      const previa = idAReferencia.get(evento.id);
      if (previa && previa !== referencia) throw new Error("Una observación de evaluación se vinculó a dos entregas");
      idAReferencia.set(evento.id, referencia);
    }
  }

  const porOperacion = entrada.resultados.map(operacion => {
    const solicitudes = entrada.solicitudes.filter(s => s.referencia === operacion.referencia);
    const idsServidor = new Set([...idAReferencia].filter(([,ref]) => ref === operacion.referencia).map(([id]) => id));
    const eventosServidor = eventos.filter(e => idsServidor.has(e.id));
    const tiemposServidor = [...idsServidor].flatMap(id => {
      const grupo = eventosServidor.filter(e => e.id === id);
      const entrada = grupo.find(e => e.etapa === "recepcion");
      const salida = grupo.find(e => e.etapa === "respuesta");
      const a = entero(entrada?.monotono_ns);
      const b = entero(salida?.monotono_ns);
      return a !== null && b !== null && b >= a ? [b - a] : [];
    });
    const ipc = eventosServidor.filter(e => e.etapa === "ipc");
    const consultasSqlite = eventosServidor.filter(e => e.etapa === "sqlite");
    const escrituras = eventosServidor.filter(e => e.etapa === "sqlite_escritura");
    const commits = eventosServidor.filter(e => e.etapa === "sqlite_commit");
    const proyecciones = eventosServidor.filter(e => e.etapa === "proyeccion_contextual");
    const materializaciones = eventosServidor.filter(e => e.etapa === "materializacion_entrega");
    const copiasIntegridad = eventosServidor.filter(e => e.etapa === "copias_integridad_entrega");
    const copiasAplicacion = eventosServidor.filter(e => e.etapa === "copia_aplicacion");
    const tareasCpu = eventosServidor.filter(e => e.etapa === "cpu_tarea");
    const sumaCompleta = (filas: readonly EventoObservado[], campo: string) => {
      const valores = filas.map(e => entero(e[campo]));
      return valores.some(v => v === null) ? null : valores.reduce<number>((total, v) => total + v!, 0);
    };
    const coberturaSqlite = consultasSqlite.length > 0;
    const sondeos = coberturaSqlite ? sumaCompleta(consultasSqlite, "sondeos_busy_callback") : null;
    const copiasSqlite = coberturaSqlite ? sumaCompleta(consultasSqlite, "copias_sqlite_transient_bytes") : null;
    const copiasPropias = sumaCompleta([...copiasAplicacion, ...copiasIntegridad], "bytes_copiados");
    const cpuAsincrona = tareasCpu.length ? sumaCompleta(tareasCpu, "cpu_ns") : null;
    const cpuBloqueante = coberturaSqlite ? sumaCompleta(consultasSqlite, "cpu_bloqueante_ns") : null;
    const cpuTrabajador = sumaCompleta(ipc, "cpu_trabajador_ns");
    const cpuAplicacion = cpuAsincrona === null || cpuBloqueante === null ? null : cpuAsincrona + cpuBloqueante;
    const momento = (etapa: string) => {
      const marcas = eventosServidor.filter(e => e.etapa === etapa);
      return marcas.length === 1 ? entero(marcas[0].monotono_ns) : null;
    };
    const entre = (inicio: number | null, fin: number | null) =>
      inicio !== null && fin !== null && fin >= inicio ? (fin - inicio) / 1_000_000 : null;
    const commitEntrega = momento("commit_entrega");
    const seleccion = momento("seleccion_evaluacion");
    const toma = momento("toma_evaluacion");
    const commitEvaluacion = momento("commit_evaluacion");
    const observacionDocente = entrada.visibilidad?.find(v => objeto(v).referencia === operacion.referencia);
    const detalleMuestra = objeto(observacionDocente).detalleMuestra;
    const detalle = solicitudes.find(s => s.muestra === detalleMuestra && s.canal === "docente" && s.estado === 200);
    const idDetalle = eventosServidor.find(e => e.etapa === "recepcion" && e.muestra === detalle?.muestra)?.id;
    const respuestaDetalle = eventosServidor.find(e => e.etapa === "respuesta" && e.id === idDetalle && e.http === 200);
    const diferenciaServidor = entre(commitEntrega, entero(respuestaDetalle?.monotono_ns));
    const suma = (filas: readonly EventoObservado[], campo: string) => {
      const valores = filas.map(e => entero(e[campo])).filter((v): v is number => v !== null);
      return { n: valores.length, suma: valores.reduce((total, valor) => total + valor, 0), maximo: valores.length ? Math.max(...valores) : null };
    };
    return {
      referencia: operacion.referencia,
      accion: operacion.accion,
      agente: operacion.agente,
      confirmada: operacion.confirmado !== null,
      util: operacion.util,
      duracionClienteDesdeInicioMs: operacion.inicio !== null && operacion.terminal !== null
        ? Math.max(0, operacion.terminal - operacion.inicio) : null,
      enviosCalendario: operacion.envios.length,
      solicitudesHttp: solicitudes.map(s => ({ muestra: s.muestra, canal: s.canal ?? "calendario", metodo: s.metodo, estado: s.estado,
        duracionClienteMs: s.duracionMs, cuerpoSolicitudBytes: s.cuerpoSolicitudBytes,
        cuerpoRespuestaBytes: s.cuerpoRespuestaBytes,
        ...(s.inicioMonotonoMs === undefined ? {} : { inicioMonotonoMs: s.inicioMonotonoMs }),
        ...(s.finMonotonoMs === undefined ? {} : { finMonotonoMs: s.finMonotonoMs }) })),
      bytesCuerpoHttpSolicitud: solicitudes.reduce((total, s) => total + s.cuerpoSolicitudBytes, 0),
      bytesCuerpoHttpRespuesta: solicitudes.reduce((total, s) => total + s.cuerpoRespuestaBytes, 0),
      latenciaServidorPorSolicitudMs: tiemposServidor.map(ns => ns / 1_000_000),
      bytesIpcPeticion: suma(ipc, "peticion_bytes"),
      bytesIpcAcuse: suma(ipc, "acuse_bytes"),
      tiempoIpcNs: suma(ipc, "duracion_ns"),
      cpuSqliteAtribuibleNs: suma(consultasSqlite, "cpu_hilo_ns"),
      esperasBeginImmediate: { cantidad: escrituras.length, ns: suma(escrituras, "espera_ns") },
      intentosEscrituraObservados: escrituras.length > 0 ? escrituras.length : null,
      commitsSqlite: { cantidad: commits.length, ns: suma(commits, "duracion_ns") },
      sondeosSqliteObservados: sondeos,
      sondeosEscritor: sondeos,
      copiasBytes: copiasSqlite === null || copiasPropias === null ? null : copiasSqlite + copiasPropias,
      copiasSqliteTransientBytes: copiasSqlite,
      copiasAplicacionBytes: copiasPropias,
      cpuAplicacionNs: cpuAplicacion,
      cpuTrabajadorNs: cpuTrabajador,
      cpuAtribuibleOperacionNs: cpuAplicacion === null || cpuTrabajador === null ? null : cpuAplicacion + cpuTrabajador,
      copiasIntegridadEntregaBytes: suma(copiasIntegridad, "bytes_copiados"),
      proyeccionesContextuales: { candidatas: suma(proyecciones, "candidatos"), antecedentes: suma(proyecciones, "antecedentes") },
      instantaneaEntregaSerializadaBytes: suma(materializaciones, "instantanea_bytes"),
      evaluacion: operacion.accion === "entrega" ? {
        desdeAcuseDurableHastaSeleccionMs: entre(commitEntrega, seleccion),
        seleccionHastaTomaMs: entre(seleccion, toma),
        tomaHastaCommitMs: entre(toma, commitEvaluacion),
        desdeAcuseDurableHastaBorradorMs: entre(commitEntrega, commitEvaluacion),
      } : null,
      visibilidad: observacionDocente ? { ...objeto(observacionDocente),
        respuestaServidorDesdeCommitMs: diferenciaServidor,
        cotaRecepcionPositivaDesdeCommitMs: detalle && diferenciaServidor !== null
          ? diferenciaServidor + detalle.duracionMs : null,
      } : null,
      eventosServidorPorEtapa: Object.fromEntries([...new Set(eventosServidor.map(e => e.etapa))]
        .sort().map(etapa => [etapa, eventosServidor.filter(e => e.etapa === etapa).length])),
    };
  });
  const solicitudesCorrelacionadas = eventos.filter(e => e.etapa === "recepcion" && idAReferencia.has(e.id)).length;
  return {
    modalidad: "backend_ensayo_con_doble_de_inferencia",
    validez: { calendarioYFlujo: true, rendimientoFisico: false, qwenReal: false },
    operaciones: porOperacion,
    observabilidadServidor: {
      eventosAnalizados: eventos.length,
      registrosInvalidos: invalidos,
      solicitudesCorrelacionadas,
      solicitudesHttpRegistradas: entrada.solicitudes.length,
      recepcionesSinMuestra: recepcionesSinMuestra,
      eventosSinReferencia: eventos.filter(e => !idAReferencia.has(e.id)).length,
    },
    recursosServicio: resumirRecursos(entrada.muestrasRecursos ?? []),
    alcanceMetricas: {
      sondeosEscritor: "Entradas al callback nativo busy_timeout en las conexiones correlacionadas, desde apertura hasta cierre.",
      copiasBytes: "Bytes copiados en SQLITE_TRANSIENT, materialización de turnos, instantánea y rúbrica, preparación de texto y claves IPC, lectura de tramas e integridad de entrega. Serialización y bytes transferidos se informan aparte.",
      cpuAtribuibleOperacionNs: "Suma de CPU de polls del backend, clausuras bloqueantes y del proceso trabajador durante el IPC exclusivo. El doble y los servicios de fondo no se prorratean.",
    },
    metricasAusentes: [
      ...(porOperacion.some(o => o.sondeosEscritor === null) ? ["sondeos nativos: cobertura SQLite incompleta o binario ordinario"] : []),
      ...(porOperacion.some(o => o.copiasBytes === null) ? ["copias en las fronteras declaradas: cobertura SQLite incompleta o binario ordinario"] : []),
      ...(porOperacion.some(o => o.cpuAtribuibleOperacionNs === null) ? ["CPU de aplicación: faltan muestras por operación"] : []),
      "RSS del proceso backend: el observador conserva memoria cgroup y PSS atribuible, y su RSS propio; no recoge VmRSS del backend",
      "bytes HTTP de cable: el cliente registra bytes exactos de cuerpos JSON; no captura cabeceras, framing ni TCP",
      "tiempo de espera por entrevista atribuible a CPU: CPU/RSS son agregados del servicio y no se imputan a operaciones concurrentes",
      "visibilidad desde commit de entrega: se acota con la respuesta del servidor y el ida y vuelta del GET positivo si ambos quedan correlacionados",
    ],
  };
}

