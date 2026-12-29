import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync, statfsSync } from "node:fs";
import { join, resolve } from "node:path";
import { setTimeout as esperar } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const MiB = 1024 ** 2;
const presupuesto = { frontend: 256, "sqlite-init": 256, backend: 512, inferencia: 5120 };
const totalBytes = Object.values(presupuesto).reduce((a, b) => a + b) * MiB;
const margenBytes = 2048 * MiB;
type Energia = "red" | "bateria";
type Muestra = ReturnType<typeof leerMemoria> & {
  cpuMiligrados: number; psiFull10: number; red: boolean; bateriaPct: number | null;
};
type Docker = { memoriaBytes: number; cuotas: boolean; swap: boolean; cgroup: string };
type Opciones = { energia: Energia; extraBytes: number; discoMinBytes: number };
type Compose = {
  services: Record<string, {
    mem_limit?: number | string;
    memswap_limit?: number | string;
    container_name?: string;
    network_mode?: string;
    volumes?: { type: string; source: string; target: string }[];
    environment?: Record<string, string>;
  }>;
  networks: Record<string, { name?: string; external?: boolean }>;
  volumes: Record<string, { name?: string; external?: boolean }>;
};
const montajes = {
  frontend: [],
  "sqlite-init": [["sircle-datos", "/var/lib/sircle"]],
  backend: [["sircle-datos", "/var/lib/sircle"]],
  inferencia: [["sircle-pesos", "/root/.ollama"]],
};

export function revisarCompose(config: Compose, proyecto: string, energia?: Energia) {
  for (const servicio of Object.keys(presupuesto) as (keyof typeof presupuesto)[]) {
    const cuota = config.services[servicio];
    const mib = presupuesto[servicio];
    if (Number(cuota?.mem_limit) !== mib * MiB) throw new Error(`${servicio}: cuota de memoria incompatible`);
    if (Number(cuota?.memswap_limit) !== mib * MiB) throw new Error(`${servicio}: cuota de memoria más swap incompatible`);
    if (cuota.container_name || cuota.network_mode) throw new Error(`${servicio}: recurso fuera del proyecto aislado`);
    const montados = cuota.volumes ?? [];
    if (montados.length !== montajes[servicio].length || !montajes[servicio].every(([source, target]) =>
      montados.some(v => v.type === "volume" && v.source === source && v.target === target))) {
      throw new Error(`${servicio}: montaje fuera del proyecto aislado`);
    }
  }
  if (energia) {
    for (const servicio of ["backend", "inferencia"]) {
      const env = config.services[servicio].environment;
      if (env?.SIRCLE_ALIMENTACION !== energia || env.SIRCLE_REGIMEN !== "pausado") {
        throw new Error(`${servicio}: régimen energético o pausa no coincide con el preflight`);
      }
    }
  }
  if (Object.keys(config.services).length !== Object.keys(presupuesto).length) throw new Error("Servicios fuera del presupuesto");
  const red = config.networks.default;
  if (Object.keys(config.networks).length !== 1 || red?.external || red?.name !== `${proyecto}_default`) {
    throw new Error("Red fuera del proyecto aislado");
  }
  const volumenes = ["sircle-datos", "sircle-pesos"];
  for (const volumen of volumenes) {
    const configurado = config.volumes[volumen];
    if (configurado?.external || configurado?.name !== `${proyecto}_${volumen}`) {
      throw new Error(`volumen fuera del proyecto aislado: ${volumen}`);
    }
  }
  return { totalBytes, volumenes: volumenes.map(v => config.volumes[v].name) };
}

export function leerMemoria(texto: string) {
  const leer = (campo: string) => {
    const valores = [...texto.matchAll(new RegExp(`^${campo}:[ \\t]+(\\d+)[ \\t]+kB$`, "gm"))];
    const bytes = Number(valores[0]?.[1]) * 1024;
    if (valores.length !== 1 || !Number.isSafeInteger(bytes)) throw new Error(`/proc/meminfo: ${campo} inválido`);
    return bytes;
  };
  const memoriaBytes = leer("MemTotal");
  const disponibleBytes = leer("MemAvailable");
  if (memoriaBytes === 0 || disponibleBytes > memoriaBytes) throw new Error("/proc/meminfo: MemAvailable fuera de rango");
  return { memoriaBytes, disponibleBytes };
}

