import assert from "node:assert/strict";
import test from "node:test";

import { api, ErrorHttp } from "../dist/app/api.js";

async function conRespuesta(respuesta, comprobar) {
  const fetchOriginal = globalThis.fetch;
  globalThis.fetch = async () => respuesta;
  try {
    await assert.rejects(api("/intentos/prueba/turnos"), comprobar);
  } finally {
    globalThis.fetch = fetchOriginal;
  }
}

test("api expone motivo, retry-after y reintentabilidad para 429", async () => {
  await conRespuesta(new Response(JSON.stringify({
    mensaje: "La cola está llena.", codigo: "sin_cupo", reintentable: true,
  }), { status: 429, headers: { "Retry-After": "3", "Content-Type": "application/json" } }), error => {
    assert.ok(error instanceof ErrorHttp);
    assert.equal(error.estado, 429);
    assert.equal(error.codigo, "sin_cupo");
    assert.equal(error.motivo, "sin_cupo");
    assert.equal(error.reintentable, true);
    assert.equal(error.esperaMs, 3000);
    return true;
  });
});

test("api expone protección 503 y desaconseja el reintento automático", async () => {
  await conRespuesta(new Response(JSON.stringify({
    mensaje: "El despacho está protegido.", codigo: "proteccion_activa", motivo: "proteccion_activa", reintentable: false,
  }), { status: 503, headers: { "Retry-After": "1", "Content-Type": "application/json" } }), error => {
    assert.ok(error instanceof ErrorHttp);
    assert.equal(error.estado, 503);
    assert.equal(error.codigo, "proteccion_activa");
    assert.equal(error.motivo, "proteccion_activa");
    assert.equal(error.reintentable, false);
    assert.equal(error.esperaMs, 1000);
    return true;
  });
});
