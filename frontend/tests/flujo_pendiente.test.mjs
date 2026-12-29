import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { extname } from "node:path";
import test from "node:test";
import { chromium } from "playwright-core";
import { tipos } from "../scripts/estaticos.mjs";

const origen = "http://127.0.0.1:8487";
const ejecutable = process.env.SIRCLE_CHROMIUM;
const opciones = { skip: ejecutable ? false : "Configura SIRCLE_CHROMIUM para ejecutar en un navegador" };
const intento = {
  intento_id: "intento-prueba", actividad_id: "lr-ensayo",
  version_caso: "lr-ensayo", revision: 1, fase: "inicial", estado: "atencion",
  pre: "omitido", post: "pendiente", rubrica_id: 1,
  introduccion: { paciente: "LR", edad: 30, motivo: "Falta de aire", contexto: "Simulación" },
  ficha: { fuente: "Caso de prueba", fase: "inicial", datos: [] },
  indicaciones: [], ayuda: { origen: "docente", texto: "Ayuda de ensayo" },
};
const turno = {
  turno_id: "turno-prueba", intento_id: intento.intento_id, operacion_id: "operacion-en-curso",
  orden: 1, hablante: "LR", pregunta: "¿Cuándo apareció la falta de aire?",
  respuesta: "Hace dos días.", tipo_respuesta: "hecho",
};
const peticionIntento = "/api/intentos/" + intento.intento_id;
const rutaTurnos = peticionIntento + "/turnos";
const rutaOperacion = peticionIntento + "/operacion";

async function enPagina(casos, probar) {
  const navegador = await chromium.launch({ executablePath: ejecutable });
  let sesion = "estudiante";
  try {
    const pagina = await navegador.newPage();
    await pagina.route(origen + "/**", async (route) => {
      const uri = new URL(route.request().url());
      const ruta = uri.pathname;
      const metodo = route.request().method();
      const handler = casos[metodo + " " + ruta];
      if (handler) return handler(route);
      if (ruta === "/api/sesiones") {
        if (metodo === "DELETE") {
          sesion = "";
          return route.fulfill({ status: 204 });
        }
        return sesion
          ? route.fulfill({ json: { rol: sesion } })
          : route.fulfill({ status: 401, json: { mensaje: "Sesión ausente." } });
      }
      if (ruta === "/api/actividades") return route.fulfill({
        json: [{ actividad_id: intento.actividad_id, nombre: "LR", intento_id: null }],
      });
      if (ruta === "/api/intentos" && metodo === "POST") return route.fulfill({ status: 201, json: intento });
      if (ruta.startsWith("/api/")) return route.fulfill({ status: 404, json: { mensaje: "Ruta de prueba desconocida." } });
      const fichero = ruta === "/" ? "/index.html" : ruta;
      const contenido = await readFile(new URL("../dist" + fichero, import.meta.url));
      return route.fulfill({ contentType: tipos.get(extname(fichero)), body: contenido });
    });
    await pagina.goto(origen);
    await probar(pagina);
  } finally {
    await navegador.close();
  }
}

for (const respuesta of [202, 409, "acuse perdido"]) {
  test(`la entrevista concilia por GET después de ${respuesta}`, opciones, async () => {
    const peticiones = [];
    const consultas = [];
    const acuse = { ...turno, agente: "lr", revision: 2 };
    await enPagina({
      ["POST " + rutaTurnos]: (route) => {
        const solicitud = route.request();
        peticiones.push({ clave: solicitud.headers()["idempotency-key"], datos: solicitud.postDataJSON() });
        if (respuesta === "acuse perdido") return route.abort("connectionreset");
        return route.fulfill({ status: respuesta, headers: { "Retry-After": "1" },
          json: respuesta === 202 ? { estado: "en_curso", operacion_id: turno.operacion_id }
            : { mensaje: "La revisión debe conciliarse." } });
      },
      ["GET " + rutaOperacion]: (route) => {
        const solicitud = route.request();
        consultas.push({ clave: solicitud.headers()["idempotency-key"],
          id: new URL(solicitud.url()).searchParams.get("operacion_id") });
        return route.fulfill({ status: 200, json: acuse });
      },
    }, async (pagina) => {
      await pagina.getByRole("button", { name: "Iniciar caso" }).click();
      const pregunta = pagina.getByRole("textbox", { name: "Pregunta al paciente" });
      await pregunta.fill(turno.pregunta);
      await pagina.getByRole("button", { name: "Enviar", exact: true }).click();
      await pagina.getByText(turno.respuesta, { exact: true }).waitFor({ timeout: 3500 });
      assert.equal(await pagina.locator("[data-turno]").count(), 1);
      assert.equal(peticiones.length, 1);
      assert.ok(peticiones[0].clave);
      assert.equal(consultas.length, 1);
      assert.ok(consultas[0].clave === peticiones[0].clave ||
        consultas[0].id === turno.operacion_id);
      assert.ok(!consultas[0].clave || !consultas[0].id);
    });
  });
}

