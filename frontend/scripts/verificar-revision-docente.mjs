import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { chromium } from "playwright-core";

const [destino] = process.argv.slice(2);
assert.ok(destino, "Indica el directorio de evidencia.");
const sitio = "http://127.0.0.1:8080";
await mkdir(destino, { recursive: true });
const navegador = await chromium.launch({ executablePath: process.env.SIRCLE_CHROMIUM });
const respuestas = [];

try {
  const pagina = await navegador.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 1 });
  pagina.on("response", async (respuesta) => {
    if (!respuesta.url().includes("/api/")) return;
    respuestas.push({ metodo: respuesta.request().method(), url: respuesta.url(), http: respuesta.status() });
  });
  const boton = (name) => pagina.locator("main").getByRole("button", { name, exact: true });
  await pagina.goto(sitio);
  await pagina.getByLabel("Identidad ficticia").selectOption("docente-demo");
  const [actividadesHttp, listadoHttp] = await Promise.all([
    pagina.waitForResponse((r) => r.url().endsWith("/api/docente/actividades")),
    pagina.waitForResponse((r) => r.url().endsWith("/api/actividades/lr-ensayo/entregas")),
    boton("Entrar").click(),
  ]);
  assert.equal(actividadesHttp.status(), 200);
  assert.equal(listadoHttp.status(), 200);
  await pagina.getByRole("heading", { name: "Supervisión" }).waitFor();

  const listaResponse = await pagina.request.get(`${sitio}/api/actividades/lr-ensayo/entregas`);
  assert.equal(listaResponse.status(), 200);
  const lista = await listaResponse.json();
  const entrega = lista.find((fila) => fila.estudiante_id === "estudiante-lr");
  assert.ok(entrega?.evaluacion_id, "la lista docente debe exponer el detalle evaluable de LR");
  const rutaEvaluacion = `/api/evaluaciones/${encodeURIComponent(entrega.evaluacion_id)}`;
  const detalleResponse = await pagina.request.get(sitio + rutaEvaluacion);
  assert.equal(detalleResponse.status(), 200);
  const detalle = await detalleResponse.json();
  assert.equal(detalle.version_rubrica, "1");
  assert.equal(detalle.revision_actual.revision, 2);
  const revisionAnteriorResponse = await pagina.request.get(`${sitio}${rutaEvaluacion}/revisiones/2`);
  assert.equal(revisionAnteriorResponse.status(), 200);
  const revisionAnterior = await revisionAnteriorResponse.json();
  assert.equal(revisionAnterior.autor_id, "docente-demo");
  assert.equal(revisionAnterior.motivo, "La toma consta, pero la valoración inicial fue parcial.");

  const [detalleAbierto] = await Promise.all([
    pagina.waitForResponse((r) => r.url().endsWith(rutaEvaluacion)),
    boton("Revisar").click(),
  ]);
  assert.equal(detalleAbierto.status(), 200);
  await pagina.getByText("Rúbrica V1 · Revisión 2", { exact: true }).waitFor();
  assert.equal(await pagina.getByText("Puntaje 35 de 100.", { exact: true }).count(), 1);
  assert.equal(await pagina.getByRole("heading", { name: "Evidencia del intento" }).count(), 1);
  await pagina.screenshot({ path: resolve(destino, "desglose.png"), fullPage: true });

  const valoracion = pagina.locator("details").filter({ has: pagina.locator("summary").filter({ hasText: /^Valoración ·/ }) });
  await valoracion.locator("summary").click();
  const credito = valoracion.getByLabel("Crédito (%)");
  assert.equal(await credito.inputValue(), "75");
  await credito.fill("50");
  const motivoRectificacion = "Revisión docente de la valoración con cita y motivo conservados.";
  await pagina.getByLabel("Motivo de rectificación").fill(motivoRectificacion);
  const [rectificacionHttp] = await Promise.all([
    pagina.waitForResponse((r) => r.request().method() === "PATCH" && r.url().endsWith(rutaEvaluacion)),
    boton("Guardar revisión").click(),
  ]);
  assert.equal(rectificacionHttp.status(), 201);
  const rectificacion = await rectificacionHttp.json();
  assert.equal(rectificacion.anterior, 2);
  assert.equal(rectificacion.revision, 3);
  assert.equal(rectificacion.autor_id, "docente-demo");
  assert.equal(rectificacion.motivo, motivoRectificacion);
  assert.equal(rectificacion.puntaje.total_centesimas, 3000);
  assert.equal(rectificacion.diferencias[0].criterio_id, "valoracion");
  assert.equal(rectificacion.diferencias[0].credito_nuevo, 50);
  await pagina.getByText("Revisión guardada.", { exact: true }).waitFor();
  await pagina.screenshot({ path: resolve(destino, "rectificada.png"), fullPage: true });

  const [publicacionHttp] = await Promise.all([
    pagina.waitForResponse((r) => r.request().method() === "POST" && r.url().endsWith("/publicacion")),
    boton("Publicar devolución").click(),
  ]);
  assert.equal(publicacionHttp.status(), 201);
  const publicacion = await publicacionHttp.json();
  assert.equal(publicacion.revision, 3);
  assert.equal(publicacion.docente_id, "docente-demo");
  await pagina.getByText("Revisión publicada 3.", { exact: true }).waitFor();
  await pagina.screenshot({ path: resolve(destino, "publicada-docente.png"), fullPage: true });
  const revisionPublicadaResponse = await pagina.request.get(`${sitio}${rutaEvaluacion}/revisiones/3`);
  assert.equal(revisionPublicadaResponse.status(), 200);
  assert.equal((await revisionPublicadaResponse.json()).motivo, motivoRectificacion);

  const estudiante = await navegador.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 1 });
  const rutaPost = `/api/intentos/${encodeURIComponent(entrega.intento_id)}/encuestas/post`;
  await estudiante.goto(sitio);
  await estudiante.getByLabel("Identidad ficticia").selectOption("estudiante-lr");
  await estudiante.getByRole("button", { name: "Entrar", exact: true }).click();
  const [postFormResponse] = await Promise.all([
    estudiante.waitForResponse((r) => r.url().endsWith(rutaPost)),
    estudiante.getByRole("button", { name: "Ver entrega", exact: true }).click(),
  ]);
  assert.equal(postFormResponse.status(), 200);
  const postForm = await postFormResponse.json();
  assert.equal(postForm.estado, "pendiente");
  assert.equal(postForm.items.length, 7);
  const devolucionAntesResponse = await estudiante.request.get(`${sitio}/api/intentos/${encodeURIComponent(entrega.intento_id)}/devolucion`);
  assert.equal(devolucionAntesResponse.status(), 200);
  const devolucionAntes = await devolucionAntesResponse.json();
  assert.deepEqual(devolucionAntes, { estado: "post_pendiente" });
  assert.equal(await estudiante.getByRole("heading", { name: "Tu devolución" }).count(), 0);
  await estudiante.screenshot({ path: resolve(destino, "post-pendiente.png"), fullPage: true });
  const [postHttp] = await Promise.all([
    estudiante.waitForResponse((r) => r.request().method() === "PUT" && r.url().endsWith(rutaPost)),
    estudiante.getByRole("button", { name: "Omitir encuesta", exact: true }).click(),
  ]);
  assert.equal(postHttp.status(), 200);
  const post = await postHttp.json();
  assert.equal(post.estado, "omitido");
  const devolucionDespuesResponse = await estudiante.request.get(`${sitio}/api/intentos/${encodeURIComponent(entrega.intento_id)}/devolucion`);
  assert.equal(devolucionDespuesResponse.status(), 200);
  const devolucionDespues = await devolucionDespuesResponse.json();
  assert.equal(devolucionDespues.estado, "publicada");
  assert.equal(devolucionDespues.revision, 3);
  assert.equal(devolucionDespues.puntaje.total_centesimas, 3000);
  await estudiante.getByRole("heading", { name: "Tu devolución" }).waitFor();
  await estudiante.getByText("Revisión publicada 3. Puntaje 30 de 100.", { exact: true }).waitFor();
  await estudiante.screenshot({ path: resolve(destino, "publicada-titular.png"), fullPage: true });

  const ajeno = await navegador.newContext();
  const loginAjeno = await ajeno.request.post(`${sitio}/api/sesiones`, { data: { identidad: "docente-ajeno-t062" } });
  assert.equal(loginAjeno.status(), 201);
  const actividadesAjeno = await ajeno.request.get(`${sitio}/api/docente/actividades`);
  assert.equal(actividadesAjeno.status(), 200);
  assert.deepEqual(await actividadesAjeno.json(), []);
  assert.equal((await ajeno.request.get(`${sitio}/api/actividades/lr-ensayo/entregas`)).status(), 403);
  assert.equal((await ajeno.request.get(`${sitio}${rutaEvaluacion}`)).status(), 403);
  const reintentoAjeno = await ajeno.request.post(`${sitio}/api/entregas/${encodeURIComponent(entrega.entrega_id)}/reintentos`, {
    headers: { "Idempotency-Key": "t093-docente-ajeno", "Content-Type": "application/json" },
    data: { ciclo: 0, motivo: "Intento de reactivación por docente no asignado." },
  });
  assert.equal(reintentoAjeno.status(), 403);
  await ajeno.close();

  const reintentoDocente = await pagina.request.post(`${sitio}/api/entregas/${encodeURIComponent(entrega.entrega_id)}/reintentos`, {
    headers: { "Idempotency-Key": "t093-entrega-ya-evaluada", "Content-Type": "application/json" },
    data: { ciclo: 0, motivo: "No debe reabrirse una entrega ya evaluada." },
  });
  assert.equal(reintentoDocente.status(), 409, "el ciclo no se reabre cuando ya existe una evaluación");

  // La UI recibe un fixture manual aislado para comprobar el contrato del formulario.
  // El positivo, la carrera de ciclos y el replay contra el handler real se cubren en recuperacion_e22.rs.
  let incluirFixtureRecuperacion = false;
  const ciclosFixture = new Map();
  const recibosFixture = new Map();
  const ganadorPorEntrega = new Map();
  const peticionesRecuperacion = [];
  const fixtures = [
    {
      entrega_id: "t093-fixture-reactivacion", estudiante_id: "estudiante-t055-b",
      intento_id: "t093-intento-reactivacion", evaluacion_id: null, estado: "pendiente",
      estado_logico: "manual", motivo: "motor_indisponible", aviso_tardio_ms: 1797765523491,
      antiguedad_ms: 241000, llegada_verificada: true, siguiente_intento_ms: null,
      ciclo: 0, recuperacion_disponible: true,
    },
    {
      entrega_id: "t093-fixture-competencia", estudiante_id: "estudiante-t055-b",
      intento_id: "t093-intento-competencia", evaluacion_id: null, estado: "pendiente",
      estado_logico: "manual", motivo: "revision_tecnica", aviso_tardio_ms: 1797765523491,
      antiguedad_ms: 241000, llegada_verificada: true, siguiente_intento_ms: null,
      ciclo: 0, recuperacion_disponible: true,
    },
  ];
  await pagina.route(/\/api\/actividades\/[^/]+\/entregas$/, async (route) => {
    if (!incluirFixtureRecuperacion) return route.continue();
    const response = await route.fetch();
    const filas = await response.json();
    const recuperaciones = fixtures.map((fixture) => {
      const ciclo = ciclosFixture.get(fixture.entrega_id) ?? 0;
      return {
        ...fixture,
        ciclo,
        estado: ciclo ? "en_curso" : "pendiente",
        estado_logico: ciclo ? "en_curso" : "manual",
        recuperacion_disponible: ciclo === 0,
        motivo: ciclo ? null : fixture.motivo,
      };
    });
    await route.fulfill({ status: response.status(), contentType: "application/json", body: JSON.stringify([...filas, ...recuperaciones]) });
  });
  await pagina.route(/\/api\/entregas\/[^/]+\/reintentos$/, async (route) => {
    if (!incluirFixtureRecuperacion) return route.continue();
    const solicitud = route.request();
    const entregaId = decodeURIComponent(new URL(solicitud.url()).pathname.split("/").at(-2));
    const clave = solicitud.headers()["idempotency-key"];
    const datos = solicitud.postDataJSON();
    peticionesRecuperacion.push({ entrega_id: entregaId, clave, datos });
    if (!clave || datos.ciclo !== 0 || typeof datos.motivo !== "string" || !datos.motivo.trim()) {
      await route.fulfill({ status: 422, contentType: "application/json", json: { mensaje: "Ciclo, motivo y clave son obligatorios." } });
      return;
    }
    const huella = JSON.stringify(datos);
    const anterior = recibosFixture.get(clave);
    if (anterior) {
      if (anterior.entrega_id !== entregaId || anterior.huella !== huella) {
        await route.fulfill({ status: 409, contentType: "application/json", json: { mensaje: "La clave ya pertenece a otra operación." } });
      } else {
        await route.fulfill({ status: 200, contentType: "application/json", json: anterior.acuse });
      }
      return;
    }
    if (ganadorPorEntrega.has(entregaId)) {
      await route.fulfill({ status: 409, contentType: "application/json", json: { mensaje: "El ciclo ya fue consumido." } });
      return;
    }
    const acuse = { entrega_id: entregaId, operacion_id: `t093-${clave}`, ciclo: 1, inicio_ms: Date.now() };
    recibosFixture.set(clave, { entrega_id: entregaId, huella, acuse });
    ganadorPorEntrega.set(entregaId, clave);
    ciclosFixture.set(entregaId, 1);
    await route.fulfill({ status: 200, contentType: "application/json", json: acuse });
  });
  incluirFixtureRecuperacion = true;
  await pagina.reload();
  await pagina.getByRole("heading", { name: "Supervisión" }).waitFor();
  const filaRecuperacion = pagina.getByRole("row").filter({ hasText: "t093-intento-reactivacion" });
  await filaRecuperacion.getByLabel("Motivo de recuperación").fill("Recuperación docente con condición revisada.");
  const [reactivacionHttp] = await Promise.all([
    pagina.waitForResponse((r) => r.request().method() === "POST" && r.url().endsWith("/t093-fixture-reactivacion/reintentos")),
    filaRecuperacion.getByRole("button", { name: "Reactivar evaluación" }).click(),
  ]);
  assert.equal(reactivacionHttp.status(), 200);
  const acuseReactivacion = await reactivacionHttp.json();
  assert.equal(acuseReactivacion.ciclo, 1);
  assert.equal(peticionesRecuperacion[0].datos.ciclo, 0);
  assert.equal(peticionesRecuperacion[0].datos.motivo, "Recuperación docente con condición revisada.");
  assert.ok(peticionesRecuperacion[0].clave, "la solicitud debe llevar Idempotency-Key");
  await filaRecuperacion.getByText("Evaluación en curso", { exact: false }).waitFor();

  const replay = await pagina.evaluate(async ({ entregaId, clave, datos }) => {
    const response = await fetch(`/api/entregas/${encodeURIComponent(entregaId)}/reintentos`, {
      method: "POST", headers: { "Content-Type": "application/json", "Idempotency-Key": clave }, body: JSON.stringify(datos),
    });
    return { status: response.status, body: await response.json() };
  }, { entregaId: "t093-fixture-reactivacion", clave: peticionesRecuperacion[0].clave, datos: peticionesRecuperacion[0].datos });
  assert.equal(replay.status, 200);
  assert.deepEqual(replay.body, acuseReactivacion);
  const replayConCuerpoDistinto = await pagina.evaluate(async ({ clave }) => {
    const response = await fetch("/api/entregas/t093-fixture-reactivacion/reintentos", {
      method: "POST", headers: { "Content-Type": "application/json", "Idempotency-Key": clave },
      body: JSON.stringify({ ciclo: 0, motivo: "Cuerpo distinto con la misma clave." }),
    });
    return { status: response.status, body: await response.json() };
  }, { clave: peticionesRecuperacion[0].clave });
  assert.equal(replayConCuerpoDistinto.status, 409);

  const competencia = await pagina.evaluate(async () => {
    const solicitud = (clave) => fetch("/api/entregas/t093-fixture-competencia/reintentos", {
      method: "POST", headers: { "Content-Type": "application/json", "Idempotency-Key": clave },
      body: JSON.stringify({ ciclo: 0, motivo: "Competencia de dos solicitudes del mismo ciclo." }),
    }).then(async (response) => ({ status: response.status, body: await response.json() }));
    return Promise.all([solicitud("t093-competidor-a"), solicitud("t093-competidor-b")]);
  });
  assert.deepEqual(competencia.map((resultado) => resultado.status).sort(), [200, 409]);
  assert.equal(ciclosFixture.get("t093-fixture-competencia"), 1);
  await pagina.screenshot({ path: resolve(destino, "reactivacion-por-ciclo.png"), fullPage: true });

  const navegadorJson = {
    candidato: process.env.M02_CANDIDATE_SHA ?? "no-informado",
    entrada: { listado: 200, detalle: 200, revision_anterior: 2, version_rubrica: detalle.version_rubrica },
    rectificacion: { http: rectificacionHttp.status(), anterior: rectificacion.anterior, revision: rectificacion.revision,
      autor_id: rectificacion.autor_id, motivo: rectificacion.motivo, total_centesimas: rectificacion.puntaje.total_centesimas },
    publicacion: { http: publicacionHttp.status(), revision: publicacion.revision, docente_id: publicacion.docente_id },
    acceso_ajeno: { actividades: 200, listado: 403, detalle: 403, reactivacion: 403 },
    reactivacion_backend_real: { http_con_motor_ausente: reintentoDocente.status() },
    reactivacion_ui_fixture: { primera: acuseReactivacion, replay_http: replay.status,
      replay_cuerpo_distinto_http: replayConCuerpoDistinto.status, competencia: competencia.map((r) => r.status), peticiones: peticionesRecuperacion },
    post: { formulario: postForm, antes: devolucionAntes, resuelto: post, despues: devolucionDespues },
    respuestas,
  };
  await writeFile(resolve(destino, "navegador.json"), JSON.stringify(navegadorJson, null, 2) + "\n");
  console.log(JSON.stringify({ listado: 200, detalle: 200, rectificada: 3, publicada: 3, post: "omitido", reactivacion: "fixture-ui" }));
} finally {
  await navegador.close();
}
