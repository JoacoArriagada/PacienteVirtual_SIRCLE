import { execFile } from "node:child_process";
import { readFile, writeFile } from "node:fs/promises";
import { promisify } from "node:util";
import { performance } from "node:perf_hooks";
import { setTimeout as dormir } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { resolve } from "node:path";
import { calendarioConvivenciaM, ejecutarCalendarioFocal, observarVisibilidad } from "./comparar.ts";
import type { ClienteFocal } from "./comparar.ts";
import { nuevaMuestraObservada, resumirObservacionM } from "./observacion-m.ts";
import type { SolicitudHttpM } from "./observacion-m.ts";

type FuenteRecursosM = {
  servicios: { nombre: string; cgroup: string; procesos?: number[] }[];
  temperatura: { nombre: string; archivo: string }[];
  energia: { nombre: string; archivo: string }[];
  vram?: { nombre: string; archivo: string }[];
  logMotor?: string;
};

type ManifiestoM = {
  tipo: "ensayo_m_observado";
  revision: string;
  servidor: string;
  doble: { healthUrl: string; campoModo?: string };
  ventanas: Parameters<typeof calendarioConvivenciaM>[0];
  sesiones: Record<string, string>;
  docente?: { cookie: string; actividadesPorReferencia: Record<string, string> };
  fuentesRecursos?: FuenteRecursosM;
  logObservador?: string;
  contenedorLogs?: string;
  escalaTiempoPrueba?: number;
};

type Fetch = typeof fetch;
const ejecutarArchivo = promisify(execFile);

function objeto(valor: unknown): Record<string, unknown> {
  return valor !== null && typeof valor === "object" && !Array.isArray(valor)
    ? valor as Record<string, unknown> : {};
}

function validarManifiesto(manifiesto: ManifiestoM) {
  let base: URL;
  let doble: URL;
  try {
    base = new URL(manifiesto.servidor);
    doble = new URL(manifiesto.doble.healthUrl);
  } catch {
    throw new Error("El manifiesto necesita URLs HTTP válidas para el backend y el doble");
  }
  if (manifiesto.tipo !== "ensayo_m_observado" || !/^[a-f0-9]{40}$/.test(manifiesto.revision) ||
      base.protocol !== "http:" || doble.protocol !== "http:" || Object.keys(manifiesto.sesiones).length === 0 ||
      Object.values(manifiesto.sesiones).some(cookie => !/^sircle_sesion=[A-Za-z0-9_-]+$/.test(cookie))) {
    throw new Error("Manifiesto M de ensayo inválido");
  }
  if (manifiesto.escalaTiempoPrueba !== undefined &&
      (!Number.isFinite(manifiesto.escalaTiempoPrueba) || manifiesto.escalaTiempoPrueba < 0.01 ||
        manifiesto.escalaTiempoPrueba > 1)) {
    throw new Error("La escala de prueba M debe estar entre 0,01 y 1");
  }
  if (manifiesto.docente && !/^sircle_sesion=[A-Za-z0-9_-]+$/.test(manifiesto.docente.cookie)) {
    throw new Error("Sesión docente de ensayo inválida");
  }
}

async function leerJson(respuesta: Response): Promise<{ bytes: number; cuerpo: unknown }> {
  const buffer = await respuesta.arrayBuffer();
  const texto = new TextDecoder().decode(buffer);
  let cuerpo: unknown = null;
  if (texto) {
    try { cuerpo = JSON.parse(texto); } catch { cuerpo = null; }
  }
  return { bytes: buffer.byteLength, cuerpo };
}

function referenciaSolicitud(peticion: { ruta: string; cabeceras: Record<string, string> },
  porClave: ReadonlyMap<string, string>, porOperacion: ReadonlyMap<string, string>): string | null {
  const clave = peticion.cabeceras["Idempotency-Key"];
  if (clave && porClave.has(clave)) return porClave.get(clave)!;
  let url: URL;
  try { url = new URL(peticion.ruta, "http://ensayo.local"); } catch { return null; }
  const operacion = url.searchParams.get("operacion_id");
  return operacion ? porOperacion.get(operacion) ?? null : null;
}

