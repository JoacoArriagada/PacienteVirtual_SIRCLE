import fs from "fs";

const ARCHIVOS = [
  "memory.current",
  "memory.max",
  "memory.events",
  "memory.swap.current",
  "memory.swap.max",
];
const LIMITE_CONTADOR = 512;

function capturarCgroup(leer, instancia) {
  if (typeof instancia !== "string" || !/^[0-9a-f]{12}$/i.test(instancia)) {
    throw new Error("instancia no verificable");
  }
  const montajes = leer("/proc/self/mountinfo");
  const cgroupSoloLectura = montajes.split("\n").some((linea) => {
    const partes = linea.split(" - ");
    if (partes.length !== 2) return false;
    const montaje = partes[0].split(/\s+/);
    const fuente = partes[1].split(/\s+/);
    return montaje[4] === "/sys/fs/cgroup"
      && montaje[5] !== undefined && montaje[5].split(",").includes("ro")
      && fuente[0] === "cgroup2";
  });
  if (!cgroupSoloLectura) throw new Error("cgroup2 no verificable en solo lectura");

  const contadores = {};
  for (let i = 0; i < ARCHIVOS.length; i += 1) {
    const archivo = ARCHIVOS[i];
    const valor = String(leer(`/sys/fs/cgroup/${archivo}`));
    if (valor.length === 0 || valor.length > LIMITE_CONTADOR) throw new Error("contador fuera de límite");
    contadores[archivo] = valor;
  }
  return { instancia, contadores };
}

function servirCgroup(req) {
  req.headersOut["Cache-Control"] = "no-store";
  try {
    const muestra = capturarCgroup((ruta) => fs.readFileSync(ruta, "utf8"), req.variables.hostname);
    req.headersOut["Content-Type"] = "application/json";
    req.headersOut["X-Sircle-Instancia"] = muestra.instancia;
    req.return(200, JSON.stringify(muestra.contadores));
  } catch (error) {
    req.return(503, "");
  }
}

export default { servirCgroup };
