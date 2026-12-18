import assert from "node:assert/strict";
import test from "node:test";
import { ejecutarComparacionFocal } from "./comparar.ts";

test("restaura por brazo y conserva la hora de oferta aun cuando otra respuesta sigue pendiente", async () => {
  const linea: string[] = [];
  const brazo = (id: string) => ({ id, revision: "a".repeat(40), puerto: 18792, sesiones: {} });
  const oferta = (referencia: string, desdeMs: number) => ({
    referencia, desdeMs, hastaMs: 2000, identidad: referencia, intento: referencia, agente: "lr" as const,
    sesion: referencia, revision: 1, accion: "entrevista" as const, texto: "control", clave: referencia,
  });
  const ejecutar = (par: string[]) => ejecutarComparacionFocal({ modalidad: "doble",
    calendario: { serie: "S", corteMs: 2000, ofertas: [oferta("primera", 0), oferta("segunda", 10)] },
    brazos: par.map(brazo) }, {
    restaurar: async b => { linea.push("restaurar-" + b.id); },
    cliente: async b => {
      let tiempo = 0;
      const primera = Promise.withResolvers<void>();
      return {
        ahora: () => tiempo,
        esperar: async ms => { tiempo += ms; },
        solicitar: async (sesion, peticion) => {
          linea.push(b.id + "-" + peticion.metodo + "-" + sesion);
          if (sesion === "primera") await primera.promise;
          else primera.resolve();
          return { estado: 201, cuerpo: { intento_id: sesion, operacion_id: "op-" + sesion,
            revision: 2, turno_id: "turno-" + sesion, pregunta: "control" } };
        },
      };
    },
  });
  const salida = await ejecutar(["A", "B"]);
  assert.deepEqual(linea, ["restaurar-A", "A-POST-primera", "A-POST-segunda",
    "restaurar-B", "B-POST-primera", "B-POST-segunda"]);
  for (const { resultado } of salida.miembros) {
    assert.deepEqual(resultado.resultados.map(o => o.programada), [0, 10]);
    assert.equal(resultado.confirmacion.numerador, 2);
  }
  assert.equal(salida.diferencias.p95Confirmadas.absoluta, 0);
  await assert.rejects(ejecutar(["A", "A"]), /distintos/);
});

test("solo reenvía un 429 expreso tras revisar la causa y acreditar ausencia de envío", async () => {
  const { ejecutarOfertaComparativa } = await import("./perfiles.ts");
  for (const causaResuelta of [false, true]) {
    const historia: string[] = [];
    let t = 0;
    let posts = 0;
    const resultado = await ejecutarOfertaComparativa({ ruta: "/api/intentos/i/turnos", intento: "i",
      autorizaReintento: true, clave: "misma", revision: 2, texto: "control", hasta: 3000 }, {
      ahora: () => t, esperar: async ms => { t += ms; },
      recuperacionVerificada: async motivo => motivo === "sin_cupo" && causaResuelta,
      pruebaConciliacion: respuesta => respuesta.estado === 200
        ? { intento: "i", fin: true, efecto: false, clase: "sin_envio" } : null,
      solicitar: async p => {
        historia.push(p.metodo);
        if (p.metodo === "GET") return { estado: 200, cuerpo: { intento_id: "i", sin_envio_comprobado: true } };
        assert.equal(p.cabeceras["Idempotency-Key"], "misma");
        assert.equal(p.cabeceras["X-Revision-Esperada"], "2");
        assert.deepEqual(p.cuerpo, { texto: "control" });
        if (++posts === 1) return { estado: 429, esperaMs: 1500, cuerpo: { motivo: "sin_cupo", reintentable: true } };
        assert.ok(t >= 1500);
        return { estado: 201, cuerpo: { intento_id: "i", operacion_id: "op-i", turno_id: "t-i",
          revision: 3, pregunta: "control" } };
      },
    });
    assert.deepEqual(historia, causaResuelta ? ["POST", "GET", "POST"] : ["POST", "GET"]);
    assert.equal(resultado.acuse !== null, causaResuelta);
  }
});

test("restaura SQLite en un destino nuevo sin alterar ni reemplazar el original", async () => {
  const { restaurarBaseFocal } = await import("./comparar.ts");
  const { mkdtemp, readFile, rm } = await import("node:fs/promises");
  const { createHash } = await import("node:crypto");
  const { tmpdir } = await import("node:os");
  const { join } = await import("node:path");
  const { DatabaseSync } = await import("node:sqlite");
  const carpeta = await mkdtemp(join(tmpdir(), "sircle-restaurar-focal-"));
  const origen = join(carpeta, "origen.sqlite");
  const destino = join(carpeta, "destino.sqlite");
  const huella = async (ruta: string) => createHash("sha256").update(await readFile(ruta)).digest("hex");
  try {
    const db = new DatabaseSync(origen);
    db.exec("CREATE TABLE control (id INTEGER PRIMARY KEY, acuse TEXT NOT NULL) STRICT; INSERT INTO control VALUES (1,'confirmado')");
    db.close();
    const sha = await huella(origen);
    await assert.rejects(restaurarBaseFocal(origen, destino, "0".repeat(64)), /no coincide/);
    assert.equal(await restaurarBaseFocal(origen, destino, sha), await huella(destino));
    const copia = new DatabaseSync(destino);
    assert.equal(copia.prepare("SELECT acuse FROM control WHERE id=1").get()?.acuse, "confirmado");
    copia.exec("UPDATE control SET acuse='cambio propio'");
    copia.close();
    await assert.rejects(restaurarBaseFocal(origen, destino, sha), /EEXIST/);
    assert.equal(await huella(origen), sha);
  } finally {
    await rm(carpeta, { force: true, recursive: true });
  }
});