function idOperacion(cuerpo: unknown): string | null {
  const fila = objeto(cuerpo);
  const acuse = objeto(fila.acuse);
  for (const dato of [fila.operacion_id, acuse.operacion_id]) {
    if (typeof dato === "string" && dato.length > 0) return dato;
  }
  return null;
}

export function crearClienteMObservado(entrada: {
  origen: string;
  sesiones: Readonly<Record<string, string>>;
  calendario: ReturnType<typeof calendarioConvivenciaM>;
  fetchImpl?: Fetch;
  docente?: ManifiestoM["docente"];
}) {
  const hacerFetch = entrada.fetchImpl ?? fetch;
  const porClave = new Map<string, string>();
  const porOperacion = new Map<string, string>();
  for (const oferta of entrada.calendario.ofertas) {
    if (oferta.clave) porClave.set(oferta.clave, oferta.referencia);
  }
  const solicitudes: SolicitudHttpM[] = [];
  const visibilidad: unknown[] = [];
  const pollers: Promise<void>[] = [];

  async function pedir(referencia: string, cookie: string, metodo: "GET" | "POST", ruta: string,
    cabeceras: Record<string, string>, cuerpo?: unknown, canal: "calendario" | "docente" = "calendario") {
    const muestra = nuevaMuestraObservada();
    const texto = cuerpo === undefined ? undefined : JSON.stringify(cuerpo);
    const inicio = performance.now();
    const bytesSolicitud = texto === undefined ? 0 : Buffer.byteLength(texto, "utf8");
    let estado: number | null = null;
    let bytesRespuesta = 0;
    let datos: unknown = null;
    let esperaMs: number | undefined;
    try {
      const respuesta = await hacerFetch(entrada.origen + ruta, {
        method: metodo,
        headers: { ...cabeceras, cookie, "x-sircle-muestra": muestra, "cache-control": "no-cache",
          accept: "application/json", "content-type": "application/json" },
        ...(texto === undefined ? {} : { body: texto }),
        redirect: "error", cache: "no-store", signal: AbortSignal.timeout(45_000),
      });
      estado = respuesta.status;
      const cuerpoRecibido = await leerJson(respuesta).catch(() => ({ bytes: 0, cuerpo: null }));
      bytesRespuesta = cuerpoRecibido.bytes;
      datos = cuerpoRecibido.cuerpo;
      const retry = respuesta.headers.get("retry-after");
      if (retry !== null && /^\d+$/.test(retry)) esperaMs = Number(retry) * 1000;
    } catch {
      // El resultado conserva estado nulo; no se escribe el cuerpo ni el error, que pueden incluir datos.
    }
    const fin = performance.now();
    solicitudes.push({ referencia, muestra, canal, metodo, estado, duracionMs: Math.max(0, fin - inicio),
      cuerpoSolicitudBytes: bytesSolicitud, cuerpoRespuestaBytes: bytesRespuesta,
      inicioMonotonoMs: inicio, finMonotonoMs: fin });
    const op = idOperacion(datos);
    if (op) porOperacion.set(op, referencia);
    return { estado, cuerpo: datos, esperaMs, muestra };
  }

  function iniciarVisibilidad(referencia: string, entrega: string) {
    const actividad = entrada.docente?.actividadesPorReferencia[referencia];
    if (!entrada.docente || !actividad) return;
    const t0 = performance.now();
    const politica = { actividad, entrega, t0, hasta: t0 + 240_000 };
    let detalleMuestra: string | null = null;
    const tarea = observarVisibilidad(politica, {
      ahora: () => performance.now(),
      esperar: async ms => { await dormir(ms); },
      consultar: async ruta => {
        const res = await pedir(referencia, entrada.docente!.cookie, "GET", ruta, {}, undefined, "docente");
        if (ruta.startsWith("/api/evaluaciones/")) detalleMuestra = res.muestra;
        return { estado: res.estado ?? 0, cuerpo: res.cuerpo };
      },
    }).then(resultado => {
      visibilidad.push({ referencia, entrega, baseTiempo: "acuse_http_cliente", ...resultado,
        detalleMuestra: resultado.deteccionMs === null ? null : detalleMuestra });
    }).catch(() => {
      visibilidad.push({ referencia, entrega, baseTiempo: "acuse_http_cliente", commitMs: null,
        deteccionMs: null, dictamen: "sin_demostrar", motivo: "fallo_observador" });
    });
    pollers.push(tarea);
  }

  const cliente: ClienteFocal = {
    ahora: () => performance.now(),
    esperar: async ms => { await dormir(ms); },
    solicitar: async (sesion, peticion) => {
      const referencia = referenciaSolicitud(peticion, porClave, porOperacion);
      const cookie = entrada.sesiones[sesion];
      if (!referencia || !cookie) return { estado: null, cuerpo: null };
      const resultado = await pedir(referencia, cookie, peticion.metodo, peticion.ruta, peticion.cabeceras, peticion.cuerpo);
      if (peticion.metodo === "POST" && peticion.ruta.endsWith("/entrega") && resultado.estado === 201) {
        const entrega = objeto(resultado.cuerpo).entrega_id;
        if (typeof entrega === "string" && entrega.length > 0) iniciarVisibilidad(referencia, entrega);
      }
      return resultado;
    },
  };
  return { cliente, solicitudes, visibilidad, esperarVisibilidad: async () => { await Promise.all(pollers); } };
}

