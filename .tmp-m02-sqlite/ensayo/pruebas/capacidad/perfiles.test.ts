import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { createHash } from "node:crypto";
import { appendFileSync, mkdtempSync, readFileSync, rmSync, rmdirSync, writeFileSync } from "node:fs";
import { createServer, type IncomingMessage, type ServerResponse } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import test from "node:test";
import { setTimeout as esperar } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";

test("los perfiles concilian la ráfaga y observan las sesiones separadas", async () => {
  const carpeta = mkdtempSync(join(tmpdir(), "sircle-capacidad-"));
  const base = join(carpeta, "ensayo.sqlite");
  const salida = join(carpeta, "informe.json");
  const salidaSesiones = join(carpeta, "sesiones.json");
  const salidaM02 = join(carpeta, "m02.json");
  const salidaReintento = join(carpeta, "m02-reintento.json");
  const salidaLectura = join(carpeta, "m02-lectura.json");
  const log = join(carpeta, "backend.log");
  const db = new DatabaseSync(base);
  db.exec(`
    CREATE TABLE rubricas_activas_ensayo (actividad_id TEXT);
    INSERT INTO rubricas_activas_ensayo VALUES ('lr-ensayo');
    CREATE TABLE identidades (id TEXT, rol TEXT);
    CREATE TABLE asignaciones (actividad_id TEXT, estudiante_id TEXT, docente_id TEXT);
  `);
  db.close();
  writeFileSync(log, "Arranque de prueba\n");

  const intentos = new Map<string, { identidad: string; orden: number; lecturas: number;
    solicitudes: string[]; turno?: { turno_id: string; intento_id: string; operacion_id: string; pregunta: string };
    medicion?: { intento_id: string; medicion_id: string }; entrega?: { intento_id: string; entrega_id: string } }>();
  let mezcla = false;
  let m02 = false;
  let m02Reintento = false;
  let estadosConClave = 0;
  let inferenciasActivas = 0;
  const simultaneas = Promise.withResolvers<void>();
  async function esperarInferencias() {
    inferenciasActivas++;
    if (inferenciasActivas === 2) simultaneas.resolve();
    await simultaneas.promise;
    await esperar(20);
  }
  const simulador = createServer(async (peticion, res) => {
    const ruta = peticion.url ?? "";
    if (ruta === "/api/estado") {
      if (m02Reintento && peticion.headers["idempotency-key"]) estadosConClave++;
      return json(res, 200, {
        base: { disponible: true }, despacho: { disponible: true },
        modelo: { nombre: "qwen-prueba", digest_esperado: "huella-de-prueba", disponible: true },
      });
    }
    if (ruta === "/api/tags") return json(res, 200, {
      models: [{ name: "qwen-prueba", digest: "huella-de-prueba", details: { quantization_level: "ensayo" } }],
    });
    if (ruta === "/api/ps") return json(res, 200, { models: [{ name: "qwen-prueba", size_vram: 1024 }] });
    if (ruta === "/api/sesiones") {
      const { identidad } = await cuerpo(peticion);
      res.setHeader("Set-Cookie", "ensayo=" + identidad);
      return json(res, 201, {});
    }
    const identidad = peticion.headers.cookie?.split("=")[1];
    if (!identidad) return json(res, 401, {});
    if (ruta === "/api/intentos") {
      const orden = intentos.size + 1;
      const id = "intento-" + orden;
      intentos.set(id, { identidad, orden, lecturas: 0, solicitudes: [] });
      return json(res, 201, { intento_id: id });
    }
    const direccion = new URL(ruta, "http://127.0.0.1");
    const [, , , id, accion] = direccion.pathname.split("/");
    const intento = intentos.get(id);
    if (!intento || intento.identidad !== identidad) return json(res, 403, {});
    if (accion === "encuestas") return json(res, 200, {});
    if (m02 && accion === "operacion") {
      assert.equal(peticion.method, "GET");
      if (m02Reintento && !intento.turno) return json(res, 200, { estado: "resuelta", accion: "entrevista",
        motivo: "rechazo_sin_envio", operacion_id: `servidor/${intento.orden}` });
      assert.equal(direccion.searchParams.get("operacion_id"), intento.turno?.operacion_id);
      return json(res, 200, { ...intento.turno, revision: 8 });
    }
    if (accion === "mediciones") {
      intento.medicion = { intento_id: id, medicion_id: "medicion-" + id };
      return json(res, 201, intento.medicion);
    }
    if (accion === "entrega") {
      const { revision_esperada } = await cuerpo(peticion);
      if (revision_esperada !== 7) return json(res, 409, {});
      const entrega = { intento_id: id, entrega_id: "entrega-" + id };
      intento.entrega = entrega;
      const inicio = Date.now();
      registrar("SIRCLE_EVALUACION_TOMA", { entrega_id: entrega.entrega_id, inicio_unix_ms: inicio });
      await esperarInferencias();
      registrar("SIRCLE_INFERENCIA_EVALUACION", {
        entrega_id: entrega.entrega_id, operacion_id: "evaluacion-1", inicio_unix_ms: inicio, fin_unix_ms: Date.now(),
      });
      return json(res, 201, entrega);
    }
    if (accion !== "turnos") {
      intento.lecturas++;
      if (!mezcla && intento.orden === 3 && intento.lecturas > 1) return json(res, 503, {});
      return json(res, 200, { intento_id: id, estudiante_id: identidad, revision: 7,
        turnos: intento.turno ? [intento.turno] : [],
        mediciones: intento.medicion ? [intento.medicion] : [], entrega: intento.entrega });
    }
    const { texto } = await cuerpo(peticion);
    const clave = String(peticion.headers["idempotency-key"]);
    intento.solicitudes.push(clave);
    if (m02) {
      assert.equal(peticion.headers["x-revision-esperada"], "7");
      const operacion = `servidor/${intento.orden}`;
      if (m02Reintento && intento.solicitudes.length === 1) {
        res.setHeader("Retry-After", "1");
        return json(res, 429, { codigo: "cola_saturada", reintentable: true });
      }
      intento.turno = { intento_id: id, turno_id: `turno-${id}`, operacion_id: operacion, pregunta: texto };
      if (m02Reintento) return json(res, 201, { ...intento.turno, revision: 8 });
      return json(res, 202, { operacion_id: operacion, estado: "en_curso" });
    }
    const huella = createHash("sha256").update("POST turnos\n" + JSON.stringify(texto)).digest("hex");
    const hash = createHash("sha256");
    for (const parte of [identidad, id, clave, huella]) {
      const longitud = Buffer.alloc(8);
      longitud.writeBigUInt64BE(BigInt(Buffer.byteLength(parte)));
      hash.update(longitud).update(parte);
    }
    const operacion = hash.digest("hex").slice(0, 32);
    const turno = { intento_id: id, operacion_id: operacion, turno_id: "turno-" + id, pregunta: texto };
    if (mezcla) {
      intento.turno = turno;
      const inicio = Date.now();
      registrar("SIRCLE_TURNO_RECIBIDO", { operacion_id: operacion, recibido_unix_ms: inicio });
      registrar("SIRCLE_TRABAJADOR_OPERACION", { operacion_id: operacion, inicio_unix_ms: inicio });
      await esperarInferencias();
      registrar("SIRCLE_INFERENCIA", { operacion_id: operacion, inicio_unix_ms: inicio, fin_unix_ms: Date.now() });
      return json(res, 201, turno);
    }
    if (intento.orden === 1) {
      if (intento.solicitudes.length === 1) return json(res, 503, {});
      if (intento.solicitudes.length === 2) {
        res.setHeader("Retry-After", "1");
        return json(res, 202, { estado: "en_curso", operacion_id: operacion });
      }
      intento.turno = turno;
      const recepcion = Date.now() - 280;
      registrar("SIRCLE_TURNO_RECIBIDO", { operacion_id: operacion, recibido_unix_ms: recepcion });
      registrar("SIRCLE_TRABAJADOR_OPERACION", { operacion_id: operacion, inicio_unix_ms: recepcion + 20 });
      registrar("SIRCLE_INFERENCIA", { operacion_id: operacion, inicio_unix_ms: recepcion + 30, fin_unix_ms: recepcion + 250 });
      registrar("SIRCLE_TURNO_CONFIRMADO", { operacion_id: operacion, confirmado_unix_ms: recepcion + 260 });
      return json(res, 200, turno);
    }
    if (intento.orden === 2) return json(res, 201, turno);
    if (intento.orden === 5) {
      res.setHeader("Retry-After", "20");
      return json(res, 202, { estado: "en_curso", operacion_id: operacion });
    }
    return json(res, 422, {});
  });
  function registrar(evento: string, datos: object) {
    appendFileSync(log, `backend-1  | ${new Date().toISOString()} ${evento} ${JSON.stringify(datos)}\n`);
  }
  try {
    await new Promise<void>((resolve, reject) => {
      simulador.once("error", reject);
      simulador.listen(0, "127.0.0.1", resolve);
    });
    const direccion = simulador.address();
    assert.ok(direccion && typeof direccion !== "string");
    const url = "http://127.0.0.1:" + direccion.port;
    await promisify(execFile)(process.execPath, [
      fileURLToPath(new URL("preguntas_simultaneas.ts", import.meta.url)),
      "--base", base, "--salida", salida, "--url", url, "--ollama-url", url,
      "--log", log, "--usuarios", "5", "--espera-http", "4",
    ], { windowsHide: true });
    const informe = JSON.parse(readFileSync(salida, "utf8"));
    assert.equal(informe.caracter, "exploratorio");
    assert.equal(informe.resultados.dialogo.total, 5);
    assert.equal(informe.resultados.dialogo.completadas, 1);
    assert.equal(informe.conciliacion.cruces, 0);
    assert.equal(informe.conciliacion.historiales_inaccesibles, 1);
    assert.equal(informe.conciliacion.estados_turno.no_conciliado, 1);
    assert.equal(informe.conciliacion.estados_turno.fallido, 1);
    assert.equal(informe.conciliacion.estados_turno.en_curso, 1);
    assert.equal(informe.conciliacion.turnos_con_acuse_en_curso, 2);
    assert.equal(informe.conciliacion.perdidos, 1);
    assert.equal(informe.conciliacion.recuperados, 1);
    assert.equal(informe.conciliacion.esperas_p95_ms, 20);
    assert.equal(informe.conciliacion.pico_inferencias_observadas, 1);
    assert.equal(informe.modelo.vram_pico_bytes, 1024);
    const solicitudes = intentos.get("intento-1")?.solicitudes ?? [];
    assert.equal(solicitudes.length, 3);
    assert.equal(new Set(solicitudes).size, 1);
    const recibidas = informe.muestras.filter((muestra: { intento: string }) => muestra.intento === "intento-1");
    assert.deepEqual(recibidas.map((muestra: { http: number }) => muestra.http), [503, 202, 200]);
    assert.ok(recibidas[2].enviado_ms - recibidas[1].enviado_ms >= 1000);
    assert.ok(informe.turnos.find((turno: { estado: string }) => turno.estado === "recuperado").latencia_hasta_acuse_ms >= 1000);
    assert.equal(intentos.get("intento-4")?.solicitudes.length, 1);

    intentos.clear();
    mezcla = true;
    await promisify(execFile)(process.execPath, [
      fileURLToPath(new URL("sesiones_abiertas.ts", import.meta.url)),
      "--base", base, "--salida", salidaSesiones, "--url", url, "--log", log, "--usuarios", "4", "--espera-http", "4",
    ], { windowsHide: true });
    const sesiones = JSON.parse(readFileSync(salidaSesiones, "utf8"));
    assert.equal(sesiones.conciliacion.historiales_propios, 4);
    assert.equal(sesiones.conciliacion.accesos_ajenos_denegados, 4);
    assert.equal(sesiones.conciliacion.cruces, 0);
    assert.equal(sesiones.conciliacion.escrituras_ausentes, 0);
    assert.equal(sesiones.resultados.entregar.completadas, 1);
    assert.equal(sesiones.telemetria.entregas_con_toma_observada, 1);
    assert.equal(sesiones.telemetria.intervalos_evaluacion, 1);
    assert.equal(sesiones.conciliacion.pico_inferencias_entrevista_observadas, 1);
    assert.equal(sesiones.conciliacion.pico_inferencias_observadas, 2);

    intentos.clear();
    m02 = true;
    await promisify(execFile)(process.execPath, [
      fileURLToPath(new URL("preguntas_simultaneas.ts", import.meta.url)), "--modulo", "m02",
      "--base", base, "--salida", salidaM02, "--url", url, "--usuarios", "4", "--espera-http", "4",
    ], { windowsHide: true });
    const actuales = JSON.parse(readFileSync(salidaM02, "utf8"));
    assert.equal(actuales.serie, "X-rafaga-4");
    assert.equal(actuales.resultados.dialogo.total, 4);
    assert.equal(actuales.resultados.dialogo.completadas, 4);
    assert.equal(actuales.conciliacion.cruces, 0);
    assert.equal(actuales.operaciones_sin_correlacion, 0);
    assert.equal(actuales.intercambios_entrevista.length, 8);
    assert.equal(actuales.intercambios_entrevista.filter((envio: { metodo: string }) => envio.metodo === "POST").length, 4);
    assert.deepEqual([...intentos.values()].map(i => i.solicitudes.length), [1, 1, 1, 1]);

    intentos.clear();
    await promisify(execFile)(process.execPath, [
      fileURLToPath(new URL("sesiones_abiertas.ts", import.meta.url)), "--modulo", "m02", "--lectura-pura",
      "--base", base, "--salida", salidaLectura, "--url", url, "--log", log, "--usuarios", "4", "--espera-http", "4",
    ], { windowsHide: true });
    const lectura = JSON.parse(readFileSync(salidaLectura, "utf8"));
    assert.equal(lectura.serie, "B-lectura-pura");
    assert.deepEqual(lectura.lectura_por_ronda.map(({ ronda, ofrecidas, propias }: { ronda: number; ofrecidas: number; propias: number }) =>
      [ronda, ofrecidas, propias]), [[1, 4, 4], [2, 4, 4]]);
    assert.equal(lectura.conciliacion.cruces, 0);
    assert.equal(lectura.telemetria.intervalos_entrevista + lectura.telemetria.intervalos_evaluacion, 0);
    assert.deepEqual(lectura.intercambios_entrevista, []);
    assert.ok([...intentos.values()].every(i => i.solicitudes.length === 0));

    intentos.clear();
    m02Reintento = true;
    await promisify(execFile)(process.execPath, [
      fileURLToPath(new URL("preguntas_simultaneas.ts", import.meta.url)), "--modulo", "m02", "--autorizar-reintento",
      "--base", base, "--salida", salidaReintento, "--url", url, "--usuarios", "1", "--espera-http", "4",
    ], { windowsHide: true });
    const recuperada = JSON.parse(readFileSync(salidaReintento, "utf8"));
    assert.equal(recuperada.resultados.dialogo.completadas, 1);
    assert.equal(intentos.get("intento-1")?.solicitudes.length, 2);
    assert.equal(estadosConClave, 0);
  } finally {
    await new Promise<void>((resolve) => simulador.close(() => resolve()));
    for (const ruta of [base, salida, salidaSesiones, salidaM02, salidaReintento, salidaLectura, log]) rmSync(ruta, { force: true });
    rmdirSync(carpeta);
  }
});