export function leerPsi(texto: string) {
  const coincidencias = [...texto.matchAll(/^full avg10=(\d+(?:\.\d+)?)(?: |$)/gm)];
  const valor = Number(coincidencias[0]?.[1]);
  if (coincidencias.length !== 1 || valor > 100) throw new Error("PSI full avg10 inválido");
  return valor;
}

export function evaluarGuardas(opciones: Opciones, muestras: readonly [Muestra, Muestra], docker: Docker | null, discoBytes: number | null) {
  const causas: string[] = [];
  if (!docker || docker.cgroup !== "2" || !docker.cuotas || !docker.swap) causas.push("docker_cgroup_o_limites");
  if (docker && (!Number.isSafeInteger(docker.memoriaBytes) || docker.memoriaBytes < totalBytes)) causas.push("memoria_docker");
  if (docker && muestras.some(m => m.memoriaBytes !== docker.memoriaBytes)) causas.push("memoria_docker_no_atribuible");
  if (discoBytes === null || discoBytes < opciones.discoMinBytes) causas.push("disco");
  if (muestras.some(m => m.disponibleBytes < totalBytes + margenBytes + opciones.extraBytes)) causas.push("margen_de_ram");
  if (muestras.some(m => m.cpuMiligrados > 65_000)) causas.push("temperatura_previa");
  if (muestras.every(m => m.psiFull10 >= 5)) causas.push("presion_memoria");
  if (opciones.energia === "red" && muestras.some(m => !m.red)) causas.push("perdida_de_red");
  if (opciones.energia === "bateria" && muestras.some(m => m.red)) causas.push("regimen_energetico_distinto");
  if (muestras.some(m => !m.red && (m.bateriaPct === null || m.bateriaPct <= 15))) causas.push("bateria_baja");
  return causas;
}

const leer = (ruta: string) => readFileSync(ruta, "utf8").trim();
function entero(valor: string, minimo: number, maximo = Number.MAX_SAFE_INTEGER) {
  const n = Number(valor);
  if (!/^-?\d+$/.test(valor) || !Number.isSafeInteger(n) || n < minimo || n > maximo) throw new Error("Entero fuera de rango");
  return n;
}
function leerAnfitrion() {
  const momento = new Date().toISOString();
  const energia = "/sys/class/power_supply";
  const fuentes = readdirSync(energia).map(n => join(energia, n));
  const redes = fuentes.filter(f => leer(join(f, "type")) === "Mains").map(f => entero(leer(join(f, "online")), 0, 1));
  const baterias = fuentes.filter(f => leer(join(f, "type")) === "Battery").map(f => entero(leer(join(f, "capacity")), 0, 100));
  const hwmon = "/sys/class/hwmon";
  const temperaturas = readdirSync(hwmon).flatMap(n => {
    const sensor = join(hwmon, n);
    if (!["coretemp", "k10temp"].includes(leer(join(sensor, "name")))) return [];
    return readdirSync(sensor)
      .filter(f => /^temp\d+_label$/.test(f) && /^(Package id \d+|Tctl)$/.test(leer(join(sensor, f))))
      .map(f => entero(leer(join(sensor, f.replace(/_label$/, "_input"))), -40_000, 150_000));
  });
  if (!redes.length || !temperaturas.length) throw new Error("Sensores de alimentación o temperatura de CPU sin verificar");
  return { momento, ...leerMemoria(leer("/proc/meminfo")), cpuMiligrados: Math.max(...temperaturas),
    psiFull10: leerPsi(leer("/proc/pressure/memory")), red: redes.includes(1),
    bateriaPct: baterias.length ? Math.min(...baterias) : null };
}