async function muestrasRecursosHasta(fuentes: FuenteRecursosM, inicioMs: number, corteMs: number, senal: AbortSignal) {
  const { crearObservadorRecursos, observarRecursos } = await import("./recursos.ts");
  const muestra = await crearObservadorRecursos(fuentes as Parameters<typeof crearObservadorRecursos>[0]);
  const muestras: unknown[] = [];
  const desfaseInicioMs = performance.now() - inicioMs;
  try {
    for await (const registro of observarRecursos(muestra, Math.floor(corteMs / 1000) + 1, senal)) {
      muestras.push(registro);
    }
  } catch (error) {
    if (!senal.aborted) throw error;
  }
  if (muestras.length) muestras[0] = { ...objeto(muestras[0]), desfaseInicioMs };
  return muestras;
}

async function traerLog(manifiesto: ManifiestoM): Promise<string> {
  if (manifiesto.logObservador) return readFile(manifiesto.logObservador, "utf8");
  if (!manifiesto.contenedorLogs) return "";
  const docker = process.platform === "win32" ? "docker.exe" : "docker";
  try {
    const { stdout, stderr } = await ejecutarArchivo(docker, ["logs", manifiesto.contenedorLogs],
      { encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });
    return `${stdout}\n${stderr}`;
  } catch {
    return "";
  }
}