function json(res: ServerResponse, codigo: number, datos: object) {
  res.writeHead(codigo, { "Content-Type": "application/json" }).end(JSON.stringify(datos));
}

async function cuerpo(peticion: IncomingMessage) {
  let texto = "";
  for await (const bloque of peticion) texto += bloque;
  return JSON.parse(texto);
}

test("la comparación cuenta cada oferta una vez y conserva cada intercambio", async () => {
  const { resumirEntrevistas } = await import("./perfiles.ts");
  const informe = resumirEntrevistas([
    { id: "a", llegada: 0, terminal: 38, acuse: 38, durable: true },
    { id: "b", llegada: 15, terminal: 25, acuse: null, durable: false },
    { id: "c", llegada: 20, terminal: null, acuse: null, durable: true },
    { id: "d", llegada: 40, terminal: null, acuse: null, durable: false },
  ], [
    { operacion: "a", metodo: "POST", estado: 202, duracion: 4 },
    { operacion: "a", metodo: "POST", estado: 202, duracion: 5 },
    { operacion: "a", metodo: "GET", estado: 200, duracion: 6 },
    { operacion: "b", metodo: "POST", estado: 429, duracion: 2 },
    { operacion: "c", metodo: "POST", estado: null, duracion: null },
  ], 50);
  assert.deepEqual(informe.total, { n: 4, completos: 2, censurados: 2, p95: [38, null] });
  assert.deepEqual(informe.confirmadas, { n: 2, completos: 1, censurados: 1, p95: [38, null] });
  assert.deepEqual(informe.confirmacion, { numerador: 2, denominador: 4, tasa: 0.5 });
  assert.deepEqual(informe.fisicas, { envios: 4, respuestas: 3, p95: 5, sondeos: 1 });
  assert.throws(() => resumirEntrevistas([
    { id: "a", llegada: 0, terminal: 8, acuse: 8, durable: true },
    { id: "a", llegada: 0, terminal: 8, acuse: 8, durable: true },
  ], [], 50), /duplicada/);
});