test("al reabrir sin clave se consulta la operación propia por ID", opciones, async () => {
  const consultas = [];
  let escrituras = 0;
  const acuse = { ...turno, agente: "lr", revision: 2 };
  await enPagina({
    "GET /api/actividades": (route) => route.fulfill({
      json: [{ actividad_id: intento.actividad_id, nombre: "LR", intento_id: intento.intento_id, estado: "atencion" }],
    }),
    ["GET " + peticionIntento]: (route) => route.fulfill({
      json: { ...intento, turnos: [], operaciones: [{
        operacion_id: turno.operacion_id, estado: "en_curso", accion: "entrevista",
      }] },
    }),
    ["GET " + rutaOperacion]: (route) => {
      const solicitud = route.request();
      consultas.push({
        clave: solicitud.headers()["idempotency-key"],
        id: new URL(solicitud.url()).searchParams.get("operacion_id"),
      });
      return route.fulfill({ status: 200, json: acuse });
    },
    ["POST " + rutaTurnos]: (route) => {
      escrituras++;
      return route.fulfill({ status: 409, json: { mensaje: "Mutación inesperada." } });
    },
  }, async (pagina) => {
    await pagina.getByRole("button", { name: "Continuar", exact: true }).click();
    await pagina.getByText(turno.respuesta, { exact: true }).waitFor({ timeout: 3500 });
    assert.deepEqual(consultas, [{ clave: undefined, id: turno.operacion_id }]);
    assert.equal(escrituras, 0);
    assert.equal(await pagina.locator("[data-turno]").count(), 1);
  });
});

test("un 409 con acuse ajeno no muestra el turno ni permite una reejecución al editar", opciones, async () => {
  let escrituras = 0;
  let lecturas = 0;
  await enPagina({
    ["POST " + rutaTurnos]: (route) => {
      escrituras++;
      return route.fulfill({ status: 409, json: { mensaje: "Revisión en conflicto." } });
    },
    ["GET " + rutaOperacion]: (route) => {
      lecturas++;
      return route.fulfill({ status: 200, json: { ...turno, intento_id: "otro-intento" } });
    },
  }, async (pagina) => {
    await pagina.getByRole("button", { name: "Iniciar caso" }).click();
    const pregunta = pagina.getByRole("textbox", { name: "Pregunta al paciente" });
    const enviar = pagina.getByRole("button", { name: "Enviar", exact: true });
    await pregunta.fill(turno.pregunta);
    await enviar.click();
    await pagina.getByText("Revisión en conflicto.").waitFor({ timeout: 3000 });
    assert.equal(await pagina.locator("[data-turno]").count(), 0);
    await pregunta.fill("¿Cómo está hoy?");
    await enviar.click();
    await pagina.getByText("Consulta el estado de la pregunta anterior antes de enviar otra.")
      .waitFor({ timeout: 3000 });
    assert.equal(escrituras, 1);
    assert.equal(lecturas, 2);
    assert.equal(await pregunta.inputValue(), "¿Cómo está hoy?");
  });
});

