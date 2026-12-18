import assert from "node:assert/strict";

export function modoM02() {
  const modo = process.env.SIRCLE_MODO_IA ?? "protegida";
  assert.ok(["protegida", "doble", "real"].includes(modo), "Indica protegida, doble o real como SIRCLE_MODO_IA.");
  return modo;
}

export async function comprobarTurnosM02(estudiante, docente, sitio, ruta, modo) {
  const entrada = estudiante.getByLabel("Pregunta al paciente");
  const enviar = estudiante.getByRole("button", { name: "Enviar", exact: true });
  const pedir = async pregunta => {
    await entrada.fill(pregunta);
    const [respuesta] = await Promise.all([
      estudiante.waitForResponse(r => r.url() === sitio + ruta + "/turnos" && r.request().method() === "POST", { timeout: 41000 }),
      enviar.click(),
    ]);
    assert.deepEqual(respuesta.request().postDataJSON(), { texto: pregunta });
    const resultado = await respuesta.json();
    await entrada.locator("xpath=ancestor::form[@aria-busy='false']").waitFor();
    assert.equal(await entrada.evaluate(e => e === document.activeElement), true);
    return { http: respuesta.status(), resultado };
  };
  const leerTraza = async turno => {
    const destino = sitio + ruta + "/turnos/" + turno.turno_id + "/traza";
    assert.equal((await estudiante.request.get(destino)).status(), 403);
    const respuesta = await docente.request.get(destino);
    assert.equal(respuesta.status(), 200);
    const traza = await respuesta.json();
    assert.equal(traza.operacion_id, turno.operacion_id);
    return traza;
  };

  const rapida = await pedir("¿Cuándo empezó la disnea?");
  assert.equal(rapida.http, 201, JSON.stringify(rapida.resultado));
  assert.equal(rapida.resultado.hablante, "LR");
  assert.match(rapida.resultado.respuesta, /hace dos días/i);
  const trazaRapida = await leerTraza(rapida.resultado);
  assert.equal(trazaRapida.origen, "catalogo");
  assert.equal(trazaRapida.invocacion, null);
  const contextual = await pedir("¿Cuándo empezaste a notar que te faltaba el aire?");
  if (modo === "protegida") {
    assert.equal(contextual.http, 503, JSON.stringify(contextual.resultado));
    assert.ok(["proteccion_activa", "planificador_no_habilitado"].includes(contextual.resultado.codigo));
    const actual = await estudiante.request.get(sitio + ruta);
    assert.equal(actual.status(), 200);
    assert.deepEqual((await actual.json()).turnos.map(t => t.turno_id), [rapida.resultado.turno_id]);
    return { rapido: rapida.resultado, contextual: { http: contextual.http, codigo: contextual.resultado.codigo }, trazaRapida };
  }
  assert.equal(contextual.http, 201, JSON.stringify(contextual.resultado));
  const trazaContextual = await leerTraza(contextual.resultado);
  assert.equal(trazaContextual.invocacion.modelo, "qwen3.5:4b");
  assert.equal(trazaContextual.invocacion.operacion_id, contextual.resultado.operacion_id);
  assert.equal(trazaContextual.invocacion.seleccion.hecho_id, "lr-inicio");
  assert.equal(trazaContextual.invocacion.digest, "d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04");
  return { rapido: rapida.resultado, contextual: { http: 201, turno: contextual.resultado }, trazaRapida, trazaContextual };
}

export async function verificarChatM02(navegador, sitio, modo) {
  const estudiante = await navegador.newPage();
  const docente = await navegador.newPage();
  await estudiante.goto(sitio);
  await estudiante.getByLabel("Identidad ficticia").selectOption("estudiante-lr");
  await estudiante.getByRole("button", { name: "Entrar", exact: true }).click();
  const [alta] = await Promise.all([
    estudiante.waitForResponse(r => r.url() === sitio + "/api/intentos" && r.request().method() === "POST"),
    estudiante.getByRole("button", { name: "Iniciar caso", exact: true }).click(),
  ]);
  assert.equal(alta.status(), 201);
  const { intento_id } = await alta.json();
  const ruta = "/api/intentos/" + encodeURIComponent(intento_id);
  const pre = estudiante.locator("form.encuesta");
  await pre.waitFor();
  for (const pregunta of await pre.locator("fieldset").all()) await pregunta.getByRole("radio").first().check();
  const [encuesta] = await Promise.all([
    estudiante.waitForResponse(r => r.url() === sitio + ruta + "/encuestas/pre" && r.request().method() === "PUT"),
    estudiante.getByRole("button", { name: "Enviar respuestas", exact: true }).click(),
  ]);
  assert.equal(encuesta.status(), 200);
  const ingreso = await docente.request.post(sitio + "/api/sesiones", { data: { identidad: "docente-demo" } });
  assert.equal(ingreso.status(), 201);
  const r = await comprobarTurnosM02(estudiante, docente, sitio, ruta, modo);
  await estudiante.reload();
  await estudiante.locator(`[data-turno="${r.rapido.turno_id}"]`).waitFor();
  const recuperado = await estudiante.request.get(sitio + ruta);
  assert.equal(recuperado.status(), 200);
  assert.equal((await recuperado.json()).intento_id, intento_id);
  return { modo, rapido: 201, contextual: r.contextual.http, foco: true, turno_recuperado: true, traza_estudiante: 403 };
}
