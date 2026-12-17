import assert from "node:assert/strict";
import test from "node:test";

const caso = {
  actividad: "actividad-propia", entrega: "entrega-propia", t0: 100,
  hasta: 242_100,
};
const fila = [{ entrega_id: caso.entrega, evaluacion_id: "evaluacion" }];
const borradorCompleto = {
  evaluacion_id: "evaluacion", entrega_id: caso.entrega, rubrica_sha256: "huella-prueba",
  borrador: { entrega_id: caso.entrega, rubrica_sha256: "huella-prueba",
    observaciones: [{ criterio_id: "criterio", estado: "observable" }] },
  revision_actual: { revision: 1, anterior: null, puntaje: { criterios: [{ criterio_id: "criterio", credito: 1 }] } },
  publicacion: null,
};

for (const latencia of [239_000, 240_000, 241_000]) {
  test(`visibilidad docente se mide al recibir el detalle en ${latencia} ms`, async () => {
    const { observarVisibilidad } = await import("./comparar.ts");
    let ahora = caso.t0;
    const resultado = await observarVisibilidad(caso, {
      ahora: () => ahora,
      commitMs: () => 1000,
      esperar: async (ms: number) => { ahora += ms; },
      consultar: async (ruta: string) => {
        if (ruta.endsWith("/entregas")) return { estado: 200, cuerpo: fila };
        return { estado: 200, cuerpo: ahora - caso.t0 < latencia
          ? { ...borradorCompleto, borrador: { ...borradorCompleto.borrador, observaciones: [] } }
          : borradorCompleto };
      },
    });
    assert.equal(resultado.deteccionMs, latencia);
    assert.equal(resultado.dictamen, latencia <= 240_000 ? "cumple" : "tardia");
    assert.equal(resultado.ultimoNegativoMs, latencia - 1000);
    assert.equal(resultado.commitMs, 1000);
  });
}

test("omite rondas solapadas y separa una sesión inválida del incumplimiento", async () => {
  const { observarVisibilidad } = await import("./comparar.ts");
  let ahora = caso.t0;
  let consultas = 0;
  const resultado = await observarVisibilidad({ ...caso, hasta: 4000 }, {
    ahora: () => ahora,
    esperar: async (ms: number) => { ahora += ms; },
    consultar: async () => {
      consultas++;
      if (consultas === 1) {
        ahora += 1500;
        return { estado: 200, cuerpo: [] };
      }
      return { estado: 401, cuerpo: {} };
    },
  });
  assert.equal(resultado.dictamen, "sin_demostrar");
  assert.equal(resultado.deteccionMs, null);
  assert.deepEqual(resultado.omitidas, [2000]);
  assert.equal(consultas, 2);
});
