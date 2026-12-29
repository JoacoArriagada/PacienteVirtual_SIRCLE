import assert from "node:assert/strict";
import test from "node:test";
import { calendarioConvivenciaM } from "./comparar.ts";
import { crearClienteMObservado } from "./ensayo-m-observado.ts";

function calendarioPrueba() {
  const entrada = (agente: "lr" | "dan_sparks", intento: string) => ({ agente, identidad: agente,
    intento, sesion: agente, revision: 1, texto: "pregunta de control", esperado: {
      hablante: agente, tipo_respuesta: "hecho", respuesta: "resultado esperado" } });
  return calendarioConvivenciaM(Array.from({ length: 3 }, (_, indice) => ({
    actores: (["lr", "dan_sparks"] as const).map(agente => ({
      agente,
      rapidas: Array.from({ length: 10 }, () => entrada(agente, `entrevista-${agente}`)),
      contextuales: Array.from({ length: 2 }, () => entrada(agente, `entrevista-${agente}`)),
    })),
    entrega: { ...entrada("lr", `entrega-${indice}`), identidad: `entrega-${indice}` },
  })));
}

test("el cliente observado correlaciona reenvío GET por operación y conserva solo metadatos", async () => {
  const calendario = calendarioPrueba();
  const capturadas: { url: string; headers: Headers; body: string | null }[] = [];
  const cliente = crearClienteMObservado({ origen: "http://127.0.0.1:18081", calendario,
    sesiones: { lr: "sircle_sesion=lr-test", dan_sparks: "sircle_sesion=dan-test" },
    fetchImpl: async (input, init) => {
      const headers = new Headers(init?.headers);
      capturadas.push({ url: String(input), headers, body: typeof init?.body === "string" ? init.body : null });
      return new Response(JSON.stringify({ operacion_id: "operacion-de-prueba", estado: "resuelta" }), {
        status: 201, headers: { "content-type": "application/json" },
      });
    } });
  const oferta = calendario.ofertas[0];
  const post = await cliente.cliente.solicitar("lr", { metodo: "POST", ruta: `/api/intentos/${oferta.intento}/turnos`,
    cabeceras: { "Idempotency-Key": oferta.clave!, "X-Revision-Esperada": "1" }, cuerpo: { texto: oferta.texto } });
  assert.equal(post.estado, 201);
  const get = await cliente.cliente.solicitar("lr", { metodo: "GET",
    ruta: `/api/intentos/${oferta.intento}/operacion?operacion_id=operacion-de-prueba`, cabeceras: {} });
  assert.equal(get.estado, 201);
  assert.equal(capturadas.length, 2);
  assert.match(capturadas[0].headers.get("x-sircle-muestra") ?? "", /^[a-f0-9]{32}$/);
  assert.notEqual(capturadas[0].headers.get("x-sircle-muestra"), capturadas[1].headers.get("x-sircle-muestra"));
  assert.equal(capturadas[0].headers.get("cookie"), "sircle_sesion=lr-test");
  assert.equal(cliente.solicitudes.length, 2);
  assert.equal(cliente.solicitudes[0].referencia, oferta.referencia);
  assert.equal(cliente.solicitudes[1].referencia, oferta.referencia);
  assert.equal(cliente.solicitudes[0].cuerpoRespuestaBytes, Buffer.byteLength(JSON.stringify({
    operacion_id: "operacion-de-prueba", estado: "resuelta" }), "utf8"));
  assert.equal(JSON.stringify(cliente.solicitudes).includes("sircle_sesion"), false);
  assert.equal(JSON.stringify(cliente.solicitudes).includes("pregunta de control"), false);
});