test("sin clave restringe la recuperación al ID opaco y no envía una mutación", async () => {
  const { consultarOperacionPropia } = await import("./perfiles.ts");
  const ajena = await consultarOperacionPropia("i", "op/servidor", async p => {
    assert.equal(p.metodo, "GET");
    assert.deepEqual(p.cabeceras, {});
    assert.equal(p.ruta, "/api/intentos/i/operacion?operacion_id=op%2Fservidor");
    return { estado: 200, cuerpo: { operacion_id: "op/servidor", intento_id: "ajeno" } };
  });
  assert.deepEqual(ajena, { estado: 409, cuerpo: null });
});

test("una pareja incompleta deja banda indeterminada y no mezcla percentiles", async () => {
  const { bandaPorPares } = await import("./comparar.ts");
  assert.deepEqual(bandaPorPares([{ a: 10, b: 12 }, { a: 15, b: 10 }, { a: 18, b: 18 }], 1),
    { mediana: 0, rango: [-5, 2], rangoIntercuartil: [-5, 2], banda: 5 });
  assert.equal(bandaPorPares([{ a: 10, b: null }], 1), null);
});

test("los guiones L y M contabilizan lecturas, turnos útiles y entregas por separado", async () => {
  const { ejecutarCalendarioFocal } = await import("./comparar.ts");
  for (const serie of ["L", "M"] as const) {
    let p = 0;
    const base = { desdeMs: 0, hastaMs: 1000, agente: "lr" as const, revision: 3, sesion: "s", identidad: "actor", intento: "i" };
    const espera = { hablante: "LR", tipo_respuesta: "hecho", respuesta: "oráculo sintético" };
    const ofertas = [
      { ...base, referencia: "leer", accion: "lectura" as const },
      { ...base, referencia: "preguntar", accion: "entrevista" as const, texto: "prueba", clave: "uno", esperado: espera },
      ...(serie === "M" ? [{ ...base, referencia: "entregar", intento: "i2", accion: "entrega" as const, clave: "dos" }] : []),
    ];
    const resultado = await ejecutarCalendarioFocal({ serie, corteMs: 1000, ofertas }, {
      ahora: () => p,
      esperar: async ms => { p += ms; },
      solicitar: async (_sesion, peticion) => {
        if (peticion.metodo === "GET") return { estado: 200, cuerpo: { intento_id: "i" } };
        if (peticion.ruta.endsWith("/entrega")) return { estado: 201, cuerpo: { intento_id: "i2", entrega_id: "e2" } };
        return { estado: 201, cuerpo: { ...espera, intento_id: "i", turno_id: "t",
          operacion_id: "o", revision: 4, pregunta: "prueba" } };
      },
      telemetria: async () => ({ cobertura: { acuse: true, llamada: true, cola: false, admision: false },
        eventos: [{ operacion: "preguntar", etapa: "llamada", ejecucion: "x1" },
          { operacion: "preguntar", etapa: "acuse" }] }),
    });
    assert.equal(resultado.calidad.utiles, 1);
    assert.equal(resultado.calidad.llamadasPorUtil, 1);
    assert.equal(resultado.estudiantesActivos, 1);
    assert.equal(resultado.resumen.total.n, 1);
    assert.deepEqual(resultado.confirmacion.porClase.entrega, serie === "M"
      ? { numerador: 1, denominador: 1 } : { numerador: 0, denominador: 0 });
  }
});

test("un 200 sin acuse válido permanece sin confirmar", async () => {
  const { ejecutarCalendarioFocal } = await import("./comparar.ts");
  const oferta = { referencia: "r", identidad: "actor", intento: "i", agente: "lr" as const,
    sesion: "s", revision: 1, accion: "entrevista" as const, texto: "control",
    clave: "clave", desdeMs: 0, hastaMs: 1000 };
  const resultado = await ejecutarCalendarioFocal({ serie: "L", corteMs: 1000, ofertas: [oferta] }, {
    ahora: () => 0,
    esperar: async () => {},
    solicitar: async () => ({ estado: 200, cuerpo: { intento_id: "otro", pregunta: "control" } }),
  });
  assert.equal(resultado.resultados[0].terminal, null);
  assert.equal(resultado.confirmacion.numerador, 0);
  assert.equal(resultado.resumen.total.censurados, 1);
});