export async function ejecutarEnsayoMObservado(manifiesto: ManifiestoM, opciones: { fetchImpl?: Fetch; logObservador?: string } = {}) {
  validarManifiesto(manifiesto);
  const hacerFetch = opciones.fetchImpl ?? fetch;
  const estadoDoble = await hacerFetch(manifiesto.doble.healthUrl, { cache: "no-store", redirect: "error",
    signal: AbortSignal.timeout(5000) });
  const doble = await estadoDoble.json().catch(() => null) as unknown;
  const marca = objeto(doble)[manifiesto.doble.campoModo ?? "modo"];
  if (!estadoDoble.ok || marca !== "doble") throw new Error("El servicio de inferencia no acredita el doble local configurado");
  const estadoBackend = await hacerFetch(new URL("/api/estado", manifiesto.servidor), { cache: "no-store",
    redirect: "error", signal: AbortSignal.timeout(5000) });
  const estado = objeto(await estadoBackend.json().catch(() => null));
  if (!estadoBackend.ok || objeto(estado.base).disponible !== true || objeto(estado.modelo).disponible !== true ||
      objeto(estado.despacho).disponible !== true) throw new Error("El backend de ensayo no acredita base y despacho disponibles");

  const escalaTiempoPrueba = manifiesto.escalaTiempoPrueba ?? 1;
  const calendario = calendarioConvivenciaM(manifiesto.ventanas, escalaTiempoPrueba);
  const rastreo = crearClienteMObservado({ origen: manifiesto.servidor, sesiones: manifiesto.sesiones,
    calendario, fetchImpl: hacerFetch, docente: manifiesto.docente });
  const inicio = performance.now();
  let muestrasRecursos: unknown[] = [];
  let errorRecursos: string | null = null;
  const abortarRecursos = new AbortController();
  const recursos = manifiesto.fuentesRecursos
    ? muestrasRecursosHasta(manifiesto.fuentesRecursos, inicio, calendario.corteMs, abortarRecursos.signal)
      .then(muestras => { muestrasRecursos = muestras; })
      .catch(error => {
        errorRecursos = error && typeof error === "object" && "code" in error ? String(error.code) : "observador_no_disponible";
      })
    : Promise.resolve();
  let resultado: Awaited<ReturnType<typeof ejecutarCalendarioFocal>>;
  try {
    resultado = await ejecutarCalendarioFocal(calendario, rastreo.cliente);
  } catch (error) {
    abortarRecursos.abort();
    await recursos;
    throw error;
  } finally {
    if (!abortarRecursos.signal.aborted) await recursos;
  }
  await rastreo.esperarVisibilidad();
  const log = opciones.logObservador ?? await traerLog(manifiesto);
  const resumen = resumirObservacionM({ resultados: resultado.resultados, solicitudes: rastreo.solicitudes,
    logObservador: log, muestrasRecursos, visibilidad: rastreo.visibilidad });
  return {
    revision: manifiesto.revision,
    modoInferencia: "doble_local",
    calendario: { serie: resultado.serie, escalaTiempoPrueba, t0MonotonoMs: resultado.t0, corteMonotonoMs: resultado.corte,
      corteMs: calendario.corteMs, ofertas: calendario.ofertas.length,
      entrevistas: calendario.ofertas.filter(o => o.accion === "entrevista").length,
      entregas: calendario.ofertas.filter(o => o.accion === "entrega").length },
    resultadoCalendario: { calidad: resultado.calidad, confirmacion: resultado.confirmacion,
      resumen: resultado.resumen, identidades: resultado.identidades, estudiantesActivos: resultado.estudiantesActivos,
      sesiones: resultado.sesiones, resultados: resultado.resultados.map(r => ({ referencia: r.referencia,
        accion: r.accion, agente: r.agente, programadaMs: r.programada - resultado.t0,
        desfaseOfertaMs: r.inicio === null ? null : r.inicio - r.programada,
        terminal: r.terminal !== null, confirmado: r.confirmado !== null && r.confirmado <= resultado.corte,
        util: r.util, envios: r.envios.length })) },
    observacion: resumen,
    estadoObservadorRecursos: manifiesto.fuentesRecursos
      ? errorRecursos ? { disponible: false, causa: errorRecursos }
        : { disponible: muestrasRecursos.length > 0, muestras: muestrasRecursos.length }
      : { disponible: false, causa: "fuentes_recursos_no_configuradas" },
    declaracion: `Ensayo con backend local y doble de inferencia${escalaTiempoPrueba < 1 ? "; calendario comprimido para verificar instrumentación, no equivalente a la serie M" : ""}. Datos locales de esta revisión únicamente; no acredita Qwen, SC-15, perfil físico ni mejora comparativa.`,
  };
}

type ResultadoObservado = Awaited<ReturnType<typeof ejecutarEnsayoMObservado>>;