test("una revisión obsoleta acreditada permite volver a preguntar tras consultar la vista propia", opciones, async () => {
  const revisiones = [];
  const consultas = [];
  await enPagina({
    ["POST " + rutaTurnos]: (route) => {
      revisiones.push(route.request().headers()["x-revision-esperada"]);
      if (revisiones.length === 1) return route.fulfill({ status: 409, json: {
        codigo: "revision_obsoleta", mensaje: "La revisión del intento cambió.",
      } });
      return route.fulfill({ status: 201, json: { ...turno, revision: 3 } });
    },
    ["GET " + rutaOperacion]: (route) => {
      consultas.push("operacion");
      return route.fulfill({ status: 404, json: { mensaje: "Operación no encontrada." } });
    },
    ["GET " + peticionIntento]: (route) => {
      consultas.push("intento");
      return route.fulfill({ json: { ...intento, revision: 2, turnos: [] } });
    },
  }, async (pagina) => {
    await pagina.getByRole("button", { name: "Iniciar caso" }).click();
    const pregunta = pagina.getByRole("textbox", { name: "Pregunta al paciente" });
    const enviar = pagina.getByRole("button", { name: "Enviar", exact: true });
    await pregunta.fill(turno.pregunta);
    await enviar.click();
    await pagina.getByText("La revisión del intento cambió.", { exact: true }).waitFor();
    assert.deepEqual(revisiones, ["1"], "un conflicto nunca dispara otro POST por sí solo");
    assert.deepEqual(consultas, ["operacion", "intento"]);
    await enviar.click();
    await pagina.getByText(turno.respuesta, { exact: true }).waitFor();
    assert.deepEqual(revisiones, ["1", "2"]);
  });
});

test("un acuse perdido y un 404 posterior conservan la incertidumbre", opciones, async () => {
  let escrituras = 0;
  let consultas = 0;
  await enPagina({
    ["POST " + rutaTurnos]: (route) => {
      escrituras++;
      return route.abort("connectionreset");
    },
    ["GET " + rutaOperacion]: (route) => {
      consultas++;
      return route.fulfill({ status: 404, json: { mensaje: "Operación no encontrada." } });
    },
  }, async (pagina) => {
    await pagina.getByRole("button", { name: "Iniciar caso" }).click();
    const pregunta = pagina.getByRole("textbox", { name: "Pregunta al paciente" });
    const enviar = pagina.getByRole("button", { name: "Enviar", exact: true });
    await pregunta.fill(turno.pregunta);
    await enviar.click();
    await pagina.getByText("Pregunta sin confirmar. Consulta su estado antes de repetirla.").waitFor();
    await enviar.click();
    await pagina.getByText("Consulta el estado de la pregunta anterior antes de enviar otra.").waitFor();
    assert.equal(escrituras, 1);
    assert.equal(consultas, 2);
  });
});

test("reabrir una pregunta recuperable exige reintroducirla y autorizar un único envío", opciones, async () => {
  const clave = "clave-original";
  const permiso = "a".repeat(32);
  const peticiones = [];
  await enPagina({
    "GET /api/actividades": (route) => route.fulfill({ json: [{
      actividad_id: intento.actividad_id, nombre: "LR", intento_id: intento.intento_id, estado: "atencion",
    }] }),
    ["GET " + peticionIntento]: (route) => route.fulfill({ json: intento }),
    ["GET " + rutaOperacion]: (route) => {
      assert.equal(route.request().headers()["idempotency-key"], clave);
      return route.fulfill({ json: { estado: "resuelta", recuperacion_id: permiso, operacion_id: turno.operacion_id } });
    },
    ["POST " + rutaTurnos]: (route) => {
      peticiones.push({ cabeceras: route.request().headers(), cuerpo: route.request().postDataJSON() });
      return route.fulfill({ status: 201, json: { ...turno, revision: 2 } });
    },
  }, async (pagina) => {
    await pagina.evaluate(({ id, clave }) => sessionStorage.setItem("sircle:entrevista:" + id, clave), {
      id: intento.intento_id, clave,
    });
    await pagina.getByRole("button", { name: "Continuar", exact: true }).click();
    const recuperar = pagina.getByRole("button", { name: "Recuperar pregunta" });
    await recuperar.waitFor({ timeout: 3000 });
    const pregunta = pagina.getByRole("textbox", { name: "Pregunta al paciente" });
    assert.equal(await pregunta.inputValue(), "");
    assert.equal(await recuperar.isDisabled(), true);
    assert.equal(peticiones.length, 0);
    await pregunta.fill(turno.pregunta);
    await recuperar.click();
    await pagina.getByText(turno.respuesta, { exact: true }).waitFor();
    assert.equal(peticiones.length, 1);
    assert.equal(peticiones[0].cabeceras["idempotency-key"], clave);
    assert.equal(peticiones[0].cabeceras["x-recuperar-toma"], permiso);
    assert.equal(peticiones[0].cabeceras["x-revision-esperada"], "1");
    assert.deepEqual(peticiones[0].cuerpo, { texto: turno.pregunta });
    assert.equal(await pagina.evaluate(() => sessionStorage.length), 0);
  });
});

