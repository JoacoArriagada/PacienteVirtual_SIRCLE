import { open, readFile, realpath } from "node:fs/promises";
import { isAbsolute, join, relative, sep } from "node:path";
import { performance } from "node:perf_hooks";
import { setTimeout as dormir } from "node:timers/promises";

type Servicio = { nombre: string; cgroup: string; procesos?: readonly number[] };
type Sensor = { nombre: string; archivo: string };
type Fuentes = {
  servicios: readonly Servicio[];
  temperatura: readonly Sensor[];
  energia: readonly Sensor[];
  vram?: readonly Sensor[];
  logMotor?: string;
};
type Contadores = Record<string, number>;

function entero(valor: string): number {
  if (!/^\d+$/.test(valor)) throw new Error("Contador inválido");
  const n = Number(valor);
  if (!Number.isSafeInteger(n)) throw new Error("Contador fuera de rango");
  return n;
}

export function leerContadores(texto: string): Contadores {
  const valores = new Map<string, number>();
  for (const fila of texto.trim().split("\n")) {
    const campo = /^([\w.]+)\s+(\d+)$/.exec(fila.trim());
    if (!campo || valores.has(campo[1])) throw new Error("Contadores incompletos o duplicados");
    valores.set(campo[1], entero(campo[2]));
  }
  return Object.fromEntries(valores);
}

function psi(texto: string) {
  const campo = /^full avg10=(\d+(?:\.\d+)?)(?: |$)/m.exec(texto);
  const valor = Number(campo?.[1]);
  if (!Number.isFinite(valor) || valor > 100) throw new Error("PSI no verificable");
  return valor;
}

function desciende(raiz: string, ruta: string) {
  const interior = relative(raiz, ruta);
  return interior !== ".." && !interior.startsWith(`..${sep}`) && !isAbsolute(interior);
}

async function lectura<T>(archivo: string, interpretar: (texto: string) => T) {
  try {
    return { valor: interpretar((await readFile(archivo, "utf8")).trim()), causa: null };
  } catch (error) {
    const causa = error && typeof error === "object" && "code" in error ? String(error.code) : "lectura_invalida";
    return { valor: null, causa };
  }
}

async function colaMotor(archivo: string) {
  try {
    const fichero = await open(archivo, "r");
    try {
      const longitud = (await fichero.stat()).size;
      const bytes = Buffer.alloc(Math.min(longitud, 256 * 1024));
      const leido = await fichero.read(bytes, 0, bytes.length, longitud - bytes.length);
      const texto = bytes.subarray(0, leido.bytesRead).toString("utf8");
      const lineas = longitud > bytes.length ? texto.slice(texto.indexOf("\n") + 1) : texto;
      return { valor: lineas.split("\n").map(leerAsignacionesMotor)
        .filter((v): v is RegistroAsignacion => v !== null), causa: null };
    } finally {
      await fichero.close();
    }
  } catch (error) {
    return { valor: null, causa: error && typeof error === "object" && "code" in error ? String(error.code) : "lectura_invalida" };
  }
}

async function pss(cgroup: string, pid: number) {
  const listado = join(cgroup, "cgroup.procs");
  const pertenece = (texto: string) => texto.split("\n").includes(String(pid));
  const antes = await lectura(listado, pertenece);
  if (antes.valor !== true) return { valor: null, causa: antes.causa ?? "pid_no_atribuible" };
  const memoria = await lectura(`/proc/${pid}/smaps_rollup`, texto => {
    const campo = /^Pss:\s+(\d+)\s+kB$/m.exec(texto);
    if (!campo) throw new Error("PSS no verificable");
    return entero(campo[1]) * 1024;
  });
  const despues = await lectura(listado, pertenece);
  return despues.valor === true ? memoria : { valor: null, causa: despues.causa ?? "pid_no_atribuible" };
}

