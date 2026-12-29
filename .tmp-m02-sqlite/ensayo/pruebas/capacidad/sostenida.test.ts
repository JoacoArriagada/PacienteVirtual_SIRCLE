import assert from "node:assert/strict";
import test from "node:test";
import { ejecutarSostenida } from "./sostenida.ts";
import type { ClienteFocal } from "./comparar.ts";

function reloj() {
  let ahora = 0;
  let pendiente: NodeJS.Immediate | undefined;
  const alarmas: { cuando: number; avisar(): void }[] = [];
  function avanzar() {
    pendiente = undefined;
    ahora = alarmas[0].cuando;
    while (alarmas[0]?.cuando === ahora) alarmas.shift()!.avisar();
    if (alarmas.length > 0) pendiente = setImmediate(avanzar);
  }
  return {
    ahora: () => ahora,
    esperar: (ms: number) => new Promise<void>(avisar => {
      alarmas.push({ cuando: ahora + ms, avisar });
      alarmas.sort((a, b) => a.cuando - b.cuando);
      pendiente ??= setImmediate(avanzar);
    }),
  };
}

function tramo(agente: "lr" | "nannu" | "dan_sparks", cantidad = 2) {
  return { agente, identidad: "alumno-" + agente, intento: "intento-" + agente,
    sesion: "sesion-" + agente, revision: 1,
    preguntas: Array.from({ length: cantidad }, (_, i) => ({
      referencia: agente + "-" + i, texto: "Pregunta de ensayo " + i,
    })),
  };
}

function fuente({ fallo = false } = {}) {
  const tiempo = reloj();
  const llegadas: { sesion: string; instante: number; revision: string }[] = [];
  const cliente: ClienteFocal = {
    ...tiempo,
    async solicitar(sesion, peticion) {
      if (peticion.metodo === "GET") return { estado: 404, cuerpo: {} };
      const revision = peticion.cabeceras["X-Revision-Esperada"];
      llegadas.push({ sesion, instante: tiempo.ahora(), revision });
      await tiempo.esperar(sesion === "sesion-lr" ? 5_000 : 10_000);
      if (fallo) return { estado: 503, cuerpo: { codigo: "proteccion_recursos" } };
      return { estado: 201, cuerpo: {
        intento_id: peticion.ruta.split("/")[3],
        operacion_id: "a".repeat(32), turno_id: "b".repeat(32), revision: Number(revision) + 1,
        pregunta: (peticion.cuerpo as { texto: string }).texto,
      } };
    },
  };
  return { cliente, llegadas, causaDeProteccion: async () => null, finVerificado: async () => !fallo };
}

test("D conserva los 35 y 50 segundos después de cada respuesta y la revisión confirmada", async () => {
  const banco = fuente();
  const r = await ejecutarSostenida({ perfil: "D", minutos: 15, actores: [tramo("lr"), tramo("dan_sparks")] }, banco);
  assert.deepEqual(banco.llegadas, [
    { sesion: "sesion-lr", instante: 0, revision: "1" },
    { sesion: "sesion-dan_sparks", instante: 0, revision: "1" },
    { sesion: "sesion-lr", instante: 40_000, revision: "2" },
    { sesion: "sesion-dan_sparks", instante: 60_000, revision: "2" },
  ]);
  assert.equal(r.actores[0].fin, "guion_agotado");
  assert.equal(r.actores[1].fin, "guion_agotado");
  assert.equal(r.cortes[0].confirmadas, 4);
  assert.equal(r.cortes[0].alcanzado, false);
});

test("U rota a los 20 y 40 minutos en orden fijo y conserva los cortes", async () => {
  const banco = fuente();
  const r = await ejecutarSostenida({ perfil: "U", actores: [tramo("nannu"), tramo("dan_sparks"), tramo("lr")] }, banco);
  assert.deepEqual(banco.llegadas.map(o => o.instante), [0, 22_000, 1_200_000, 1_222_000, 2_400_000, 2_417_000]);
  assert.deepEqual(r.cortes.map(c => [c.minutos, c.ofrecidas, c.alcanzado]), [
    [15, 2, true], [30, 4, true], [60, 6, false],
  ]);
});

test("U no pasa al paciente siguiente si no se acredita el fin de la operación", async () => {
  const banco = fuente({ fallo: true });
  const r = await ejecutarSostenida({ perfil: "U", actores: [tramo("nannu"), tramo("dan_sparks"), tramo("lr")] }, banco);
  assert.equal(banco.llegadas.length, 1);
  assert.deepEqual(r.actores.map(a => a.fin), ["fin_sin_acreditar", "fin_sin_acreditar", "fin_sin_acreditar"]);
  assert.deepEqual(r.actores.map(a => a.sinEmitir), [1, 2, 2]);
});

test("D deja sin emitir el resto del guion al llegar al corte de oferta", async () => {
  const banco = fuente();
  const r = await ejecutarSostenida({ perfil: "D", minutos: 15, actores: [tramo("lr", 40), tramo("dan_sparks", 40)] }, banco);
  assert.equal(r.cortes[0].alcanzado, true);
  assert.deepEqual(r.actores.map(a => a.fin), ["corte", "corte"]);
  assert.ok(banco.llegadas.every(o => o.instante < 900_000));
  assert.equal(r.cortes[0].ofrecidas + r.actores.reduce((n, a) => n + a.sinEmitir, 0), 80);
});
