import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import type { EventoComparativo, PruebaConciliacion } from "./perfiles.ts";

type PoliticaVisibilidad = { actividad: string; entrega: string; t0: number; hasta: number };
type RespuestaVisibilidad = { estado: number; cuerpo: unknown };
type FuenteVisibilidad = {
  ahora(): number;
  esperar(ms: number): Promise<void>;
  consultar(ruta: string): Promise<RespuestaVisibilidad>;
  commitMs?(entrega: string): number | null;
};
type DictamenVisibilidad = "cumple" | "tardia" | "incumple" | "sin_demostrar";
type EstadoRonda = "positivo" | "negativo" | "error_servicio" | "sesion_invalida" | "error_observador";

function objeto(dato: unknown): Record<string, unknown> {
  return dato !== null && typeof dato === "object" && !Array.isArray(dato)
    ? dato as Record<string, unknown> : {};
}

function borradorIntegro(cuerpo: unknown, evaluacion: string, entrega: string): boolean {
  const detalle = objeto(cuerpo);
  const borrador = objeto(detalle.borrador);
  const revision = objeto(detalle.revision_actual);
  const puntaje = objeto(revision.puntaje);
  if (detalle.evaluacion_id !== evaluacion || detalle.entrega_id !== entrega ||
      borrador.entrega_id !== entrega || revision.revision !== 1 || revision.anterior !== null ||
      typeof detalle.rubrica_sha256 !== "string" || detalle.rubrica_sha256 !== borrador.rubrica_sha256 ||
      !Array.isArray(borrador.observaciones) || !Array.isArray(puntaje.criterios) ||
      borrador.observaciones.length === 0 || borrador.observaciones.length !== puntaje.criterios.length) return false;
  const ids = borrador.observaciones.map(e => objeto(e).criterio_id);
  const creditos = new Set(puntaje.criterios.map(e => objeto(e).criterio_id));
  return ids.every(e => typeof e === "string" && creditos.has(e)) && new Set(ids).size === ids.length;
}

function clasificarHttp(estado: number): EstadoRonda {
  return estado === 401 || estado === 403 ? "sesion_invalida" : "error_servicio";
}

export async function observarVisibilidad(politica: PoliticaVisibilidad, fuente: FuenteVisibilidad) {
  const omitidas: number[] = [];
  const rondas: { programada: number; inicio: number; fin: number; estado: EstadoRonda; lista: number | null; detalle: number | null }[] = [];
  const limite = 240_000;
  const rutaLista = "/api/actividades/" + encodeURIComponent(politica.actividad) + "/entregas";
  let ultimoNegativoMs: number | null = null;
  let medicionInvalida = false;
  let deteccionMs: number | null = null;
  let cubrioLimite = false;
  for (let desplazamiento = 1000; politica.t0 + desplazamiento <= politica.hasta; desplazamiento += 1000) {
    const instante = politica.t0 + desplazamiento;
    const previo = rondas.at(-1);
    if (previo && previo.fin > desplazamiento) {
      omitidas.push(desplazamiento);
      continue;
    }
    const espera = instante - fuente.ahora();
    if (espera > 0) await fuente.esperar(espera);
    if (fuente.ahora() > politica.hasta) break;
    const inicio = fuente.ahora() - politica.t0;
    let estado: EstadoRonda = "negativo";
    let lista: number | null = null;
    let detalle: number | null = null;
    try {
      const entregas = await fuente.consultar(rutaLista);
      lista = entregas.estado;
      if (lista !== 200) {
        estado = clasificarHttp(lista);
      } else if (!Array.isArray(entregas.cuerpo)) {
        estado = "error_observador";
      } else {
        const coincidencias = entregas.cuerpo.map(objeto).filter(e => e.entrega_id === politica.entrega);
        if (coincidencias.length > 1) estado = "error_observador";
        const evaluacion = coincidencias[0]?.evaluacion_id;
        if (estado === "negativo" && typeof evaluacion === "string" && evaluacion.length > 0) {
          const res = await fuente.consultar("/api/evaluaciones/" + encodeURIComponent(evaluacion));
          detalle = res.estado;
          if (detalle !== 200) estado = clasificarHttp(detalle);
          else if (borradorIntegro(res.cuerpo, evaluacion, politica.entrega)) estado = "positivo";
        }
      }
    } catch {
      estado = "error_observador";
    }
    const fin = fuente.ahora() - politica.t0;
    rondas.push({ programada: desplazamiento, inicio, fin, estado, lista, detalle });
    if (estado === "sesion_invalida") {
      medicionInvalida = true;
      break;
    }
    if (estado === "error_observador" && inicio <= limite) medicionInvalida = true;
    if (estado === "negativo") ultimoNegativoMs = fin;
    if (desplazamiento >= limite && estado !== "positivo" && estado !== "error_observador") cubrioLimite = true;
    if (estado === "positivo") {
      deteccionMs = fin;
      break;
    }
  }
  let dictamen: DictamenVisibilidad = "sin_demostrar";
  if (deteccionMs !== null && deteccionMs <= limite) dictamen = "cumple";
  else if (deteccionMs !== null && !medicionInvalida) dictamen = "tardia";
  else if (cubrioLimite && !medicionInvalida) dictamen = "incumple";
  return { deteccionMs, ultimoNegativoMs, commitMs: fuente.commitMs?.(politica.entrega) ?? null,
    omitidas, rondas, dictamen };
}