async function medirServicio(servicio: Servicio) {
  const { nombre, cgroup, procesos = [] } = servicio;
  const [memoria, memoriaDetalle, swap, eventos, cpu, presion, picoKernel, pssProcesos] = await Promise.all([
    lectura(join(cgroup, "memory.current"), entero),
    lectura(join(cgroup, "memory.stat"), leerContadores),
    lectura(join(cgroup, "memory.swap.current"), entero),
    lectura(join(cgroup, "memory.events"), leerContadores),
    lectura(join(cgroup, "cpu.stat"), leerContadores),
    lectura(join(cgroup, "memory.pressure"), psi),
    lectura(join(cgroup, "memory.peak"), entero),
    Promise.all(procesos.map(async pid => ({ pid, pss: await pss(cgroup, pid) }))),
  ]);
  return { nombre, memoria, memoriaDetalle, swap, eventos, cpu, presion, picoKernel, pssProcesos };
}

async function sensores(fuentes: readonly Sensor[]) {
  return Promise.all(fuentes.map(async sensor => ({
    nombre: sensor.nombre,
    ...await lectura(sensor.archivo, texto => {
      const valor = Number(texto);
      if (!/^-?\d+$/.test(texto) || !Number.isSafeInteger(valor)) throw new Error("Sensor no verificable");
      return valor;
    }),
  })));
}

export async function crearObservadorRecursos(fuentes: Fuentes) {
  if (fuentes.servicios.length === 0) throw new Error("Faltan servicios de ensayo");
  const vistos = new Set<string>();
  const procesos = new Set<number>();
  const servicios: Servicio[] = [];
  for (const servicio of fuentes.servicios) {
    if (vistos.has(servicio.nombre)) throw new Error("Servicio repetido");
    vistos.add(servicio.nombre);
    const cgroup = await realpath(servicio.cgroup);
    if (servicios.some(s => desciende(s.cgroup, cgroup) || desciende(cgroup, s.cgroup))) {
      throw new Error("Los cgroups deben ser disjuntos");
    }
    for (const pid of servicio.procesos ?? []) {
      if (!Number.isSafeInteger(pid) || pid < 1 || procesos.has(pid)) throw new Error("PID inválido o repetido");
      procesos.add(pid);
    }
    servicios.push({ ...servicio, cgroup });
  }
  return async function muestra() {
    const inicio = performance.now();
    const cpuInicial = process.cpuUsage();
    const [medidas, memoriaHost, presionHost, temperatura, energia, vram, logMotor] = await Promise.all([
      Promise.all(servicios.map(medirServicio)),
      lectura("/proc/meminfo", texto => {
        const campo = /^MemAvailable:\s+(\d+)\s+kB$/m.exec(texto);
        if (!campo) throw new Error("Memoria no verificable");
        return entero(campo[1]) * 1024;
      }),
      lectura("/proc/pressure/memory", psi),
      sensores(fuentes.temperatura), sensores(fuentes.energia), sensores(fuentes.vram ?? []),
      fuentes.logMotor ? colaMotor(fuentes.logMotor) : Promise.resolve(null),
    ]);
    const totalBytes = medidas.every(s => s.memoria.valor !== null)
      ? medidas.reduce((total, s) => total + (s.memoria.valor ?? 0), 0) : null;
    return { utc: new Date().toISOString(), monotonoMs: inicio, duracionMs: performance.now() - inicio,
      totalBytes, servicios: medidas, memoriaHost, presionHost, temperatura, energia, vram, logMotor,
      observador: { cpuUs: process.cpuUsage(cpuInicial), rssBytes: process.memoryUsage.rss() } };
  };
}

export async function* observarRecursos(
  muestra: Awaited<ReturnType<typeof crearObservadorRecursos>>, cantidad: number, senal?: AbortSignal,
) {
  if (!Number.isSafeInteger(cantidad) || cantidad < 1) throw new Error("Cantidad de muestras inválida");
  const t0 = performance.now();
  for (let i = 0; i < cantidad && !senal?.aborted; i++) {
    const atraso = performance.now() - t0 - 1000 * i;
    if (atraso >= 1000) {
      yield { secuencia: i, omitida: "intervalo_superado" };
      continue;
    }
    if (atraso < 0) await dormir(-atraso, undefined, { signal: senal });
    yield { secuencia: i, ...await muestra() };
  }
}