test("percentiles y variaciones distinguen empates, ausencia y cero real", async () => {
  const { percentilComparable, variacion } = await import("./perfiles.ts");
  assert.equal(percentilComparable([], 0.95), null);
  assert.equal(percentilComparable([0], 0.95)?.valor, 0);
  assert.equal(percentilComparable(Array(499).fill(8), 0.99), null);
  assert.deepEqual(percentilComparable([...Array(495).fill(8), 8, 9, 9, 9, 9], 0.99),
    { valor: 8, posicionesPosteriores: 5, superiores: 4 });
  assert.deepEqual(variacion(0, 4), { absoluta: 4, porcentual: null });
  assert.deepEqual(variacion(null, 0), { absoluta: null, porcentual: null });
});

test("una respuesta ambigua o de espera nunca dispara un POST automático", async () => {
  const { ejecutarOfertaComparativa } = await import("./perfiles.ts");
  for (const estado of [202, 409, 429, 500, 502, 503, 504, 599, null]) {
    const ruta = "/api/intentos/propio/turnos";
    const solicitudes: { metodo: string; ruta: string }[] = [];
    let tiempo = 0;
    const resultado = await ejecutarOfertaComparativa({ ruta, intento: "propio",
      clave: "clave-original", revision: 7, texto: "control sintético", hasta: 3000 }, {
      ahora: () => tiempo,
      esperar: async (ms: number) => { tiempo += ms; },
      solicitar: async (entrada: { metodo: string; ruta: string }) => {
        solicitudes.push(entrada);
        if (entrada.metodo === "POST") return { estado, esperaMs: 1000, cuerpo:
          estado === 202 ? { operacion_id: "id/servidor opaco" } : {} };
        return { estado: 200, cuerpo: { intento_id: "propio", turno_id: "turno-1",
          operacion_id: "id/servidor opaco", revision: 8, pregunta: "control sintético" } };
      },
    });
    assert.equal(solicitudes.filter(s => s.metodo === "POST").length, 1, String(estado));
    assert.ok(solicitudes.some(s => s.metodo === "GET"), String(estado));
    assert.equal(resultado.acuse?.operacion_id, "id/servidor opaco");
    assert.equal(resultado.envios.length, 2);
  }
});