// La misma frontera HTTP sirve para el docente de ensayo de A y B.
export function consultaDocente(puerto: number, cookie: string,
  solicitar: typeof fetch = fetch,
): FuenteVisibilidad["consultar"] {
  if (!Number.isSafeInteger(puerto) || puerto < 1024 || puerto > 65535 ||
      !/^sircle_sesion=[A-Za-z0-9_-]+$/.test(cookie)) throw new Error("Sesión docente de ensayo inválida");
  return async ruta => {
    if (!/^\/api\/(actividades\/[^/?#]+\/entregas|evaluaciones\/[^/?#]+)$/.test(ruta)) {
      throw new Error("Ruta de observación docente inválida");
    }
    const res = await solicitar(`http://127.0.0.1:${puerto}${ruta}`, {
      headers: { cookie, "cache-control": "no-cache", accept: "application/json" },
      cache: "no-store",
      redirect: "error",
      signal: AbortSignal.timeout(5000),
    });
    return { estado: res.status, cuerpo: res.ok ? await res.json() : null };
  };
}

type OfertaFocal = {
  referencia: string;
  identidad: string;
  intento: string;
  agente: "lr" | "nannu" | "dan_sparks" | "evaluador";
  sesion: string;
  revision: number;
  accion: "entrevista" | "entrega" | "lectura";
  desdeMs: number;
  hastaMs: number;
  clave?: string;
  texto?: string;
  autorizaReintento?: boolean;
  rutaEsperada?: "rapida" | "contextual";
  esperado?: { hablante: string; tipo_respuesta: string; respuesta: string };
};
type Calendario = { serie: "L" | "S" | "M" | "P"; corteMs: number; ofertas: OfertaFocal[] };
type EntradaP = Omit<OfertaFocal,"referencia"|"clave"|"desdeMs"|"hastaMs"|"accion"|"autorizaReintento">;
type PerfilP = { agente: Exclude<OfertaFocal["agente"],"evaluador">; rapidas: EntradaP[]; contextuales: EntradaP[] };

export function calendarioPrimarioP(semilla:number,perfiles:readonly PerfilP[]): Calendario {
  const orden = ["lr","dan_sparks","nannu"] as const;
  if (!Number.isInteger(semilla) || semilla<1 || semilla>6 || perfiles.length!==orden.length) {
    throw new Error("P requiere una semilla 01–06 y los tres actores");
  }
  const insumos = orden.map(agente => {
    const perfil=perfiles.find(p=>p.agente===agente);
    if (!perfil || perfil.rapidas.length!==24 || perfil.contextuales.length!==12) {
      throw new Error("P requiere 24 rápidas y 12 contextuales autorizadas por actor");
    }
    const entradas=[...perfil.rapidas,...perfil.contextuales];
    if (entradas.some(o=>o.agente!==agente || o.identidad!==entradas[0].identidad || !o.esperado)) {
      throw new Error("Cada perfil P debe ofrecer un único estudiante por actor con oráculo para cada consulta");
    }
    return perfil;
  });
  if (new Set(insumos.map(p=>p.rapidas[0].identidad)).size!==3) throw new Error("P requiere tres identidades distintas");
  const indices=insumos.map(()=>({rapidas:0,contextuales:0}));
  const ofertas:OfertaFocal[]=[];
  for (let rafaga=0; rafaga<36; rafaga++) {
    const contextual=(rafaga+semilla-1)%insumos.length;
    for (const [i,perfil] of insumos.entries()) {
      const clase=i===contextual ? "contextuales" : "rapidas";
      const fase=`p-${String(semilla).padStart(2,"0")}-${String(rafaga+1).padStart(2,"0")}-${perfil.agente}`;
      const desdeMs=rafaga*25000;
      ofertas.push({...perfil[clase][indices[i][clase]++],referencia:fase,clave:fase,
        rutaEsperada:clase==="rapidas" ? "rapida" : "contextual",
        accion:"entrevista",desdeMs,hastaMs:desdeMs+40000});
    }
  }
  const calendario:Calendario={serie:"P",corteMs:915000,ofertas};
  validarCalendario(calendario);
  return calendario;
}
type PeticionFocal = {
  metodo: "GET" | "POST";
  ruta: string;
  cabeceras: Record<string, string>;
  cuerpo?: unknown;
};
type ClienteFocal = {
  ahora(): number;
  esperar(ms: number): Promise<void>;
  solicitar(sesion: string, peticion: PeticionFocal): Promise<{ estado: number | null; cuerpo: unknown; esperaMs?: number }>;
  recuperacionVerificada?(sesion: string, motivo: string): Promise<boolean>;
  pruebaConciliacion?(sesion: string, respuesta: { estado: number | null; cuerpo: unknown }): PruebaConciliacion | null;
  telemetria?(): Promise<{
    eventos: EventoComparativo[];
    cobertura: { admision: boolean; cola: boolean; llamada: boolean; acuse: boolean };
  }>;
};

function validarCalendario(calendario: Calendario) {
  if (!["L", "S", "M", "P"].includes(calendario.serie) || !Number.isSafeInteger(calendario.corteMs) ||
    calendario.corteMs <= 0 || !Array.isArray(calendario.ofertas) || calendario.ofertas.length === 0) {
    throw new Error("Calendario focal no válido");
  }
  const ids = new Set<string>();
  const claves = new Set<string>();
  if (calendario.serie === "S" && calendario.ofertas.filter(o => o.autorizaReintento).length > 1) {
    throw new Error("S admite una única oferta con reintento expreso");
  }
  if (calendario.serie==="P") {
    if (calendario.corteMs!==915000 || calendario.ofertas.length!==108) throw new Error("P requiere 108 ofertas y su drenaje");
    for (let ronda=0; ronda<36; ronda++) {
      const rafaga=calendario.ofertas.filter(o=>o.desdeMs===ronda*25000);
      if (rafaga.length!==3 || new Set(rafaga.map(o=>o.agente)).size!==3 || rafaga.some(o=>o.agente==="evaluador"
        || o.accion!=="entrevista" || !o.esperado || o.autorizaReintento || o.hastaMs-o.desdeMs!==40000)
        || rafaga.filter(o=>o.rutaEsperada==="contextual").length!==1 || rafaga.filter(o=>o.rutaEsperada==="rapida").length!==2) {
        throw new Error("Ráfaga P fuera de calendario, mezcla u oráculo");
      }
    }
    for (const agente of ["lr","dan_sparks","nannu"]) {
      const ofertas=calendario.ofertas.filter(o=>o.agente===agente);
      if (ofertas.filter(o=>o.rutaEsperada==="contextual").length!==12
        || new Set(ofertas.map(o=>o.identidad)).size!==1) throw new Error("La rotación de P debe ser equivalente por actor");
    }
    if (new Set(calendario.ofertas.map(o=>o.identidad)).size!==3) throw new Error("P exige titulares distintos");
  }
  for (const o of calendario.ofertas) {
    if (!o.referencia || ids.has(o.referencia) || !o.sesion || !o.intento ||
      !["entrevista", "entrega", "lectura"].includes(o.accion) ||
      !Number.isSafeInteger(o.desdeMs) || !Number.isSafeInteger(o.hastaMs) ||
      o.desdeMs < 0 || o.desdeMs >= o.hastaMs || o.hastaMs > calendario.corteMs ||
      (o.accion === "entrevista" && !o.texto?.trim())) throw new Error("Oferta focal inválida o duplicada");
    ids.add(o.referencia);
    if (o.accion === "lectura") continue;
    const ambito = JSON.stringify([o.identidad, o.intento, o.clave]);
    if (!o.clave || claves.has(ambito)) throw new Error("Falta una clave escrita o está duplicada");
    claves.add(ambito);
  }
}

export async function ejecutarCalendarioFocal(calendario: Calendario, cliente: ClienteFocal) {
  validarCalendario(calendario);
  const { ejecutarOfertaComparativa, resumirEntrevistas, resumirEventosComparativos } = await import("./perfiles.ts");
  const t0 = cliente.ahora();
  const corte = t0 + calendario.corteMs;
  const resultados = await Promise.all(calendario.ofertas.map(async o => {
    const programada = t0 + o.desdeMs;
    const hasta = t0 + o.hastaMs;
    const pausa = programada - cliente.ahora();
    if (pausa > 0) await cliente.esperar(pausa);
    const inicio = cliente.ahora();
    const base = { referencia: o.referencia, identidad: o.identidad, intento: o.intento,
      agente: o.agente, accion: o.accion, programada };
    if (inicio >= hasta) return { ...base, inicio: null, terminal: null, confirmado: null, acuse: null,
      util: o.esperado ? false : null, envios: [] };
    const ruta = "/api/intentos/" + encodeURIComponent(o.intento);
    const solicitar = (p: PeticionFocal) => cliente.solicitar(o.sesion, p);
    if (o.accion === "entrevista") {
      const res = await ejecutarOfertaComparativa({ ruta: ruta + "/turnos", intento: o.intento,
        clave: o.clave!, texto: o.texto!, revision: o.revision, hasta, autorizaReintento: o.autorizaReintento }, {
        ahora: () => cliente.ahora(), esperar: ms => cliente.esperar(ms), solicitar,
        recuperacionVerificada: motivo => cliente.recuperacionVerificada?.(o.sesion, motivo) ?? Promise.resolve(false),
        pruebaConciliacion: respuesta => cliente.pruebaConciliacion?.(o.sesion, respuesta) ?? null,
      });
      const ultimo = res.envios.at(-1);
      const acuse = objeto(res.acuse);
      const util = o.esperado ? Boolean(ultimo && ultimo.recibido <= hasta &&
        Object.entries(o.esperado).every(([campo, valor]) => acuse[campo] === valor)) : null;
      return { ...base, inicio,
        terminal: ultimo && res.estado !== null && res.estado !== 202 &&
          (![200, 201].includes(res.estado) || res.acuse !== null) ? ultimo.recibido : null,
        confirmado: res.acuse && ultimo ? ultimo.recibido : null,
        acuse: res.acuse?.operacion_id ?? null, util, envios: res.envios };
    }
    const metodo = o.accion === "lectura" ? "GET" as const : "POST" as const;
    let respuesta: { estado: number | null; cuerpo: unknown };
    try {
      respuesta = await solicitar(o.accion === "lectura"
        ? { metodo, ruta, cabeceras: {} }
        : { metodo, ruta: ruta + "/entrega", cabeceras: { "Idempotency-Key": o.clave! },
          cuerpo: { revision_esperada: o.revision } });
    } catch {
      respuesta = { estado: null, cuerpo: null };
    }
    const terminal = cliente.ahora();
    const cuerpo = objeto(respuesta.cuerpo);
    const acuse = o.accion === "entrega" && [200, 201].includes(respuesta.estado ?? 0) &&
      cuerpo.intento_id === o.intento && typeof cuerpo.entrega_id === "string" ? cuerpo.entrega_id : null;
    return { ...base, inicio, terminal: respuesta.estado === null ? null : terminal,
      confirmado: acuse === null ? null : terminal, acuse, util: null,
      envios: [{ metodo, estado: respuesta.estado, enviado: inicio, recibido: terminal }] };
  }));
  const entrevistas = resultados.filter(r => r.accion === "entrevista");
  const resumen = resumirEntrevistas(entrevistas.map(r => ({
    id: r.referencia, llegada: r.inicio ?? r.programada,
    terminal: r.terminal !== null && r.terminal <= corte ? r.terminal : null,
    acuse: r.confirmado !== null && r.confirmado <= corte ? r.confirmado : null,
    durable: r.confirmado !== null && r.confirmado <= corte,
  })), entrevistas.flatMap(r => r.envios.map(e => ({ operacion: r.referencia, metodo: e.metodo, estado: e.estado,
    duracion: e.estado === null ? null : e.recibido - e.enviado }))), corte);
  const activas = resultados.filter(r => r.inicio !== null);
  const requiereConfirmacion = resultados.filter(r => r.accion !== "lectura");
  const confirmaciones = requiereConfirmacion.filter(r => r.confirmado !== null && r.confirmado <= corte);
  const etiquetadas = entrevistas.filter(r => r.util !== null);
  const utiles = etiquetadas.filter(r => r.util === true).length;
  const telemetria = await cliente.telemetria?.();
  const cobertura = telemetria?.cobertura ?? { admision: false, cola: false, llamada: false, acuse: false };
  const eventos = resumirEventosComparativos(resultados.map(r => r.referencia), telemetria?.eventos ?? [], cobertura);
  const idsEntrevistas = new Set(entrevistas.map(r => r.referencia));
  const llamadasEntrevista = resumirEventosComparativos([...idsEntrevistas],
    (telemetria?.eventos ?? []).filter(e => idsEntrevistas.has(e.operacion)), cobertura).llamadas;
  return { serie: calendario.serie, t0, corte, resultados, resumen, eventos,
    ...(calendario.serie==="P" ? { finOferta:t0+900000,utilesPorMinuto:etiquetadas.length ? utiles/15 : null } : {}),
    calidad: { etiquetadas: etiquetadas.length, utiles: etiquetadas.length ? utiles : null,
      llamadasPorUtil: llamadasEntrevista !== null && utiles > 0 ? llamadasEntrevista / utiles : null },
    confirmacion: { numerador: confirmaciones.length, denominador: requiereConfirmacion.length,
      porClase: Object.fromEntries(["entrevista", "entrega"].map(clase => [clase, {
        numerador: confirmaciones.filter(r => r.accion === clase).length,
        denominador: requiereConfirmacion.filter(r => r.accion === clase).length,
      }])) },
    identidades: new Set(calendario.ofertas.map(r => r.identidad)).size,
    estudiantesActivos: new Set(activas.map(r => r.identidad)).size,
    sesiones: new Set(calendario.ofertas.map(r => r.sesion)).size };
}

type ManifiestoFocal = {
  modalidad: "doble";
  calendario: Calendario;
  brazos: {
    id: string;
    revision: string;
    puerto: number;
    sesiones: Record<string, string>;
    docente?: string;
    observaciones?: (PoliticaVisibilidad & { commitMs?: number })[];
  }[];
};

export async function ejecutarComparacionFocal(manifiesto: ManifiestoFocal, fuentes: {
  cliente(brazo: ManifiestoFocal["brazos"][number]): Promise<ClienteFocal>;
  restaurar(brazo: ManifiestoFocal["brazos"][number]): Promise<void>;
  docente?(brazo: ManifiestoFocal["brazos"][number]): FuenteVisibilidad;
}) {
  validarCalendario(manifiesto.calendario);
  if (manifiesto.modalidad !== "doble") throw new Error("El ejecutor inicial solo admite dobles autorizados");
  if (manifiesto.brazos.length !== 2 || new Set(manifiesto.brazos.map(b => b.id)).size !== 2) {
    throw new Error("Se requieren dos miembros distintos");
  }
  const miembros = [];
  for (const brazo of manifiesto.brazos) {
    if (!/^[a-f0-9]{40}$/.test(brazo.revision) ||
      !Number.isSafeInteger(brazo.puerto) || brazo.puerto < 1024 || brazo.puerto > 65535) {
      throw new Error("Revisión o puerto del brazo no válido");
    }
    await fuentes.restaurar(brazo);
    const control = await fuentes.cliente(brazo);
    const docente = fuentes.docente?.(brazo);
    const observaciones = brazo.observaciones ?? [];
    if (observaciones.length && !docente) throw new Error("Falta el observador docente del brazo");
    const [resultado, visibilidad] = await Promise.all([
      ejecutarCalendarioFocal(manifiesto.calendario, control),
      docente ? Promise.all(observaciones.map(o => observarVisibilidad(o, {
        ...docente, commitMs: id => docente.commitMs?.(id) ?? o.commitMs ?? null,
      }))) : [],
    ]);
    miembros.push({ id: brazo.id, revision: brazo.revision, resultado, visibilidad });
  }
  const [a, b] = miembros;
  const { variacion } = await import("./perfiles.ts");
  const a95 = a.resultado.resumen.confirmadas.p95;
  const b95 = b.resultado.resumen.confirmadas.p95;
  const p95 = a95[0] === a95[1] && b95[0] === b95[1] ? variacion(a95[1], b95[1]) : variacion(null, null);
  return { modalidad: "doble" as const, miembros, diferencias: {
    p95Confirmadas: p95,
    turnosUtiles: variacion(a.resultado.calidad.utiles, b.resultado.calidad.utiles),
    llamadasPorUtil: variacion(a.resultado.calidad.llamadasPorUtil, b.resultado.calidad.llamadasPorUtil),
  } };
}

export function bandaPorPares(pares: readonly { a: number | null; b: number | null }[], resolucion: number) {
  if (pares.length === 0 || !Number.isFinite(resolucion) || resolucion < 0 ||
    pares.some(({ a, b }) => a === null || b === null || !Number.isFinite(a) || !Number.isFinite(b))) return null;
  const diferencias = pares.map(({ a, b }) => b! - a!).sort((a, b) => a - b);
  const cuantil = (p: number) => diferencias[Math.ceil(p * diferencias.length) - 1];
  const centro = Math.floor(diferencias.length / 2);
  const mediana = diferencias.length % 2 ? diferencias[centro] : (diferencias[centro - 1] + diferencias[centro]) / 2;
  return {
    mediana,
    rango: [diferencias[0], diferencias.at(-1)],
    rangoIntercuartil: [cuantil(0.25), cuantil(0.75)],
    banda: diferencias.reduce((maximo, d) => Math.max(maximo, Math.abs(d)), resolucion),
  };
}

async function ejecutarCli(argv: string[]) {
  const { readFile, mkdir, writeFile, realpath } = await import("node:fs/promises");
  const { join } = await import("node:path");
  const { setTimeout: dormir } = await import("node:timers/promises");
  const { randomUUID, createHash } = await import("node:crypto");
  const { parseArgs } = await import("node:util");
  const { DatabaseSync } = await import("node:sqlite");
  const { values } = parseArgs({ args: argv, options: {
    manifiesto: { type: "string" }, salida: { type: "string" },
  } });
  if (!values.manifiesto || !values.salida) throw new Error("Indicar --manifiesto y --salida nuevos de ensayo");
  const manifestado = await readFile(values.manifiesto, "utf8");
  const manifesto = JSON.parse(manifestado) as ManifiestoFocal & {
    brazos: (ManifiestoFocal["brazos"][number] & { base: string; sha256Base: string })[];
  };
  await mkdir(values.salida, { mode: 0o700 });
  const bases = new Set<string>();
  const comparacion = await ejecutarComparacionFocal(manifesto, {
    // El servidor doble ya trabaja sobre una restauración independiente. Comprobarla
    // antes de enviar ofertas, sin reemplazar una base SQLite abierta por el servidor.
    restaurar: async b => {
      const detalle = manifesto.brazos.find(brazo => brazo.id === b.id);
      if (!detalle || !/^[a-f0-9]{64}$/.test(detalle.sha256Base)) throw new Error("Falta la huella de la base restaurada");
      const ruta = await realpath(detalle.base);
      if (bases.has(ruta)) throw new Error("Los brazos comparten base");
      bases.add(ruta);
      const huella = createHash("sha256").update(await readFile(ruta)).digest("hex");
      if (huella !== detalle.sha256Base) throw new Error("La base no corresponde a la restauración fijada");
      const db = new DatabaseSync(ruta, { readOnly: true });
      try {
        if (db.prepare("PRAGMA quick_check").get()?.quick_check !== "ok") throw new Error("La copia restaurada no es íntegra");
      } finally {
        db.close();
      }
    },
    docente: b => ({
      ahora: () => performance.now(),
      esperar: async ms => { await dormir(ms); },
      consultar: (b.observaciones?.length && b.docente) ? consultaDocente(b.puerto, b.docente)
        : async () => { throw new Error("Falta la sesión docente del brazo"); },
    }),
    cliente: async b => {
      const origen = "http://127.0.0.1:" + b.puerto;
      const prueba = await fetch(origen + "/api/estado", {
        cache: "no-store", redirect: "error", signal: AbortSignal.timeout(5000),
      });
      if (!prueba.ok || prueba.headers.get("x-sircle-doble") !== "1") {
        throw new Error("El servidor no se identifica como doble de ensayo");
      }
      return {
        ahora: () => performance.now(),
        esperar: async ms => { await dormir(ms); },
        solicitar: async (sesion, p) => {
          if (!p.ruta.startsWith("/api/") || !Object.hasOwn(b.sesiones, sesion)) throw new Error("Ruta o sesión de ensayo inválida");
          const respuesta = await fetch(origen + p.ruta, {
            method: p.metodo,
            headers: { ...p.cabeceras, cookie: b.sesiones[sesion], "cache-control": "no-cache",
              "content-type": "application/json", "x-sircle-muestra": randomUUID().replaceAll("-", "") },
            body: p.cuerpo === undefined ? undefined : JSON.stringify(p.cuerpo),
            redirect: "error",
            cache: "no-store",
            signal: AbortSignal.timeout(45_000),
          });
          const segundos = respuesta.headers.get("retry-after");
          const cuerpo = await respuesta.json().catch(() => null);
          return { estado: respuesta.status, cuerpo,
            esperaMs: segundos !== null && /^\d+$/.test(segundos) ? Number(segundos) * 1000 : undefined };
        },
      };
    },
  });
  await writeFile(join(values.salida, "comparacion.json"), JSON.stringify(comparacion, null, 2) + "\n",
    { flag: "wx", mode: 0o600 });
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  ejecutarCli(process.argv.slice(2)).catch(error => {
    console.error(error instanceof Error ? error.message : "No se completó el ensayo focal");
    process.exitCode = 1;
  });
}

// Convertir un corte previamente fijado en una copia de ensayo antes de servirlo.
export async function restaurarBaseFocal(origen: string, destino: string, sha256: string) {
  const { DatabaseSync } = await import("node:sqlite");
  const { createHash } = await import("node:crypto");
  const { readFile, open } = await import("node:fs/promises");
  if (!/^[a-f0-9]{64}$/.test(sha256)) throw new Error("Huella de referencia inválida");
  const actual = createHash("sha256").update(await readFile(origen)).digest("hex");
  if (actual !== sha256) throw new Error("Huella de referencia no coincide");
  const reservado = await open(destino, "wx", 0o600);
  await reservado.close();
  const db = new DatabaseSync(origen, { readOnly: true });
  try {
    db.prepare("VACUUM INTO ?").run(destino);
  } finally {
    db.close();
  }
  const copia = new DatabaseSync(destino, { readOnly: true });
  try {
    if (copia.prepare("PRAGMA quick_check").get()?.quick_check !== "ok" ||
      copia.prepare("PRAGMA foreign_key_check").all().length !== 0) throw new Error("Copia de ensayo incompatible");
  } finally {
    copia.close();
  }
  return createHash("sha256").update(await readFile(destino)).digest("hex");
}