export function metricasCsv(resultado: ResultadoObservado) {
  const columnas = [
    "referencia", "accion", "agente", "confirmada", "util", "latencia_cliente_ms",
    "http_solicitud_bytes", "http_respuesta_bytes", "ipc_peticion_bytes", "ipc_acuse_bytes", "ipc_ns",
    "begin_immediate_observados", "sqlite_espera_ns", "sqlite_commit_ns",
    "candidatos_proyectados", "antecedentes_proyectados", "instantanea_serializada_bytes",
    "copias_bytes", "sondeos_internos_sqlite", "cpu_sqlite_atribuible_usec",
    "copias_sqlite_transient_bytes", "copias_aplicacion_bytes",
    "cpu_backend_ns", "cpu_trabajador_ns", "cpu_atribuible_operacion_ns",
    "commit_entrega_a_seleccion_ms", "seleccion_a_toma_ms", "toma_a_borrador_ms", "commit_entrega_a_borrador_ms",
    "visibilidad_desde_acuse_ms", "cota_recepcion_docente_desde_commit_ms",
  ];
  const valor = (medida: { n: number; suma: number }) => medida.n ? medida.suma : null;
  const normalizar = (dato: unknown) => {
    if (typeof dato === "number" && Number.isFinite(dato) || typeof dato === "boolean") return String(dato);
    if (typeof dato === "string") return '"' + dato.replaceAll('"', '""') + '"';
    return "";
  };
  const filas = resultado.observacion.operaciones.map(o => [
    o.referencia, o.accion, o.agente, o.confirmada, o.util, o.duracionClienteDesdeInicioMs,
    o.bytesCuerpoHttpSolicitud, o.bytesCuerpoHttpRespuesta, valor(o.bytesIpcPeticion), valor(o.bytesIpcAcuse),
    valor(o.tiempoIpcNs), o.intentosEscrituraObservados, valor(o.esperasBeginImmediate.ns), valor(o.commitsSqlite.ns),
    valor(o.proyeccionesContextuales.candidatas), valor(o.proyeccionesContextuales.antecedentes),
    valor(o.instantaneaEntregaSerializadaBytes), o.copiasBytes, o.sondeosEscritor,
    valor(o.cpuSqliteAtribuibleNs) === null ? null : Math.round(valor(o.cpuSqliteAtribuibleNs)! / 1000),
    o.copiasSqliteTransientBytes, o.copiasAplicacionBytes,
    o.cpuAplicacionNs, o.cpuTrabajadorNs, o.cpuAtribuibleOperacionNs,
    o.evaluacion?.desdeAcuseDurableHastaSeleccionMs, o.evaluacion?.seleccionHastaTomaMs,
    o.evaluacion?.tomaHastaCommitMs, o.evaluacion?.desdeAcuseDurableHastaBorradorMs,
    objeto(o.visibilidad).deteccionMs, o.visibilidad?.cotaRecepcionPositivaDesdeCommitMs,
  ].map(normalizar).join(","));
  return [columnas.join(","), ...filas, ""].join("\n");
}

async function ejecutarCli(argv: string[]) {
  const { parseArgs } = await import("node:util");
  const { values } = parseArgs({ args: argv, options: {
    manifiesto: { type: "string" }, salida: { type: "string" }, metricas: { type: "string" },
  } });
  if (!values.manifiesto || !values.salida) throw new Error("Indicar --manifiesto y --salida nueva");
  const manifiesto = JSON.parse(await readFile(resolve(values.manifiesto), "utf8")) as ManifiestoM;
  const resultado = await ejecutarEnsayoMObservado(manifiesto);
  await writeFile(resolve(values.salida), JSON.stringify(resultado, null, 2) + "\n", { flag: "wx", mode: 0o600 });
  if (values.metricas) await writeFile(resolve(values.metricas), metricasCsv(resultado), { flag: "wx", mode: 0o600 });
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  ejecutarCli(process.argv.slice(2)).catch(error => {
    console.error(error instanceof Error ? error.message : "No se completó el ensayo M observado");
    process.exitCode = 1;
  });
}