test("un fallo 5xx durante el sondeo conserva el ID y vuelve a conciliar solo por GET", async () => {
  const { ejecutarOfertaComparativa } = await import("./perfiles.ts");
  let tiempo = 0;
  const envios: { metodo: string; ruta: string }[] = [];
  const resultado = await ejecutarOfertaComparativa({ ruta: "/api/intentos/i/turnos", intento: "i",
    clave: "clave", revision: 1, texto: "control", hasta: 4000 }, {
    ahora: () => tiempo, esperar: async ms => { tiempo += ms; },
    solicitar: async peticion => {
      envios.push(peticion);
      if (envios.length === 1) return { estado: 202, cuerpo: { operacion_id: "id-opaco" } };
      if (envios.length === 2) return { estado: 502, cuerpo: null };
      return { estado: 200, cuerpo: { intento_id: "i", operacion_id: "id-opaco", turno_id: "t",
        revision: 2, pregunta: "control" } };
    },
  });
  assert.deepEqual(envios.map(e => e.metodo), ["POST", "GET", "GET"]);
  assert.ok(envios.slice(1).every(e => e.ruta.endsWith("operacion_id=id-opaco")));
  assert.equal(resultado.acuse?.operacion_id, "id-opaco");
});

test("un reintento M02 explícito exige fin propio y recuperación de la causa", async () => {
  const { ejecutarOfertaComparativa, conciliarReintento } = await import("./perfiles.ts");
  assert.equal(conciliarReintento("propio", { estado: 200, cuerpo: { intento_id: "ajeno", operacion_id: "opaco",
    estado: "resuelta", accion: "entrevista", motivo: "rechazo_sin_envio" } }), null);
  for (const operativo of [false, true, "error"] as const) {
    const envios: string[] = [];
    let instante = 0;
    const respuesta = await ejecutarOfertaComparativa({ ruta: "/api/intentos/propio/turnos", intento: "propio",
      clave: "misma-clave", revision: 7, texto: "pregunta", hasta: 5000, autorizaReintento: true }, {
      ahora: () => instante,
      esperar: async ms => { instante += ms; },
      solicitar: async envio => {
        envios.push(envio.metodo);
        if (envios.length === 1) return { estado: 429, esperaMs: 2000, cuerpo: { codigo: "cola_saturada", reintentable: true } };
        assert.equal(instante, 2000);
        if (envio.metodo === "GET") return { estado: 200, cuerpo: { operacion_id: "opaco",
          estado: "resuelta", accion: "entrevista", motivo: "rechazo_sin_envio" } };
        assert.equal(envio.cabeceras["Idempotency-Key"], "misma-clave");
        assert.equal(envio.cabeceras["X-Revision-Esperada"], "7");
        return { estado: 201, cuerpo: { intento_id: "propio", turno_id: "turno", operacion_id: "opaco", revision: 8, pregunta: "pregunta" } };
      },
      pruebaConciliacion: resultado => conciliarReintento("propio", resultado),
      recuperacionVerificada: async motivo => {
        if (operativo === "error") throw new Error("No se pudo verificar el servicio");
        return motivo === "cola_saturada" && operativo;
      },
    });
    assert.deepEqual(envios, operativo === true ? ["POST", "GET", "POST"] : ["POST", "GET"]);
    assert.equal(!!respuesta.acuse, operativo === true);
    assert.equal(respuesta.idServidor, "opaco");
  }
});