test("salir impide que un acuse tardío vuelva a montar una ficha anterior", opciones, async () => {
  const iniciada = Promise.withResolvers();
  const confirmar = Promise.withResolvers();
  await enPagina({
    "POST /api/intentos": async (route) => {
      iniciada.resolve();
      await confirmar.promise;
      return route.fulfill({ status: 201, json: intento });
    },
  }, async (pagina) => {
    await pagina.getByRole("button", { name: "Iniciar caso" }).click();
    await iniciada.promise;
    await pagina.getByRole("button", { name: "Salir", exact: true }).click();
    await pagina.getByRole("heading", { name: "Entrar a SIRCLE" }).waitFor();
    const respuesta = pagina.waitForResponse(origen + "/api/intentos");
    confirmar.resolve();
    await respuesta;
    await pagina.waitForLoadState("networkidle");
    assert.equal(await pagina.getByRole("heading", { name: "Entrar a SIRCLE" }).count(), 1);
    assert.equal(await pagina.getByText(intento.introduccion.motivo, { exact: true }).count(), 0);
  });
});

test("un fallo en la devolución permite volver a consultarla sin recargar", opciones, async () => {
  let consultas = 0;
  await enPagina({
    "GET /api/actividades": (route) => route.fulfill({
      json: [{ actividad_id: intento.actividad_id, nombre: "LR", intento_id: intento.intento_id, estado: "entregado" }],
    }),
    ["GET " + peticionIntento]: (route) => route.fulfill({
      json: { ...intento, estado: "entregado", post: "omitido", entrega: { entrega_id: "entrega-prueba" } },
    }),
    ["GET " + peticionIntento + "/devolucion"]: (route) => {
      consultas++;
      if (consultas === 1) return route.fulfill({ status: 503, json: { mensaje: "Servicio temporalmente indisponible." } });
      return route.fulfill({
        json: {
          estado: "publicada", revision: 2, puntaje: { total_centesimas: 5000 },
          observaciones: [{
            criterio_id: "valoracion", actuacion: "Midió la presión.", expectativa: "Registrar los signos vitales.",
            juicio: "acierto", explicacion: "La lectura respalda la valoración.", mejora: "Registra también el pulso.",
            evidencias: [],
          }],
        },
      });
    },
  }, async (pagina) => {
    await pagina.getByRole("button", { name: "Ver entrega" }).click();
    await pagina.getByText("Servicio temporalmente indisponible.").waitFor();
    await pagina.getByRole("button", { name: "Consultar devolución" }).click({ timeout: 2500 });
    await pagina.getByRole("heading", { name: "Tu devolución" }).waitFor();
    for (const esperado of ["Midió la presión.", "Registrar los signos vitales.", "Acierto",
      "La lectura respalda la valoración.", "Registra también el pulso."]) {
      assert.equal(await pagina.getByText(esperado, { exact: true }).count(), 1);
    }
    assert.equal(consultas, 2);
  });
});

test("si se pierde la respuesta de entrega se recupera el mismo corte por GET", opciones, async () => {
  let envios = 0;
  const acuse = { entrega_id: "entrega-perdida", revision: 1, confirmada_en: "2026-12-17T15:00:00Z" };
  await enPagina({
    ["GET " + peticionIntento]: (route) => route.fulfill({ json: envios
      ? { ...intento, estado: "entregado", revision: 2, entrega: acuse }
      : intento }),
    ["POST " + peticionIntento + "/entrega"]: (route) => {
      envios++;
      assert.deepEqual(route.request().postDataJSON(), { revision_esperada: 1 });
      return route.abort("connectionreset");
    },
  }, async (pagina) => {
    await pagina.getByRole("button", { name: "Iniciar caso" }).click();
    await pagina.getByRole("button", { name: "Revisar entrega" }).click();
    await pagina.getByRole("button", { name: "Confirmar entrega" }).click();
    await pagina.getByRole("heading", { name: "Entrega confirmada" }).waitFor({ timeout: 3500 });
    assert.equal(await pagina.locator("[data-entrega-id]").getAttribute("data-entrega-id"), acuse.entrega_id);
    assert.equal(envios, 1);
  });
});

