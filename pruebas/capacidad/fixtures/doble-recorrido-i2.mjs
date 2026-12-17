import assert from "node:assert/strict";
import { createServer } from "node:http";

const modelo = "qwen3.5:4b";
const digest = "d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04";
const puerto = Number(process.argv[2] ?? 11435);

createServer(async (peticion, respuesta) => {
  respuesta.setHeader("Content-Type", "application/json");
  try {
    if (peticion.method === "GET" && peticion.url === "/api/tags") {
      respuesta.end(JSON.stringify({ models: [{ name: modelo, digest }] }));
      return;
    }
    if (peticion.method !== "POST" || peticion.url !== "/api/chat") {
      respuesta.writeHead(404).end(JSON.stringify({ error: "Ruta no contemplada en el recorrido de ensayo." }));
      return;
    }
    const fragmentos = [];
    for await (const fragmento of peticion) fragmentos.push(fragmento);
    const datos = JSON.parse(Buffer.concat(fragmentos).toString("utf8"));
    assert.equal(datos.model, modelo);
    const resultados = datos.format?.properties?.resultados;
    let contenido;
    if (resultados) {
      contenido = {
        resultados: Object.fromEntries(resultados.required.map((id) => {
          const { e, j } = resultados.properties[id].properties;
          return [id, {
            a: "Revisó los registros de la atención.",
            e: (e.items.enum ?? []).slice(0, 1),
            j: j.enum.includes("acierto") ? "acierto" : j.enum[0],
            x: "La propuesta usa los datos autorizados del ensayo.",
            m: "Relaciona la observación con la decisión clínica.",
          }];
        })),
      };
    } else {
      assert.ok(datos.format?.properties?.hecho_id?.enum.includes("lr-inicio"));
      contenido = { hecho_id: "lr-inicio" };
    }
    respuesta.end(JSON.stringify({ model: modelo, done: true, message: { content: JSON.stringify(contenido) } }));
  } catch (error) {
    respuesta.writeHead(422).end(JSON.stringify({ error: error.message }));
  }
}).listen(puerto, "127.0.0.1");