test("la comparación atribuye llamadas y acuses una vez y mantiene etapas ausentes de M01", async () => {
  const { resumirEventosComparativos } = await import("./perfiles.ts");
  const cobertura = { admision: false, cola: false, llamada: true, acuse: true };
  const llamada = { operacion: "a", etapa: "llamada", ejecucion: "ex1" } as const;
  const acuse = { operacion: "a", etapa: "acuse" } as const;
  assert.deepEqual(resumirEventosComparativos(["a", "b"], [llamada, llamada, acuse, acuse], cobertura),
    { ofrecidas: 2, admitidas: null, rechazadas: null, picoPendientes: null, llamadas: 1, llamadasSinIdentidad: 0, acuses: 1 });
  assert.throws(() => resumirEventosComparativos(["a", "b"],
    [llamada, { ...llamada, operacion: "b" }], cobertura), /dos operaciones/);
  assert.throws(() => resumirEventosComparativos(["a"], [{ ...llamada, operacion: "otra" }], cobertura), /propia/);
  assert.equal(resumirEventosComparativos(["a"], [{ ...llamada, ejecucion: undefined }], cobertura).llamadas, null);
  const conCola = { ...cobertura, cola: true };
  assert.equal(resumirEventosComparativos(["a"], [], conCola).picoPendientes, null);
  assert.equal(resumirEventosComparativos(["a"], [{ operacion: "a", etapa: "cola", pendientes: 0 }], conCola).picoPendientes, 0);
});