test("la toma de presión y la ficha muestran el origen de la lectura", opciones, async () => {
  const lectura = {
    medicion_id: "presion-prueba", intento_id: intento.intento_id, instrumento: "presion",
    valor: { sistolica: 148, diastolica: 85 }, unidad: "mmHg",
    momento: "2026-11-26T15:00:00.000Z", origen: "Triaje inicial aprobado de LR", en_ficha: false, revision: 2,
  };
  const peso = {
    ...lectura, medicion_id: "peso-prueba", instrumento: "peso", valor: { lectura: 72.3 },
    unidad: "kg", origen: "Báscula de ensayo", momento: "2026-11-26T15:02:00.000Z", en_ficha: true,
  };
  let registrada = false;
  const escrituras = [];
  await enPagina({
    ["POST " + peticionIntento + "/mediciones"]: (route) => {
      escrituras.push(route.request().headers());
      return route.fulfill({ status: 201, json: lectura });
    },
    ["PUT " + peticionIntento + "/mediciones/" + lectura.medicion_id + "/ficha"]: (route) => {
      escrituras.push(route.request().headers());
      registrada = true;
      return route.fulfill({ json: { ...lectura, en_ficha: true, revision: 3 } });
    },
    ["GET " + peticionIntento]: (route) => {
      const mediciones = registrada ? [{ ...lectura, en_ficha: true }, peso] : [peso];
      const evidencias = mediciones.map(({ medicion_id, instrumento, valor, unidad, momento }) => ({
        tipo: "medicion", categoria: "medicion", origen_id: medicion_id, instrumento, valor, unidad, momento,
        origen: "Valoración instrumental", autor: "Estudiante",
      }));
      return route.fulfill({ json: {
        ...intento, mediciones, evidencias,
        ficha: { ...intento.ficha, datos: [{ etiqueta: "Presión inicial", valor: "148/85 mmHg" }], hallazgos: mediciones },
      } });
    },
  }, async (pagina) => {
    await pagina.setViewportSize({ width: 1600, height: 900 });
    await pagina.clock.install();
    await pagina.getByRole("button", { name: "Iniciar caso" }).click();
    await pagina.getByRole("button", { name: "Presión", exact: true }).click();
    await pagina.getByRole("button", { name: "Preparar el brazalete" }).click();
    for (const control of await pagina.getByRole("checkbox").all()) await control.check();
    await pagina.getByRole("button", { name: "Medir presión" }).click();
    await pagina.clock.fastForward(21000);
    await pagina.getByText(lectura.origen, { exact: true }).waitFor();
    await pagina.getByRole("button", { name: "Registrar en ficha" }).click();
    await pagina.getByText("Registrada en ficha", { exact: true }).waitFor();
    assert.deepEqual(escrituras.map((cabeceras) => cabeceras["x-revision-esperada"]), ["1", "2"]);
    assert.ok(escrituras.every((cabeceras) => cabeceras["idempotency-key"]));
    await pagina.getByRole("button", { name: "Volver a la atención" }).click();
    await pagina.getByRole("button", { name: "Ficha clínica", exact: true }).click();
    const ficha = pagina.getByRole("dialog", { name: "Ficha clínica" });
    const resumen = ficha.locator(".clinical-overview");
    const motivo = resumen.locator(".clinical-reason");
    const inicial = resumen.locator(".clinical-baseline");
    assert.equal(await motivo.getByText("Motivo de consulta", { exact: true }).count(), 1);
    assert.equal(await inicial.getByText("148/85 mmHg", { exact: true }).count(), 1);
    assert.ok((await motivo.boundingBox()).x < (await inicial.boundingBox()).x);
    const filas = ficha.locator("[data-hallazgos] > li");
    assert.deepEqual(await filas.locator("[data-nombre-medicion]").allTextContents(), ["Presión arterial", "Peso corporal"]);
    assert.equal(await filas.first().getByText(lectura.origen, { exact: true }).count(), 1);
    assert.equal(await filas.last().locator("[data-lectura]").textContent(), "72,3 kg");
    const hora = filas.first().locator("time");
    assert.match(await hora.textContent(), /^\d{2}:\d{2}$/);
    assert.equal(await hora.getAttribute("datetime"), lectura.momento);
    await pagina.setViewportSize({ width: 390, height: 844 });
    assert.ok((await motivo.boundingBox()).y < (await inicial.boundingBox()).y);
    assert.ok(await ficha.evaluate((dialogo) => dialogo.scrollWidth <= dialogo.clientWidth));
    await ficha.getByRole("button", { name: "Cerrar ventana" }).click();

    await pagina.getByRole("tab", { name: "Evidencia" }).click();
    const tarjeta = pagina.locator(`li[data-origen-id="${peso.medicion_id}"]`);
    assert.equal(await tarjeta.getByText(peso.origen, { exact: true }).textContent(), peso.origen);
    await tarjeta.getByRole("button", { name: "Consultar origen" }).click();
    const origen = pagina.getByRole("dialog", { name: "Origen de la evidencia" });
    assert.equal(await origen.locator("[data-lectura]").textContent(), "72,3 kg");
    assert.equal(await origen.locator("time").getAttribute("datetime"), peso.momento);
    await origen.getByText("Valoración instrumental", { exact: true }).waitFor();
  });
});