function cliDocker(args: string[]) {
  return execFileSync("docker", args, { encoding: "utf8", timeout: 5000, stdio: ["ignore", "pipe", "pipe"] });
}

async function ejecutar() {
  const [ruta, proyecto, energia, extra, disco, ...resto] = process.argv.slice(2);
  if (!ruta || !/^[a-z0-9][a-z0-9_-]*$/.test(proyecto ?? "") || (energia !== "red" && energia !== "bateria")
      || extra === undefined || disco === undefined || resto.length) {
    throw new Error("Uso: node preflight-6g.ts <clon> <proyecto-compose> <red|bateria> <extra-MiB> <disco-mínimo-MiB>");
  }
  const opciones: Opciones = { energia, extraBytes: entero(extra, 0, Number.MAX_SAFE_INTEGER / MiB) * MiB,
    discoMinBytes: entero(disco, 1, Number.MAX_SAFE_INTEGER / MiB) * MiB };
  const clon = resolve(ruta);
  const perfil = fileURLToPath(new URL("compose-6g.yaml", import.meta.url));
  const config = JSON.parse(cliDocker(["compose", "--project-directory", clon, "-p", proyecto,
    "-f", join(clon, "compose.yaml"), "-f", perfil, "config", "--format", "json"]));
  const cuotas = revisarCompose(config, proyecto, energia);
  let motor: (Docker & { version: string }) | null = null;
  let discoBytes: number | null = null;
  let problemaDocker: string | null = null;
  let problemaDisco: string | null = null;
  let directorioDocker: string | null = null;
  try {
    const endpoint = process.env.DOCKER_CONTEXT || !process.env.DOCKER_HOST
      ? JSON.parse(cliDocker(["context", "inspect"]))[0].Endpoints.docker.Host
      : process.env.DOCKER_HOST;
    if (!endpoint.startsWith("unix:///")) throw new Error("Se requiere un Docker local para relacionar el anfitrión con sus sensores");
    const info = JSON.parse(cliDocker(["info", "--format", "{{json .}}"]));
    if (info.OSType !== "linux") throw new Error("Se requiere un motor de contenedores Linux");
    motor = { memoriaBytes: info.MemTotal, cgroup: String(info.CgroupVersion),
      cuotas: info.MemoryLimit === true, swap: info.SwapLimit === true, version: info.ServerVersion };
    directorioDocker = info.DockerRootDir;
  } catch (error) {
    problemaDocker = typeof error === "object" && error !== null && "status" in error
      ? "Docker no accesible para comprobación local o superó el plazo" : String(error);
  }
  if (directorioDocker) {
    try {
      const espacio = (ruta: string) => {
        const s = statfsSync(ruta);
        if ([0x01021994, 0x858458f6].includes(s.type >>> 0)) {
          throw new Error("El clon o el almacenamiento de Docker usan un sistema de archivos en RAM");
        }
        return s.bavail * s.bsize;
      };
      const libre = Math.min(espacio(clon), espacio(directorioDocker));
      if (!Number.isSafeInteger(libre)) throw new Error("Capacidad de disco sin verificar");
      discoBytes = libre;
    } catch (error) {
      problemaDisco = String(error);
    }
  }
  const primera = leerAnfitrion();
  await esperar(1000);
  const segunda = leerAnfitrion();
  const muestras = [primera, segunda] as const;
  const causas = evaluarGuardas(opciones, muestras, motor, discoBytes);
  console.log(JSON.stringify({ proyecto, perfil: cuotas, opciones, motor, discoBytes, muestras, causas, problemaDocker, problemaDisco,
    margenMinimoBytes: margenBytes, preparacion: causas.length ? "rechazada" : "previa_apta",
    instancia_verificada: false, despacho_autorizado: false }, null, 2));
  if (causas.length) process.exitCode = 2;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  ejecutar().catch(error => {
    console.error(String(error));
    process.exitCode = 2;
  });
}
