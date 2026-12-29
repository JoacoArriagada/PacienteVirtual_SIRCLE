import assert from "node:assert/strict";
import test from "node:test";
import { ejecutarExploracionX } from "./exploracion.ts";
import type { Calendario, ClienteFocal, OfertaFocal } from "./comparar.ts";

function oferta(grupo: string, actor: number, accion: OfertaFocal["accion"] = "entrevista"): OfertaFocal {
  const referencia = `${grupo}-${actor}`;
  return { referencia, identidad: `alumno-${actor}`, intento: `intento-${actor}`, sesion: `sesion-${actor}`,
    revision: 1, agente: "lr", accion, desdeMs: 0, hastaMs: 40000, clave: referencia,
    ...(accion === "entrevista" ? { texto: "Pregunta de ensayo", rutaEsperada: "contextual" as const } : {}),
    ...(accion === "medicion" ? { toma: { instrumento: "presion", accion: "toma_completa" } } : {}),
  };
}

function guia() {
  const hacer = (n: number, nombre: string, corteMs = 40000, clases: OfertaFocal["accion"][] = ["entrevista"]): Calendario => ({
    serie: "X", corteMs,
    ofertas: Array.from({ length: n }, (_, actor) => oferta(nombre, actor, clases[actor % clases.length])),
  });
  const activos: Calendario = {
    serie: "X", corteMs: 940000,
    ofertas: [0, 300_000, 600_000].flatMap((desdeMs, tramo) =>
      hacer(20, `activos-${tramo}`).ofertas.map(o => ({ ...o, desdeMs, hastaMs: desdeMs + 40_000 }))),
  };
  return {
    "rafaga-4": Array.from({ length: 10 }, (_, i) => hacer(4, `pequena-${i}`)),
    "activos-20": [activos],
    "sesiones-mixtas": [hacer(100, "mixta", 240000, ["lectura", "medicion", "entrevista", "entrega"])],
    "rafaga-100": [hacer(100, "amplia")],
  };
}

function reloj() {
  let ahora = 0;
  let siguiente: NodeJS.Immediate | undefined;
  const esperas: { instante: number; despertar: () => void }[] = [];
  function avanzar() {
    siguiente = undefined;
    ahora = esperas[0].instante;
    while (esperas[0]?.instante === ahora) esperas.shift()!.despertar();
    if (esperas.length) siguiente = setImmediate(avanzar);
  }
  return {
    ahora: () => ahora,
    esperar: (ms: number) => new Promise<void>(despertar => {
      esperas.push({ instante: ahora + ms, despertar });
      esperas.sort((a, b) => a.instante - b.instante);
      siguiente ??= setImmediate(avanzar);
    }),
  };
}

test("X conserva cuatro poblaciones, medición, revisión y restauraciones independientes", async () => {
  const acciones: string[] = [];
  const bases: string[] = [];
  const drenajes: string[] = [];
  const cliente: ClienteFocal = {
    ...reloj(),
    solicitar: async (sesion, p) => {
      const actor = sesion.split("-").at(-1);
      const intento_id = `intento-${actor}`;
      if (p.metodo === "GET") {
        acciones.push("lectura");
        return { estado: 200, cuerpo: { intento_id, estudiante_id: `alumno-${actor}`, revision: 1 } };
      }
      if (p.ruta.endsWith("/mediciones")) {
        acciones.push("medicion");
        assert.equal(p.cabeceras["X-Revision-Esperada"], "1");
        assert.deepEqual(p.cuerpo, { instrumento: "presion", accion: "toma_completa" });
        return { estado: 201, cuerpo: { intento_id, medicion_id: `m-${actor}`, revision: 2 } };
      }
      if (p.ruta.endsWith("/entrega")) {
        acciones.push("entrega");
        assert.deepEqual(p.cuerpo, { revision_esperada: 1 });
        return { estado: 201, cuerpo: { intento_id, entrega_id: `e-${actor}`, revision: 1 } };
      }
      acciones.push("entrevista");
      return { estado: 201, cuerpo: { intento_id, operacion_id: "a".repeat(32), turno_id: "b".repeat(32),
        revision: Number(p.cabeceras["X-Revision-Esperada"]) + 1, respuesta: "Ensayo" } };
    },
  };
  const r = await ejecutarExploracionX(guia(), "doble", {
    async restaurar(escalon) { bases.push(escalon); return { copia: escalon, cliente }; },
    async causaDeProteccion() { return null; },
    async drenarYConciliar(escalon) { drenajes.push(escalon); return true; },
  });
  assert.equal(r.modo, "doble");
  assert.deepEqual(r.niveles.map(n => [n.escalon, n.resultados.length, n.resultados[0].identidades]),
    [["rafaga-4", 10, 4], ["activos-20", 1, 20], ["sesiones-mixtas", 1, 100], ["rafaga-100", 1, 100]]);
  assert.equal(new Set(bases).size, 4);
  assert.equal(drenajes.length, 13);
  const activa = r.niveles[1].resultados[0];
  assert.equal(activa.resultados.length, 60);
  assert.deepEqual([...new Set(activa.resultados.map(o => o.programada - activa.t0))], [0, 300_000, 600_000]);
  const mixta = r.niveles[2].resultados[0];
  assert.equal(mixta.lecturas.propias, 25);
  assert.deepEqual(mixta.confirmacion.porClase.medicion, { numerador: 25, denominador: 25 });
  assert.deepEqual(mixta.confirmacion.porClase.entrega, { numerador: 25, denominador: 25 });
  assert.equal(acciones.filter(a => a === "medicion").length, 25);
});

test("X detiene escalones posteriores si queda una ejecución incierta", async () => {
  const sesiones: string[] = [];
  const r = await ejecutarExploracionX(guia(), "doble", {
    async restaurar(escalon) {
      assert.equal(escalon, "rafaga-4");
      return { copia: "aislada", cliente: {
        ahora: () => 0, esperar: async () => {},
        async solicitar(sesion) { sesiones.push(sesion); return { estado: 403, cuerpo: {} }; },
      } };
    },
    async causaDeProteccion() { return null; },
    async drenarYConciliar() { return false; },
  });
  assert.equal(sesiones.length, 4);
  assert.equal(r.etapa, "rafaga-4");
  assert.deepEqual(r.niveles.map(n => [n.estado, n.ofertasNoEmitidas]),
    [["interrumpido", 36], ["omitido", 60], ["omitido", 100], ["omitido", 100]]);
});

test("X rechaza mezclas incompletas y frena antes de restaurar si hay una guarda activa", async () => {
  const plan = guia();
  plan["sesiones-mixtas"][0].ofertas[0].accion = "entrega";
  const fuente = {
    async restaurar() { throw new Error("No se debe restaurar ninguna copia"); },
    async causaDeProteccion() { return "margen_ram"; },
    async drenarYConciliar() { throw new Error("No se enviaron ofertas"); },
  };
  await assert.rejects(ejecutarExploracionX(plan, "doble", fuente), /25 ofertas/);
  const incompleto = guia();
  incompleto["activos-20"][0].ofertas.pop();
  await assert.rejects(ejecutarExploracionX(incompleto, "doble", fuente), /tres tramos/);
  const r = await ejecutarExploracionX(guia(), "doble", fuente);
  assert.equal(r.etapa, "rafaga-4");
  assert.ok(r.niveles.every(n => n.estado === "omitido" && n.motivo === "margen_ram"));
});