test("el calendario transmite las pruebas de conciliación antes de un reintento expreso", async () => {
  const { ejecutarCalendarioFocal } = await import("./comparar.ts");
  let tiempo = 0;
  let posts = 0;
  const resultado = await ejecutarCalendarioFocal({ serie: "S", corteMs: 5000, ofertas: [{
    referencia: "r", identidad: "actor", intento: "i", agente: "lr", sesion: "s",
    revision: 1, accion: "entrevista", texto: "control", clave: "k", desdeMs: 0,
    hastaMs: 5000, autorizaReintento: true,
  }] }, {
    ahora: () => tiempo,
    esperar: async ms => { tiempo += ms; },
    recuperacionVerificada: async (sesion, motivo) => sesion === "s" && motivo === "sin_cupo",
    pruebaConciliacion: (sesion, respuesta) => sesion === "s" && respuesta.estado === 200
      ? { intento: "i", fin: true, efecto: false, clase: "sin_envio" } : null,
    solicitar: async (_, peticion) => {
      if (peticion.metodo === "GET") return { estado: 200, cuerpo: { intento_id: "i" } };
      if (++posts === 1) return { estado: 429, cuerpo: { motivo: "sin_cupo", reintentable: true } };
      return { estado: 201, cuerpo: { intento_id: "i", pregunta: "control",
        operacion_id: "op", turno_id: "t", revision: 2 } };
    },
  });
  assert.equal(posts, 2);
  assert.equal(resultado.confirmacion.numerador, 1);
});

test("una ejecución incierta requiere fin acreditado y consume la toma de recuperación una sola vez", async () => {
  const { ejecutarOfertaComparativa } = await import("./perfiles.ts");
  for (const fin of [false, true]) {
    let tiempo = 0;
    const envios: { metodo: string; toma?: string }[] = [];
    const resultado = await ejecutarOfertaComparativa({
      ruta: "/api/intentos/i/turnos", intento: "i", clave: "k", revision: 1,
      texto: "control", hasta: 4000, autorizaReintento: true,
    }, {
      ahora: () => tiempo,
      esperar: async ms => { tiempo += ms; },
      pruebaConciliacion: () => fin
        ? { intento: "i", fin: true, efecto: false, clase: "incierta", recuperarToma: "toma-1" }
        : null,
      solicitar: async peticion => {
        envios.push({ metodo: peticion.metodo, toma: peticion.cabeceras["X-Recuperar-Toma"] });
        if (peticion.metodo === "GET") return { estado: 200, cuerpo: { intento_id: "i", estado: "incierta" } };
        if (envios.length === 1) return { estado: null, cuerpo: null };
        return { estado: 201, cuerpo: { intento_id: "i", pregunta: "control", operacion_id: "op",
          turno_id: "turno", revision: 2 } };
      },
    });
    assert.equal(envios.filter(e => e.metodo === "POST").length, fin ? 2 : 1);
    assert.equal(envios.at(-1)?.toma, fin ? "toma-1" : undefined);
    assert.equal(resultado.acuse !== null, fin);
  }
});
test("P conserva las 36 ráfagas, el drenaje y la rotación contextual de los tres actores", async () => {
  const { calendarioPrimarioP } = await import("./comparar.ts");
  const perfiles = (["lr", "dan_sparks", "nannu"] as const).map(agente => {
    const entrada = (clase: string, n: number) => ({ agente, identidad: agente, intento: `${agente}-${clase}-${n}`,
      sesion: agente, revision: 1, texto: `${clase}-${n}`, esperado: { hablante: agente, tipo_respuesta: "hecho", respuesta: "oráculo" } });
    return { agente, rapidas: Array.from({ length: 24 }, (_, n) => entrada("rápida", n)),
      contextuales: Array.from({ length: 12 }, (_, n) => entrada("contextual", n)) };
  });
  const calendario = calendarioPrimarioP(1, perfiles);
  assert.equal(calendario.corteMs, 915000);
  assert.equal(calendario.ofertas.length, 108);
  for (let ronda=0; ronda<36; ronda++) {
    const rafaga=calendario.ofertas.slice(ronda*3,ronda*3+3);
    assert.equal(rafaga.filter(o=>o.texto?.startsWith("contextual")).length,1);
    assert.ok(rafaga.every(o=>o.desdeMs===ronda*25000 && o.hastaMs-o.desdeMs===40000));
  }
  assert.equal(new Set(calendario.ofertas.map(o=>o.clave)).size,108);
  assert.notEqual(calendario.ofertas[0].texto,calendarioPrimarioP(2,perfiles).ofertas[0].texto);
  assert.throws(()=>calendarioPrimarioP(0,perfiles));
});