type CategoriaAsignacion = "pesos" | "kv" | "recurrente" | "prefijos" | "calculo" | "calculo_meta";
type RegistroAsignacion = {
  utcMs: number;
  categoria: CategoriaAsignacion;
  bytesDeclarados: number;
  ubicacion: string | null;
  entradas: number | null;
};
const lineasRunner: { categoria: CategoriaAsignacion; patron: RegExp }[] = [
  { categoria: "pesos", patron: /(?:^|\s)load_tensors:\s+(\w+) model buffer size =\s+([\d.]+) MiB$/ },
  { categoria: "kv", patron: /(?:^|\s)llama_kv_cache:\s+(\w+) KV buffer size =\s+([\d.]+) MiB$/ },
  { categoria: "recurrente", patron: /(?:^|\s)llama_memory_recurrent:\s+(\w+) RS buffer size =\s+([\d.]+) MiB$/ },
  { categoria: "calculo", patron: /(?:^|\s)sched_reserve:\s+(\w+) compute buffer size =\s+([\d.]+) MiB$/ },
  { categoria: "calculo_meta", patron: /(?:^|\s)reserve_compute_meta:\s+(\w+) compute buffer size =\s+([\d.]+) MiB$/ },
  { categoria: "prefijos", patron: /(?:^|\s)srv\s+update:\s+- cache state:\s+(\d+) prompts, ([\d.]+) MiB \(limits:/ },
];

// Los registros del runner describen asignaciones, no RSS. No se suman al cgroup
// ni entre líneas, pues dos avisos pueden corresponder al mismo búfer o a otra carga.
export function leerAsignacionesMotor(linea: string): RegistroAsignacion | null {
  const fecha = /^\S+/.exec(linea)?.[0];
  if (!fecha || !/^\d{4}-\d{2}-\d{2}T.*Z$/.test(fecha)) return null;
  const utcMs = Date.parse(fecha);
  if (!Number.isFinite(utcMs)) return null;
  for (const { categoria, patron } of lineasRunner) {
    const coincidencia = patron.exec(linea);
    if (!coincidencia) continue;
    const bytesDeclarados = Math.round(Number(coincidencia[2]) * 1024 ** 2);
    if (!Number.isSafeInteger(bytesDeclarados)) return null;
    return { utcMs, categoria, bytesDeclarados,
      ubicacion: categoria === "prefijos" ? null : coincidencia[1],
      entradas: categoria === "prefijos" ? entero(coincidencia[1]) : null };
  }
  return null;
}

export function resumirMemoria(
  muestras: readonly { totalBytes: number | null; monotonoMs: number }[],
  desdeReposoMs: number,
) {
  const validas = muestras.flatMap(m => m.totalBytes === null ? [] : [m.totalBytes]);
  return {
    n: muestras.length,
    nValido: validas.length,
    mediaMuestreadaBytes: validas.length ? validas.reduce((a, b) => a + b, 0) / validas.length : null,
    maximoMuestreadoBytes: validas.length ? validas.reduce((a, b) => Math.max(a, b)) : null,
    residualPrimeraMuestraBytes: muestras.find(m => m.monotonoMs >= desdeReposoMs)?.totalBytes ?? null,
    picoInstanteBytes: null,
    causaPico: "sin_contador_conjunto_con_ventana_verificada",
  };
}

async function ejecutarCli() {
  const { parseArgs } = await import("node:util");
  const { open } = await import("node:fs/promises");
  const { resolve } = await import("node:path");
  const { values } = parseArgs({ options: {
    fuentes: { type: "string" }, salida: { type: "string" }, muestras: { type: "string" },
  } });
  if (!values.fuentes || !values.salida || !values.muestras || !/^\d+$/.test(values.muestras)) {
    throw new Error("Indicar --fuentes, --salida nueva y --muestras");
  }
  const cantidad = entero(values.muestras);
  const fuentes = JSON.parse(await readFile(resolve(values.fuentes), "utf8")) as Fuentes;
  const muestra = await crearObservadorRecursos(fuentes);
  const salida = await open(resolve(values.salida), "wx", 0o600);
  try {
    for await (const registro of observarRecursos(muestra, cantidad)) {
      await salida.writeFile(JSON.stringify(registro) + "\n");
    }
  } finally {
    await salida.close();
  }
}

const { fileURLToPath } = await import("node:url");
const { resolve } = await import("node:path");
if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  ejecutarCli().catch(error => {
    console.error(error instanceof Error ? error.message : "No se pudo registrar la serie");
    process.exitCode = 1;
  });
}
