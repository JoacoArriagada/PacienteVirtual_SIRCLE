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
        if (peticion.ruta.endsWith("/entrega")) return { estado: 201, cuerpo: { intento_id: "i2", entrega_id: "e2",
          revision: (peticion.cuerpo as { revision_esperada: number }).revision_esperada } };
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

test("un acuse con revisión sin avance o salto no acredita una escritura", async () => {
  const { ejecutarOfertaComparativa } = await import("./perfiles.ts");
  for (const revision of [7, 9]) {
    const resultado = await ejecutarOfertaComparativa({ ruta: "/api/intentos/i/turnos", intento: "i",
      clave: "clave", revision: 7, texto: "control", hasta: 3000 }, {
      ahora: () => 0, esperar: async () => {},
      solicitar: async () => ({ estado: 201, cuerpo: { intento_id: "i", operacion_id: "op", turno_id: "t",
        pregunta: "control", revision } }),
    });
    assert.equal(resultado.acuse, null);
  }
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

test("las ofertas programadas usan la revisión confirmada sin retrasar una oferta competidora", async () => {
  const { ejecutarCalendarioFocal } = await import("./comparar.ts");
  let tiempo = 0;
  const revisiones: string[] = [];
  const base = { identidad: "actor", intento: "i", agente: "lr" as const, sesion: "s", revision: 1,
    accion: "entrevista" as const, texto: "control" };
  const resultado = await ejecutarCalendarioFocal({ serie: "M", corteMs: 5000, ofertas: [
    { ...base, referencia: "primera", clave: "k1", desdeMs: 0, hastaMs: 4000 },
    { ...base, referencia: "segunda", clave: "k2", desdeMs: 1000, hastaMs: 4000 },
  ] }, {
    ahora: () => tiempo,
    esperar: async ms => { await new Promise<void>(resolve => setImmediate(resolve)); tiempo += ms; },
    solicitar: async (_, peticion) => {
      revisiones.push(peticion.cabeceras["X-Revision-Esperada"]);
      return { estado: 201, cuerpo: { intento_id: "i", operacion_id: "op-" + revisiones.length,
        turno_id: "t-" + revisiones.length, revision: 1 + revisiones.length, pregunta: "control" } };
    },
  });
  assert.deepEqual(revisiones, ["1", "2"]);
  assert.equal(resultado.confirmacion.numerador, 2);
  assert.deepEqual(resultado.resultados.map(r => r.programada), [0, 1000]);
  await assert.rejects(ejecutarCalendarioFocal({ serie: "M", corteMs: 5000, ofertas: [
    { ...base, referencia: "c", clave: "c", desdeMs: 0, hastaMs: 4000 },
    { ...base, referencia: "d", clave: "d", revision: 2, desdeMs: 1000, hastaMs: 4000 },
  ] }, { ahora: () => 0, esperar: async () => {}, solicitar: async () => ({ estado: 422, cuerpo: null }) }),
  /revisión inicial/);

  const liberada = Promise.withResolvers<void>();
  const simultaneas: string[] = [];
  const competencia = await ejecutarCalendarioFocal({ serie: "M", corteMs: 5000, ofertas: [
    { ...base, referencia: "a", clave: "a", desdeMs: 0, hastaMs: 500 },
    { ...base, referencia: "b", clave: "b", desdeMs: 0, hastaMs: 500 },
  ] }, {
    ahora: () => 0, esperar: async () => {},
    solicitar: async (_, peticion) => {
      simultaneas.push(peticion.cabeceras["X-Revision-Esperada"]);
      if (simultaneas.length === 1) {
        await liberada.promise;
        return { estado: 201, cuerpo: { intento_id: "i", operacion_id: "op-a", turno_id: "t-a", revision: 2, pregunta: "control" } };
      }
      liberada.resolve();
      return { estado: 409, cuerpo: {} };
    },
  });
  assert.deepEqual(simultaneas, ["1", "1"]);
  assert.equal(competencia.confirmacion.numerador, 1);
  assert.deepEqual(competencia.resultados.map(r => r.programada), [0, 0]);
});

test("una lectura ajena no acredita aislamiento ni modifica la revisión del intento propio", async () => {
  const { ejecutarCalendarioFocal } = await import("./comparar.ts");
  for (const propia of [false, true]) {
    let tiempo = 0;
    let revisionEnviada = "";
    const base = { identidad: "actor", intento: "i", agente: "lr" as const, sesion: "s", revision: 1 };
    const resultado = await ejecutarCalendarioFocal({ serie: "L", corteMs: 3000, ofertas: [
      { ...base, referencia: "leer", accion: "lectura", desdeMs: 0, hastaMs: 2000 },
      { ...base, referencia: "turno", accion: "entrevista", texto: "control", clave: "k", desdeMs: 1000, hastaMs: 2000 },
    ] }, {
      ahora: () => tiempo,
      esperar: async ms => { await new Promise<void>(resolve => setImmediate(resolve)); tiempo += ms; },
      solicitar: async (_, peticion) => {
        if (peticion.metodo === "GET") return { estado: 200, cuerpo: {
          intento_id: propia ? "i" : "ajeno", estudiante_id: propia ? "actor" : "otro", revision: 5,
        } };
        revisionEnviada = peticion.cabeceras["X-Revision-Esperada"];
        return { estado: 409, cuerpo: {} };
      },
    });
    assert.equal(revisionEnviada, propia ? "5" : "1");
    assert.deepEqual(resultado.lecturas, { ofrecidas: 1, propias: propia ? 1 : 0,
      cruzadas: propia ? 0 : 1, sinVerificar: 0 });
  }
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

test("M programa tres ventanas con dos entrevistas y entregas independientes", async () => {
  const { calendarioConvivenciaM } = await import("./comparar.ts");
  const entrada = (agente: "lr" | "dan_sparks", intento: string) => ({
    agente, identidad: agente, intento, sesion: agente, revision: 1, texto: "pregunta autorizada",
    esperado: { hablante: agente, tipo_respuesta: "hecho", respuesta: "oráculo de ensayo" },
  });
  const ventanas = Array.from({ length: 3 }, (_, n) => ({
    actores: (["lr", "dan_sparks"] as const).map(agente => ({
      agente, rapidas: Array.from({ length: 10 }, () => entrada(agente, `entrevista-${agente}`)),
      contextuales: Array.from({ length: 2 }, () => entrada(agente, `entrevista-${agente}`)),
    })),
    entrega: { ...entrada("lr", `entrega-${n}`), identidad: `entrega-${n}` },
  }));
  const calendario = calendarioConvivenciaM(ventanas);
  const corto = calendarioConvivenciaM(ventanas, 0.05);
  assert.equal(calendario.serie, "M");
  assert.equal(calendario.corteMs, 940000);
  assert.equal(calendario.ofertas.length, 75);
  assert.equal(corto.corteMs, 47000);
  assert.equal(corto.ofertas.length, 75);
  assert.equal(corto.ofertas.filter(o => o.accion === "entrega").length, 3);
  assert.deepEqual(corto.ofertas.map(o => o.referencia), calendario.ofertas.map(o => o.referencia));
  assert.throws(() => calendarioConvivenciaM(ventanas, 0.001), /escala temporal/);
  assert.equal(new Set(calendario.ofertas.map(o => o.referencia)).size, 75);
  for (let ventana = 0; ventana < 3; ventana++) {
    const inicio = ventana * 300000;
    const deVentana = calendario.ofertas.filter(o => o.desdeMs >= inicio && o.desdeMs < inicio + 300000);
    const entregas = deVentana.filter(o => o.accion === "entrega");
    assert.deepEqual(entregas.map(o => o.desdeMs - inicio), [45000]);
    for (const agente of ["lr", "dan_sparks"]) {
      const actor = deVentana.filter(o => o.accion === "entrevista" && o.agente === agente);
      assert.deepEqual(actor.filter(o => o.rutaEsperada === "rapida").map(o => o.desdeMs - inicio),
        Array.from({ length: 10 }, (_, n) => n * 30000));
      assert.deepEqual(actor.filter(o => o.rutaEsperada === "contextual").map(o => o.desdeMs - inicio), [5000, 225000]);
    }
  }
  ventanas[1].entrega.intento = "entrevista-lr";
  assert.throws(() => calendarioConvivenciaM(ventanas), /independiente/);
});

test("R drena cada ráfaga antes de ofrecer la siguiente y mantiene revisiones propias", async () => {
  const { ejecutarRafagasR } = await import("./comparar.ts");
  const actores = ["lr", "dan_sparks", "nannu"] as const;
  const rafagas = Array.from({ length: 10 }, () => actores.map(agente => ({
    agente, identidad: agente, intento: `i-${agente}`, sesion: agente, revision: 1, texto: "pregunta breve",
    esperado: { hablante: agente, tipo_respuesta: "hecho", respuesta: "respuesta" },
  })));
  const revisiones = new Map<string, number>();
  let iniciadas = 0;
  let terminadas = 0;
  let barrera = Promise.withResolvers<void>();
  const salida = await ejecutarRafagasR("mezcla", rafagas, {
    ahora: () => 0, esperar: async () => {},
    solicitar: async (sesion, peticion) => {
      assert.equal(terminadas, Math.floor(iniciadas / 3) * 3);
      const numero = ++iniciadas;
      const propia = barrera;
      if (numero % 3 === 0) { barrera = Promise.withResolvers<void>(); propia.resolve(); }
      await propia.promise;
      const revision = Number(peticion.cabeceras["X-Revision-Esperada"]);
      assert.equal(revision, (revisiones.get(sesion) ?? 0) + 1);
      revisiones.set(sesion, revision);
      terminadas++;
      return { estado: 201, cuerpo: { intento_id: `i-${sesion}`, operacion_id: `op-${numero}`,
        turno_id: `t-${numero}`, revision: revision + 1, pregunta: "pregunta breve",
        hablante: sesion, tipo_respuesta: "hecho", respuesta: "respuesta" } };
    },
  });
  assert.equal(salida.rafagas.length, 10);
  assert.equal(salida.omitidas, 0);
  assert.equal(salida.detencion, null);
  assert.equal(iniciadas, 30);
  assert.ok(salida.rafagas.every(r => r.confirmacion.numerador === 3));
  let tiempo = 0;
  let envios = 0;
  const incierta = await ejecutarRafagasR("mezcla", rafagas, {
    ahora: () => tiempo, esperar: async ms => { tiempo += ms; },
    solicitar: async (_, peticion) => {
      if (peticion.metodo === "POST") envios++;
      return { estado: null, cuerpo: null };
    },
  });
  assert.equal(envios, 3);
  assert.equal(incierta.rafagas.length, 1);
  assert.equal(incierta.omitidas, 9);
  assert.equal(incierta.detencion, "resultado_sin_conciliar");
  await assert.rejects(ejecutarRafagasR("lr", rafagas, { ahora: () => 0, esperar: async () => {},
    solicitar: async () => ({ estado: 422, cuerpo: null }) }), /configuración/);
});

test("S elige por secuencia el primer 429, sin sustituirlo, y drena cada ráfaga", async () => {
  const { ejecutarRafagasS } = await import("./comparar.ts");
  const { conciliarReintento } = await import("./perfiles.ts");
  const crear = (indice: number) => ({ agente: "lr" as const, identidad: `actor-${indice}`,
    intento: `intento-${indice}`, sesion: `sesion-${indice}`, revision: 1, texto: `pregunta-${indice}`,
    esperado: { hablante: "LR", tipo_respuesta: "hecho", respuesta: "respuesta" } });
  const rafagas = Array.from({ length: 10 }, () => ({ entrevistas: Array.from({ length: 5 }, (_, i) => crear(i)),
    lectura: crear(5), rapida: crear(6) }));
  for (const modo of ["resuelto", "sin_cupo", "proteccion"] as const) {
    const envios = new Map<string, number>();
    const reintentos: string[][] = Array.from({ length: 10 }, () => []);
    const orden: string[] = [];
    const revisiones: number[] = [];
    const salida = await ejecutarRafagasS(rafagas, {
      ahora: () => 0, esperar: async () => {},
      recuperacionVerificada: async sesion => sesion !== "sesion-1" || modo !== "sin_cupo",
      pruebaConciliacion: (sesion, respuesta) => conciliarReintento(`intento-${sesion.split("-")[1]}`, respuesta),
      solicitar: async (sesion, peticion) => {
        const indice = Number(sesion.split("-")[1]);
        if (peticion.metodo === "GET" && !peticion.ruta.includes("/operacion")) {
          orden.push("lectura");
          return { estado: 200, cuerpo: { intento_id: `intento-${indice}`, estudiante_id: `actor-${indice}`, revision: 1 } };
        }
        if (peticion.metodo === "GET") return { estado: 200, cuerpo: { operacion_id: `op-${sesion}`,
          estado: "resuelta", accion: "entrevista", motivo: "rechazo_sin_envio" } };
        const clave = peticion.cabeceras["Idempotency-Key"];
        const ronda = Number(clave.split("-")[1]) - 1;
        const anterior = envios.get(clave) ?? 0;
        envios.set(clave, anterior + 1);
        if (indice < 5 && anterior === 0) orden.push(`inicial-${indice}`);
        if (indice === 0 && anterior === 0) revisiones.push(Number(peticion.cabeceras["X-Revision-Esperada"]));
        if (indice === 6) orden.push("rapida");
        if (indice < 5 && anterior === 0 && (indice === 1 || indice === 2)) {
          if (indice === 1) await new Promise(resolve => setTimeout(resolve, 5));
          return { estado: indice === 1 && modo === "proteccion" ? 503 : 429, esperaMs: 1000,
            cuerpo: { codigo: "cola_saturada", reintentable: true } };
        }
        if (anterior > 0) reintentos[ronda].push(sesion);
        return { estado: 201, cuerpo: { intento_id: `intento-${indice}`, operacion_id: `op-${sesion}`,
          turno_id: `turno-${clave}`, revision: Number(peticion.cabeceras["X-Revision-Esperada"]) + 1,
          pregunta: (peticion.cuerpo as { texto: string }).texto } };
      },
    });
    assert.equal(salida.rafagas.length, 10);
    assert.equal(salida.omitidas, 0);
    assert.deepEqual(reintentos, Array.from({ length: 10 }, () => modo === "sin_cupo" ? [] :
      [modo === "proteccion" ? "sesion-2" : "sesion-1"]));
    assert.deepEqual(revisiones, Array.from({ length: 10 }, (_, i) => i + 1));
    assert.deepEqual(orden.slice(0, 7), ["inicial-0", "inicial-1", "inicial-2", "inicial-3", "inicial-4", "lectura", "rapida"]);
    assert.equal(salida.rafagas[0].lecturas.propias, 1);
    assert.deepEqual(salida.rafagas[0].controlesDuranteEspera, { lectura: true, rapida: true });
  }
  const invalida = structuredClone(rafagas);
  invalida[0].lectura.intento = invalida[0].entrevistas[0].intento;
  await assert.rejects(ejecutarRafagasS(invalida, { ahora: () => 0, esperar: async () => {},
    solicitar: async () => ({ estado: 400, cuerpo: null }) }), /distintos/);
  let tiempo = 0;
  const incierta = await ejecutarRafagasS(rafagas, {
    ahora: () => tiempo, esperar: async ms => { tiempo += ms; },
    solicitar: async (sesion, peticion) => {
      const indice = Number(sesion.split("-")[1]);
      if (sesion === "sesion-0") return { estado: 202, cuerpo: { intento_id: "intento-0", operacion_id: "pendiente" } };
      if (peticion.metodo === "GET") return { estado: 200, cuerpo: { intento_id: `intento-${indice}`,
        estudiante_id: `actor-${indice}`, revision: 1 } };
      return { estado: 201, cuerpo: { intento_id: `intento-${indice}`, operacion_id: `op-${sesion}`,
        turno_id: `turno-${sesion}`, revision: 2, pregunta: (peticion.cuerpo as { texto: string }).texto } };
    },
  });
  assert.equal(incierta.rafagas.length, 1);
  assert.equal(incierta.omitidas, 9);
  assert.equal(incierta.detencion, "resultado_sin_conciliar");
});

test("F conserva los cinco actores, la alternancia y las ofertas de cada ciclo", async () => {
  const { calendarioPilotoF } = await import("./comparar.ts");
  const papeles = ["lr1", "lr2", "dan1", "dan2", "nannu"] as const;
  const ciclos = Array.from({ length: 3 }, (_, ciclo) => ({ actores: papeles.map((papel, indice) => ({
    papel, agente: indice < 2 ? "lr" as const : indice < 4 ? "dan_sparks" as const : "nannu" as const,
    identidad: papel, sesion: papel, intento: `${papel}-${ciclo}`, revision: 1, texto: "pregunta del piloto",
    rutaEsperada: "contextual" as "rapida" | "contextual",
    esperado: { hablante: papel, tipo_respuesta: "hecho", respuesta: "oráculo de ensayo" },
  })) }));
  for (const modalidad of ["rafaga", "programada"] as const) {
    const calendario = calendarioPilotoF(modalidad, ciclos);
    assert.equal(calendario.serie, "F");
    assert.equal(calendario.corteMs, 900000);
    assert.equal(calendario.ofertas.length, 15);
    for (let ciclo = 0; ciclo < 3; ciclo++) {
      const ofertas = calendario.ofertas.slice(ciclo * 5, ciclo * 5 + 5);
      assert.deepEqual(ofertas.map(o => o.desdeMs - ciclo * 300000),
        modalidad === "rafaga" ? [0, 0, 0, 0, 0] : [0, 15000, 30000, 45000, 60000]);
      assert.deepEqual(ofertas.map(o => o.accion), ciclo === 1
        ? ["entrevista", "entrega", "entrevista", "lectura", "entrevista"]
        : ["entrega", "entrevista", "lectura", "entrevista", "entrevista"]);
    }
  }
  ciclos[1].actores[4].rutaEsperada = "rapida";
  assert.throws(() => calendarioPilotoF("rafaga", ciclos), /contextual/);
  ciclos[1].actores[4].rutaEsperada = "contextual";
  ciclos[1].actores[0].intento = ciclos[0].actores[0].intento;
  assert.throws(() => calendarioPilotoF("rafaga", ciclos), /independiente/);
});

test("F con reflexión espera desde cada lectura y conserva los cortes de ciclo", async () => {
  const { ejecutarReflexionF } = await import("./comparar.ts");
  const papeles = ["lr1", "lr2", "dan1", "dan2", "nannu"] as const;
  const ciclos = Array.from({ length: 3 }, (_, ciclo) => ({ actores: papeles.map((papel, indice) => ({
    papel, agente: indice < 2 ? "lr" as const : indice < 4 ? "dan_sparks" as const : "nannu" as const,
    identidad: papel, sesion: papel, intento: `${papel}-${ciclo}`, revision: 1, texto: "pregunta",
    rutaEsperada: "contextual" as const,
    esperado: { hablante: papel, tipo_respuesta: "hecho", respuesta: "respuesta de ensayo" },
  })) }));
  let tiempo = 0;
  const esperas: { hasta: number; resolver: () => void }[] = [];
  let finalizado = false;
  const pendiente = ejecutarReflexionF(ciclos, {
    ahora: () => tiempo,
    esperar: ms => new Promise<void>(resolver => esperas.push({ hasta: tiempo + ms, resolver })),
    solicitar: async (sesion, peticion) => {
      const intento = decodeURIComponent(peticion.ruta.split("/")[3]);
      if (peticion.metodo === "GET") {
        if (intento === "lr1-0") await new Promise<void>(resolver => esperas.push({ hasta: 300000, resolver }));
        return { estado: 200, cuerpo: { intento_id: intento, estudiante_id: intento === "nannu-1" ? "ajeno" : sesion,
          revision: intento === "dan2-2" ? 2 : 1 } };
      }
      if (peticion.ruta.endsWith("/entrega")) return { estado: 201, cuerpo: { intento_id: intento, entrega_id: "e-" + intento,
        revision: (peticion.cuerpo as { revision_esperada: number }).revision_esperada } };
      return { estado: 201, cuerpo: { intento_id: intento, operacion_id: "op-" + intento, turno_id: "t-" + intento,
        revision: 2, pregunta: "pregunta", hablante: sesion, tipo_respuesta: "hecho", respuesta: "respuesta de ensayo" } };
    },
  }).finally(() => { finalizado = true; });
  for (let iteracion = 0; iteracion < 100 && !finalizado; iteracion++) {
    await new Promise<void>(resolve => setImmediate(resolve));
    if (finalizado) break;
    assert.ok(esperas.length, "El reloj debe tener un próximo corte o reflexión");
    tiempo = Math.min(...esperas.map(e => e.hasta));
    for (const espera of esperas.filter(e => e.hasta === tiempo)) espera.resolver();
    for (let i = esperas.length - 1; i >= 0; i--) if (esperas[i].hasta === tiempo) esperas.splice(i, 1);
  }
  const resultado = await pendiente;
  assert.equal(resultado.ofertas.length, 15);
  assert.equal(resultado.auxiliares.programadas, 15);
  assert.equal(resultado.auxiliares.ofrecidas, 15);
  assert.equal(resultado.auxiliares.noEmitidas, 0);
  assert.equal(resultado.auxiliares.propias, 14);
  assert.equal(resultado.auxiliares.cruzadas, 1);
  const tardia = resultado.ofertas.find(o => o.referencia.endsWith("1-lr1"));
  assert.equal(tardia?.omision, "lectura_fuera_del_ciclo");
  assert.equal(tardia?.resultado, null);
  const segunda = resultado.ofertas.find(o => o.referencia.endsWith("2-lr1"));
  assert.equal(segunda?.programada, 335000);
  const dan = resultado.ofertas.find(o => o.referencia.endsWith("2-dan1"));
  assert.equal(dan?.programada, 350000);
  const ajena = resultado.ofertas.find(o => o.referencia.endsWith("2-nannu"));
  assert.equal(ajena?.omision, "lectura_no_verificada");
  const distinta = resultado.ofertas.find(o => o.referencia.endsWith("3-dan2"));
  assert.equal(distinta?.omision, "revision_incompatible");
  assert.equal(resultado.ofertas.filter(o => o.resultado !== null).length, 12);
});

test("SC-15 exige seis mejoras emparejadas y conserva por separado la serie independiente", async () => {
  const { evaluarSC15 } = await import("./comparar.ts");
  const brazo = (mejorado: boolean, esC: boolean) => ({
    ofrecidas: esC ? 330 : 108, rechazadas: 0, utiles: esC ? 300 : mejorado ? 90 : 75,
    memoriaMediaBytes: mejorado ? 80 : 100,
    p95ConfirmadoMs: mejorado ? 20 : 30,
    utilesPorMinuto: mejorado ? 6 : 5,
    llamadasPorUtil: mejorado ? 0.2 : 0.5,
    llamadasEntrevista: mejorado ? 60 : 150,
    calidad: { correctas: 1, naturales: 1, precision: 1, cobertura: 1, abstencion: 1, falsosPositivos: 0 },
  });
  const par = (semilla: number, orden: "AA" | "AB" | "BA", mejorado: boolean, esC: boolean) => ({
    semilla, orden, ofertaA: "a".repeat(64), ofertaB: "a".repeat(64), condicionesEquivalentes: true,
    interrumpido: false, a: brazo(false, esC), b: brazo(mejorado, esC),
  });
  const serie = (esC: boolean) => ({ observacionControlada: true, sesgoExplicativo: false, controlesObligatorios: true,
    referencia: Array.from({ length: 5 }, (_, i) => par(i + 1, "AA", false, esC)),
    comparacion: (["AB", "BA", "BA", "AB", "AB", "BA"] as const).map((orden, i) => par(i + 1, orden, true, esC)),
  });
  const entrada = () => ({
    reserva: { intencionesComunes: 50, integra: true, independiente: true, familiasIneditas: true, controlesCompletos: true },
    p: serie(false), c: serie(true),
    resolucion: { memoriaMediaBytes: 1, p95ConfirmadoMs: 1, utilesPorMinuto: 0.1, llamadasPorUtil: 0.01 },
  });
  const valido = evaluarSC15(entrada());
  assert.equal(valido.estado, "cumple");
  assert.equal(valido.p.estado, "cumple");
  assert.equal(valido.c.estado, "cumple");

  const insuficiente = entrada();
  insuficiente.reserva.intencionesComunes = 49;
  const sinReserva = evaluarSC15(insuficiente);
  assert.equal(sinReserva.estado, "sin_demostrar");
  assert.equal(sinReserva.p.estado, "cumple");
  assert.equal(sinReserva.c.estado, "sin_demostrar");
  const contaminada = entrada();
  contaminada.reserva.familiasIneditas = false;
  assert.equal(evaluarSC15(contaminada).estado, "sin_demostrar");
  const cuentasIncompatibles = entrada();
  cuentasIncompatibles.p.comparacion[0].a.rechazadas = 40;
  cuentasIncompatibles.p.comparacion[0].b.rechazadas = 40;
  assert.equal(evaluarSC15(cuentasIncompatibles).estado, "sin_demostrar");

  for (const alterar of [
    (e: ReturnType<typeof entrada>) => { e.p.comparacion[0].ofertaB = "otra-oferta"; },
    (e: ReturnType<typeof entrada>) => { e.p.observacionControlada = false; },
    (e: ReturnType<typeof entrada>) => { e.p.sesgoExplicativo = true; },
    (e: ReturnType<typeof entrada>) => { e.p.controlesObligatorios = false; },
    (e: ReturnType<typeof entrada>) => { e.p.comparacion[0].b.utiles = 0; },
    (e: ReturnType<typeof entrada>) => { e.p.comparacion[0].b.utilesPorMinuto = 100; },
    (e: ReturnType<typeof entrada>) => { e.c.comparacion[0].b.llamadasEntrevista = 2; },
    (e: ReturnType<typeof entrada>) => { e.c.comparacion[0].b.ofrecidas = 329; },
    (e: ReturnType<typeof entrada>) => { e.p.comparacion[0].b.rechazadas = 1; },
    (e: ReturnType<typeof entrada>) => { e.p.comparacion[0].interrumpido = true; },
    (e: ReturnType<typeof entrada>) => { e.p.comparacion[0].b.calidad.cobertura = 0.5; },
    (e: ReturnType<typeof entrada>) => { e.p.comparacion[0].b.calidad.correctas = 0.94; },
    (e: ReturnType<typeof entrada>) => { e.c.comparacion[0].b.calidad.falsosPositivos = 1; },
    (e: ReturnType<typeof entrada>) => { e.p.comparacion.pop(); },
  ]) {
    const caso = entrada();
    alterar(caso);
    assert.notEqual(evaluarSC15(caso).estado, "cumple");
  }
  const desfavorable = entrada();
  desfavorable.p.comparacion[0].b.memoriaMediaBytes = 101;
  assert.equal(evaluarSC15(desfavorable).estado, "incumple");
  const dentroDelRuido = entrada();
  dentroDelRuido.p.referencia[0].b.memoriaMediaBytes = 80;
  assert.equal(evaluarSC15(dentroDelRuido).estado, "incumple");
  const ausente = entrada();
  (ausente.c.comparacion[0].b as { llamadasPorUtil: number | null }).llamadasPorUtil = null;
  assert.equal(evaluarSC15(ausente).estado, "sin_demostrar");
  const cero = entrada();
  cero.c.comparacion[0].b.llamadasPorUtil = 0;
  cero.c.comparacion[0].b.llamadasEntrevista = 0;
  assert.equal(evaluarSC15(cero).estado, "cumple");
});

test("el dictamen de consola conserva la huella de entrada y no acredita datos ausentes", async () => {
  const { execFileSync } = await import("node:child_process");
  const { createHash } = await import("node:crypto");
  const { mkdtemp, readFile, rm, writeFile } = await import("node:fs/promises");
  const { tmpdir } = await import("node:os");
  const { join } = await import("node:path");
  const { fileURLToPath } = await import("node:url");
  const carpeta = await mkdtemp(join(tmpdir(), "sircle-sc15-"));
  try {
    const serie = { observacionControlada: false, sesgoExplicativo: false, controlesObligatorios: false,
      referencia: [], comparacion: [] };
    const entrada = JSON.stringify({ reserva: { intencionesComunes: 4, integra: true, independiente: true,
      familiasIneditas: true, controlesCompletos: false }, p: serie, c: serie,
      resolucion: { memoriaMediaBytes: 1, p95ConfirmadoMs: 1, utilesPorMinuto: 0.1, llamadasPorUtil: 0.01 } });
    const archivo = join(carpeta, "entrada.json");
    const salida = join(carpeta, "salida");
    await writeFile(archivo, entrada);
    const ejecutar = () => execFileSync(process.execPath,
      [fileURLToPath(new URL("./comparar.ts", import.meta.url)), "--dictamen", archivo, "--salida", salida],
      { encoding: "utf8", stdio: "pipe" });
    ejecutar();
    const resultado = JSON.parse(await readFile(join(salida, "dictamen-sc15.json"), "utf8"));
    assert.equal(resultado.entrada_sha256, createHash("sha256").update(entrada).digest("hex"));
    assert.equal(resultado.decision.estado, "sin_demostrar");
    assert.equal(resultado.decision.p.estado, "sin_demostrar");
    assert.equal(resultado.decision.c.estado, "sin_demostrar");
    assert.throws(ejecutar);
  } finally {
    await rm(carpeta, { recursive: true, force: true });
  }
});

test("el ejecutor coteja L por brazo y mantiene la serie aunque C no sea apto", async () => {
  const fragmento = { origen: "turno-antiguo", version: "1", voz: "LR", fase: "inicio",
    polaridad: "negativa", momento: "anterior", proposito: "negación histórica" };
  const esperados = [{ id: "negacion", indispensable: true, alternativas: [fragmento] }];
  const brazo = (id: string, observados: typeof fragmento[]) => ({
    id, revision: "a".repeat(40), puerto: 18792, sesiones: {},
    contextoL: { esperados, observados, recortes: [] },
  });
  const entrada = {
    modalidad: "doble" as const,
    calendario: { serie: "L" as const, corteMs: 100, ofertas: [{
      referencia: "control", desdeMs: 0, hastaMs: 100, identidad: "estudiante",
      intento: "i", agente: "lr" as const, sesion: "sesion", revision: 1, accion: "lectura" as const,
    }] },
    reservaC: { intencionesComunes: [], controles: [], familiasExpuestas: [], huellasExpuestas: [] },
    brazos: [brazo("A", []), brazo("B", [fragmento])],
  };
  const visitas: string[] = [];
  const fuentes = {
    restaurar: async (b: { id: string }) => { visitas.push(b.id); },
    cliente: async () => {
      let reloj = 0;
      return {
        ahora: () => reloj,
        esperar: async (ms: number) => { reloj += ms; },
        solicitar: async () => ({
          estado: 200, cuerpo: { intento_id: "i", estudiante_id: "estudiante", revision: 1 },
        }),
      };
    },
  };
  const salida = await ejecutarComparacionFocal(entrada, fuentes);
  assert.deepEqual(visitas, ["A", "B"]);
  assert.equal(salida.reservaC?.apta, false);
  assert.deepEqual(salida.miembros.map(m => m.oraculoL?.estado), ["incumple", "cumple"]);
  assert.deepEqual(salida.miembros[0].oraculoL?.ausentes, ["negacion"]);
  assert.ok(salida.miembros.every(m => m.resultado.lecturas.propias === 1));
  await assert.rejects(ejecutarComparacionFocal({
    ...entrada, calendario: { ...entrada.calendario, serie: "M" },
  }, fuentes), /serie L/);
});
