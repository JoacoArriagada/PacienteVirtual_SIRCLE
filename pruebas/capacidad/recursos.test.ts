import assert from "node:assert/strict";
import { mkdtemp, mkdir, writeFile, rm, readFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { crearObservadorRecursos, leerContadores, observarRecursos } from "./recursos.ts";

test("los siete perfiles declaran la cuota total junto al inicializador y permiten una cuota superior", async () => {
  const otrosMiB = 256 + 512 + 256;
  for (const total of [8, 10, 12, 14, 16, 18, 20]) {
    const contenido = await readFile(new URL(`../../perfiles/${total}g.env`, import.meta.url), "utf8");
    const variable = /^SIRCLE_INFERENCIA_MIB=(\d+)(?:\r?\n)?$/.exec(contenido);
    assert.ok(variable, `Perfil ${total} GiB`);
    assert.equal(Number(variable[1]) + otrosMiB, total * 1024);
  }
  assert.equal(24 * 1024 - otrosMiB, 23552);
});

test("observa cgroups disjuntos sin sumar picos por servicio ni imputar cero", async () => {
  const carpeta = await mkdtemp(join(tmpdir(), "sircle-recursos-"));
  try {
    const a = join(carpeta, "a");
    const b = join(carpeta, "b");
    const anidado = join(a, "hijo");
    await mkdir(anidado, { recursive: true });
    await mkdir(b);
    const fuentes = { servicios: [{ nombre: "a", cgroup: a }, { nombre: "b", cgroup: b }], temperatura: [], energia: [] };
    await writeFile(join(a, "memory.current"), "1024\n");
    await writeFile(join(b, "memory.current"), "3072\n");
    await writeFile(join(a, "memory.peak"), "9999\n");
    await writeFile(join(b, "memory.peak"), "12000\n");
    await writeFile(join(a, "memory.stat"), "anon 500\nfile 524\n");
    const muestra = await crearObservadorRecursos(fuentes);
    const primera = await muestra();
    assert.equal(primera.totalBytes, 4096);
    assert.deepEqual(primera.servicios[0].memoriaDetalle.valor, { anon: 500, file: 524 });
    assert.equal(primera.servicios[0].picoKernel.valor, 9999);
    await rm(join(b, "memory.current"));
    const segunda = await muestra();
    assert.equal(segunda.totalBytes, null);
    assert.deepEqual(segunda.servicios[1].memoria, { valor: null, causa: "ENOENT" });
    await assert.rejects(crearObservadorRecursos({ ...fuentes,
      servicios: [...fuentes.servicios, { nombre: "hijo", cgroup: anidado }] }), /disjuntos/);
    const serie = observarRecursos(muestra, 1);
    const primeraMuestra = await serie.next();
    if (primeraMuestra.done === true) throw new Error("Falta la primera muestra");
    assert.equal(primeraMuestra.value.secuencia, 0);
    await serie.return(undefined);
  } finally {
    await rm(carpeta, { recursive: true, force: true });
  }
});

test("los contadores conservan un cero observado y rechazan entradas ambiguas", () => {
  assert.deepEqual(leerContadores("oom 0\noom_kill 1"), { oom: 0, oom_kill: 1 });
  assert.throws(() => leerContadores("oom 0\noom 1"), /duplicados/);
  assert.throws(() => leerContadores("oom 9007199254740992"), /rango/);
});

test("observa swap, OOM, presión y energía como telemetría sin resolver el despacho", async () => {
  const carpeta = await mkdtemp(join(tmpdir(), "sircle-recursos-guardas-"));
  try {
    const cgroup = join(carpeta, "motor");
    await mkdir(cgroup);
    for (const [archivo, contenido] of [
      ["memory.current", "4096\n"], ["memory.stat", "anon 3072\nfile 1024\n"],
      ["memory.swap.current", "64\n"], ["memory.events", "low 0\noom 1\noom_kill 0\n"],
      ["memory.pressure", "some avg10=1.00 total=1\nfull avg10=5.00 total=2\n"],
      ["memory.peak", "8192\n"], ["cpu.stat", "usage_usec 10\n"],
    ]) await writeFile(join(cgroup, archivo), contenido);
    const temperatura = join(carpeta, "temperatura");
    const energia = join(carpeta, "energia");
    await writeFile(temperatura, "92000\n");
    await writeFile(energia, "0\n");

    const muestra = await crearObservadorRecursos({
      servicios: [{ nombre: "motor", cgroup }],
      temperatura: [{ nombre: "cpu", archivo: temperatura }],
      energia: [{ nombre: "red", archivo: energia }],
    });
    const observada = await muestra();
    assert.deepEqual(observada.servicios[0].swap, { valor: 64, causa: null });
    assert.deepEqual(observada.servicios[0].eventos.valor, { low: 0, oom: 1, oom_kill: 0 });
    assert.equal(observada.servicios[0].presion.valor, 5);
    assert.equal(observada.temperatura[0].valor, 92_000);
    assert.equal(observada.energia[0].valor, 0);
    assert.equal("despacho_autorizado" in observada, false);

    await rm(energia);
    const perdida = await muestra();
    assert.deepEqual(perdida.energia[0], { nombre: "red", valor: null, causa: "ENOENT" });
  } finally {
    await rm(carpeta, { recursive: true, force: true });
  }
});

test("distingue asignaciones de Ollama de los picos simultáneos de cgroup", async () => {
  const { leerAsignacionesMotor, resumirMemoria } = await import("./recursos.ts");
  const fecha = "2026-12-15T12:00:00.000Z";
  const campana = [
    ["load_tensors:          CPU model buffer size =   800 MiB", "pesos", 800],
    ["llama_kv_cache:        CPU KV buffer size =   64.00 MiB", "kv", 64],
    ["llama_memory_recurrent:        CPU RS buffer size =    50.25 MiB", "recurrente", 50.25],
    ["sched_reserve:        CPU compute buffer size =    83.02 MiB", "calculo", 83.02],
    ["srv        update:  - cache state: 0 prompts, 0.000 MiB (limits: 256.000 MiB", "prefijos", 0],
  ] as const;
  for (const [linea, categoria, mib] of campana) {
    const medida = leerAsignacionesMotor(fecha + " " + linea);
    assert.equal(medida?.categoria, categoria);
    assert.equal(medida?.bytesDeclarados, Math.round(mib * 1024 ** 2));
  }
  assert.equal(leerAsignacionesMotor(fecha + " texto clínico de prueba 4 MiB"), null);
  assert.deepEqual(resumirMemoria([
    { totalBytes: 100, monotonoMs: 0 }, { totalBytes: null, monotonoMs: 1000 },
    { totalBytes: 60, monotonoMs: 2000 },
  ], 1000), { n: 3, nValido: 2, mediaMuestreadaBytes: 80, maximoMuestreadoBytes: 100,
    residualPrimeraMuestraBytes: null, picoInstanteBytes: null, causaPico: "sin_contador_conjunto_con_ventana_verificada" });
});