test("la atención de LR mantiene las acciones, los exámenes y el cuaderno junto al retrato", opciones, async () => {
  const vista = { ...intento, respiraciones_simuladas: 26, turnos: [turno], evidencias: [{
    tipo: "turno", origen_id: turno.turno_id, categoria: "declaracion", autor: "LR", origen: "Entrevista", texto: turno.respuesta,
  }] };
  await enPagina({
    "POST /api/intentos": (route) => route.fulfill({ status: 201, json: vista }),
    ["GET " + peticionIntento]: (route) => route.fulfill({ json: vista }),
  }, async (pagina) => {
    await pagina.setViewportSize({ width: 1231, height: 706 });
    await pagina.getByRole("button", { name: "Iniciar caso" }).click();
    const acciones = pagina.getByRole("region", { name: "Acciones y exámenes" });
    const retrato = pagina.getByRole("img", { name: "Paciente LR" });
    const cuaderno = pagina.getByRole("region", { name: "Cuaderno de atención" });
    const izquierda = await acciones.boundingBox();
    const centro = await retrato.boundingBox();
    const derecha = await cuaderno.boundingBox();
    assert.ok(izquierda && centro && derecha && izquierda.x < centro.x && centro.x < derecha.x);
    assert.equal(izquierda.y, derecha.y);
    assert.equal(izquierda.height, derecha.height);
    assert.equal(await pagina.locator(".atencion-view > .panel").count(), 1);
    const signos = acciones.getByRole("tabpanel", { name: "General" });
    assert.equal(await signos.evaluate((panel) => panel.scrollHeight - panel.clientHeight), 0);
    const etiquetas = await signos.locator(".tool-grid").first().getByRole("button").allTextContents();
    assert.deepEqual(etiquetas.map((etiqueta) => etiqueta.trim()),
      ["Presión", "Signos vitales", "Temperatura", "Respiración", "Saturación", "Peso"]);
    const boton = (nombre) => acciones.getByRole("button", { name: nombre, exact: true });
    for (const [control, titulo] of [["Ficha clínica", "Ficha clínica"], ["Evolución", "Evolución"],
      ["Indicaciones", "Indicaciones"], ["Pedir ayuda", "Ayuda en la atención"], ["Ver brazo", "Vista del brazo · LR"]]) {
      await boton(control).click();
      await pagina.getByRole("dialog", { name: titulo }).getByRole("button", { name: "Cerrar ventana" }).click();
    }
    await boton("Ampliar").click();
    await pagina.getByRole("dialog", { name: "Paciente · LR" }).getByRole("button", { name: "Reducir imagen" }).click();

    await acciones.getByRole("tab", { name: "General" }).press("ArrowRight");
    const adicionales = acciones.getByRole("tabpanel", { name: "Adicionales" });
    await adicionales.getByLabel("Buscar examen").fill("torax");
    await adicionales.getByRole("heading", { name: "Radiografía de tórax" }).waitFor();
    await adicionales.getByLabel("Categoría").selectOption("Funcional");
    await adicionales.getByText(/Sin coincidencias/).waitFor();
    await adicionales.getByLabel("Buscar examen").clear();
    await adicionales.getByRole("button", { name: "Solicitar ECG inicial" }).waitFor();
    assert.ok(await boton("Ficha clínica").isVisible());

    await cuaderno.getByRole("tab", { name: "Notas" }).click();
    const notas = cuaderno.getByRole("tabpanel", { name: "Notas" });
    await notas.getByText("Sin apuntes", { exact: true }).waitFor();
    const entrada = notas.getByLabel("Añadir un punto");
    await entrada.fill("Apunte todavía sin guardar");
    await notas.getByRole("button", { name: "Consultar evidencia" }).click();
    const evidencia = cuaderno.getByRole("tabpanel", { name: "Evidencia" });
    await evidencia.getByRole("heading", { name: "Hallazgos obtenidos" }).waitFor();
    await evidencia.locator("[data-origen-id]").getByRole("button", { name: "Consultar origen" }).click();
    await pagina.getByRole("dialog", { name: "Origen de la evidencia" }).getByRole("button", { name: "Ir al mensaje" }).click();
    const respuesta = cuaderno.locator(".bubble.highlighted");
    assert.equal(await respuesta.locator("p").textContent(), turno.respuesta);
    await cuaderno.getByRole("tab", { name: "Notas" }).click();
    assert.equal(await entrada.inputValue(), "Apunte todavía sin guardar");
    await cuaderno.getByRole("tab", { name: "Hipótesis" }).click();
    await cuaderno.getByText("Sin hipótesis guardada", { exact: true }).waitFor();
    await cuaderno.getByRole("button", { name: "Fundamentar hipótesis" }).click();
    await cuaderno.getByRole("group", { name: "Hipótesis principal", exact: true }).waitFor();
    await cuaderno.getByRole("button", { name: "Revisar entrega" }).click();
    await pagina.getByRole("heading", { name: "Revisar antes de entregar" }).waitFor();
    await pagina.getByRole("button", { name: "Seguir editando" }).click();

    await pagina.setViewportSize({ width: 390, height: 844 });
    assert.equal(await pagina.evaluate(() => document.documentElement.scrollWidth), 390);
    assert.ok(await cuaderno.isVisible());
    assert.ok(!await retrato.isVisible());
    await pagina.getByRole("button", { name: "Paciente", exact: true }).click();
    assert.ok(await retrato.isVisible());
    await pagina.getByRole("button", { name: "Acciones", exact: true }).click();
    assert.ok(await adicionales.isVisible());
    assert.ok(!await cuaderno.isVisible());
  });
});

