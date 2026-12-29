import assert from "node:assert/strict";
import test from "node:test";
import { evaluarGuardas, leerMemoria, leerPsi, revisarCompose } from "./preflight-6g.ts";

const MiB = 1024 ** 2;
const servicio = (mib: number, source?: string, target?: string) => ({
  mem_limit: String(mib * MiB),
  memswap_limit: mib * MiB,
  volumes: source && target ? [{ type: "volume", source, target }] : [],
  environment: source === "sircle-datos" && target === "/var/lib/sircle"
    ? { SIRCLE_ALIMENTACION: "red", SIRCLE_REGIMEN: "pausado" } :
    source === "sircle-pesos" ? { SIRCLE_ALIMENTACION: "red", SIRCLE_REGIMEN: "pausado" } : {},
  container_name: undefined as string | undefined,
});
const config = () => ({
  services: {
    frontend: servicio(256),
    "sqlite-init": servicio(256, "sircle-datos", "/var/lib/sircle"),
    backend: servicio(512, "sircle-datos", "/var/lib/sircle"),
    inferencia: servicio(5120, "sircle-pesos", "/root/.ollama"),
  },
  networks: { default: { name: "m02-a0_default" } },
  volumes: { "sircle-datos": { name: "m02-a0_sircle-datos" }, "sircle-pesos": { name: "m02-a0_sircle-pesos" } },
});
const muestra = () => ({
  memoriaBytes: 16_384 * MiB,
  disponibleBytes: 8_252 * MiB,
  cpuMiligrados: 65_000,
  psiFull10: 0,
  red: true,
  bateriaPct: 60,
});
const engine = () => ({ memoriaBytes: 16_384 * MiB, cuotas: true, swap: true, cgroup: "2" });
const opciones = { energia: "red" as const, extraBytes: 60 * MiB, discoMinBytes: 200 * MiB };

test("exige el reparto exacto, límites de swap iguales y volúmenes aislados", () => {
  const perfil = config();
  assert.equal(revisarCompose(perfil, "m02-a0", "red").totalBytes, 6144 * MiB);
  perfil.services.backend.memswap_limit += MiB;
  assert.throws(() => revisarCompose(perfil, "m02-a0"), /backend.*swap/);
  const compartido = config();
  compartido.volumes["sircle-pesos"].name = "existente_pesos";
  assert.throws(() => revisarCompose(compartido, "m02-a0"), /volumen/);
});

test("exige que la energía configurada y el régimen pausado coincidan con el ensayo", () => {
  const perfil = config();
  perfil.services.backend.environment!.SIRCLE_ALIMENTACION = "bateria";
  perfil.services.inferencia.environment!.SIRCLE_ALIMENTACION = "bateria";
  assert.doesNotThrow(() => revisarCompose(perfil, "m02-a0", "bateria"));
  assert.throws(() => revisarCompose(perfil, "m02-a0", "red"), /régimen energético/);
  perfil.services.backend.environment!.SIRCLE_REGIMEN = "ordinario";
  assert.throws(() => revisarCompose(perfil, "m02-a0", "bateria"), /régimen energético/);
});

test("rechaza montajes compartidos, contenedores fijos y redes ajenas", () => {
  const montaje = config();
  montaje.services.backend.volumes[0].type = "bind";
  assert.throws(() => revisarCompose(montaje, "m02-a0"), /backend.*montaje/);
  const contenedor = config();
  contenedor.services.inferencia.container_name = "ollama";
  assert.throws(() => revisarCompose(contenedor, "m02-a0"), /inferencia.*recurso/);
  const red = config();
  red.networks.default.name = "compartida";
  assert.throws(() => revisarCompose(red, "m02-a0"), /Red fuera/);
});

test("comprueba el margen y la reserva adicional en cada muestra", () => {
  const valida = muestra();
  assert.deepEqual(evaluarGuardas(opciones, [valida, valida], engine(), 1000 * MiB), []);
  const insuficiente = { ...valida, disponibleBytes: 8_252 * MiB - 1 };
  assert.ok(evaluarGuardas(opciones, [valida, insuficiente], engine(), 1000 * MiB).includes("margen_de_ram"));
  const exacta = { ...valida, disponibleBytes: 8192 * MiB };
  const sinExtra = { ...opciones, extraBytes: 0 };
  assert.deepEqual(evaluarGuardas(sinExtra, [exacta, exacta], engine(), 1000 * MiB), []);
  assert.ok(evaluarGuardas(sinExtra, [exacta, { ...exacta, disponibleBytes: exacta.disponibleBytes - 1 }],
    engine(), 1000 * MiB).includes("margen_de_ram"));
});

test("rechaza energía, temperatura, presión sostenida, disco y límites de Docker", () => {
  const alta = { ...muestra(), psiFull10: 5, cpuMiligrados: 65_001, red: false };
  const problemas = evaluarGuardas(opciones, [alta, alta], { ...engine(), memoriaBytes: 6143 * MiB, swap: false }, 199 * MiB);
  assert.deepEqual(problemas.sort(), ["disco", "docker_cgroup_o_limites", "memoria_docker", "memoria_docker_no_atribuible",
    "perdida_de_red", "presion_memoria", "temperatura_previa"].sort());
  const baja = { ...muestra(), red: false, bateriaPct: 15 };
  assert.ok(evaluarGuardas({ ...opciones, energia: "bateria" }, [baja, baja], engine(), 1000 * MiB).includes("bateria_baja"));
});

test("rechaza fuentes ausentes, duplicadas o fuera de rango", () => {
  assert.deepEqual(leerMemoria("MemTotal: 16000 kB\nMemAvailable: 8000 kB\n"), { memoriaBytes: 16_384_000, disponibleBytes: 8_192_000 });
  assert.throws(() => leerMemoria("MemTotal: 100 kB\n"), /MemAvailable/);
  assert.throws(() => leerMemoria("MemTotal: 100 kB\nMemAvailable: 101 kB\n"), /MemAvailable/);
  assert.equal(leerPsi("some avg10=2.00 total=42\nfull avg10=5.00 total=10\n"), 5);
  assert.throws(() => leerPsi("full avg10=101.00 total=42\n"), /PSI/);
  assert.throws(() => leerPsi("full avg10=0.00\nfull avg10=0.00\n"), /PSI/);
});