test("la práctica sigue disponible cuando el diálogo libre y la evaluación dependen de Ollama", opciones, async () => {
  let disponible = false;
  const aviso = "Revisa los registros y reinicia el servicio de inferencia.";
  await enPagina({
    "GET /api/estado": (route) => route.fulfill({
      json: {
        base: { disponible: true },
        modelo: { disponible, ...(disponible ? {} : { aviso }) },
        despacho: { disponible, motivo: disponible ? null : "motor_no_verificado" },
      },
    }),
  }, async (pagina) => {
    await pagina.getByRole("button", { name: "Estado de la práctica" }).click({ timeout: 2500 });
    const dialogo = pagina.getByRole("dialog");
    await dialogo.getByText("Práctica · Disponible", { exact: true }).waitFor();
    await dialogo.getByText("Diálogo libre · No disponible", { exact: true }).waitFor();
    await dialogo.getByText("Evaluación · En espera de inferencia", { exact: true }).waitFor();
    const continuidad = aviso + " Puedes continuar con las actividades disponibles.";
    await dialogo.getByText(continuidad, { exact: true }).waitFor();
    disponible = true;
    await dialogo.getByRole("button", { name: "Actualizar estado" }).click();
    await dialogo.getByText("Diálogo libre · Disponible", { exact: true }).waitFor();
    await dialogo.getByText("Evaluación · Disponible", { exact: true }).waitFor();
    assert.equal(await dialogo.getByText(continuidad, { exact: true }).count(), 0);
  });
});
