import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import type { EventoComparativo, PruebaConciliacion } from "./perfiles.ts";
import { cotejarContextoL, verificarReservaC } from "./oraculos.ts";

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

export type OfertaFocal = {
  referencia: string;
  identidad: string;
  intento: string;
  agente: "lr" | "nannu" | "dan_sparks" | "evaluador";
  sesion: string;
  revision: number;
  accion: "entrevista" | "entrega" | "lectura" | "medicion";
  desdeMs: number;
  hastaMs: number;
  clave?: string;
  texto?: string;
  autorizaReintento?: boolean;
  rutaEsperada?: "rapida" | "contextual";
  toma?: { instrumento: string; accion: string; ciclos?: number };
  esperado?: { hablante: string; tipo_respuesta: string; respuesta: string };
};
export type Calendario = { serie: "L" | "S" | "M" | "P" | "F" | "R" | "X" | "U" | "D"; corteMs: number; ofertas: OfertaFocal[] };
type EntradaP = Omit<OfertaFocal,"referencia"|"clave"|"desdeMs"|"hastaMs"|"accion"|"autorizaReintento">;
type PerfilP = { agente: Exclude<OfertaFocal["agente"],"evaluador">; rapidas: EntradaP[]; contextuales: EntradaP[] };
type EntradaM = Omit<OfertaFocal,"referencia"|"clave"|"desdeMs"|"hastaMs"|"accion"|"autorizaReintento"|"rutaEsperada">;
type VentanaM = {
  actores: { agente: "lr" | "dan_sparks"; rapidas: EntradaM[]; contextuales: EntradaM[] }[];
  entrega: EntradaM;
};
type PapelF = "lr1" | "lr2" | "dan1" | "dan2" | "nannu";
type CicloF = { actores: (EntradaM & { papel: PapelF; rutaEsperada?: "rapida" | "contextual" })[] };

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

export function calendarioConvivenciaM(ventanas: readonly VentanaM[], escalaTemporal = 1): Calendario {
  if (!Number.isFinite(escalaTemporal) || escalaTemporal < 0.01 || escalaTemporal > 1) {
    throw new Error("La escala temporal de M debe estar entre 0,01 y uno");
  }
  if (ventanas.length !== 3) throw new Error("M requiere tres ventanas de cinco minutos");
  const escalar = (ms: number) => Math.round(ms * escalaTemporal);
  const participantes = new Map<string, { identidad: string; intento: string; sesion: string }>();
  const entregas = new Set<string>();
  const ofertas: OfertaFocal[] = [];
  for (const [indice, ventana] of ventanas.entries()) {
    if (ventana.actores.length !== 2) throw new Error("M requiere un actor LR y uno Dan");
    for (const agente of ["lr", "dan_sparks"] as const) {
      const actor = ventana.actores.find(a => a.agente === agente);
      if (!actor || actor.rapidas.length !== 10 || actor.contextuales.length !== 2) {
        throw new Error("Cada ventana M requiere diez rápidas y dos contextuales por actor");
      }
      const entradas = [...actor.rapidas, ...actor.contextuales];
      const primera = entradas[0];
      if (entradas.some(e => e.agente !== agente || e.identidad !== primera.identidad ||
        e.intento !== primera.intento || e.sesion !== primera.sesion || !e.esperado)) {
        throw new Error("Cada actor M requiere un intento propio y oráculos para todas las preguntas");
      }
      const anterior = participantes.get(agente);
      if (anterior && (anterior.identidad !== primera.identidad || anterior.intento !== primera.intento ||
        anterior.sesion !== primera.sesion)) throw new Error("Las entrevistas M deben conservar a sus titulares");
      participantes.set(agente, primera);
      for (const [n, entrada] of actor.rapidas.entries()) {
        const referencia = `m-${indice + 1}-${agente}-rapida-${n + 1}`;
        const desdeMs = escalar(indice * 300000 + n * 30000);
        ofertas.push({ ...entrada, referencia, clave: referencia, accion: "entrevista", rutaEsperada: "rapida",
          desdeMs, hastaMs: desdeMs + escalar(40000) });
      }
      for (const [n, entrada] of actor.contextuales.entries()) {
        const referencia = `m-${indice + 1}-${agente}-contextual-${n + 1}`;
        const desdeMs = escalar(indice * 300000 + [5000, 225000][n]);
        ofertas.push({ ...entrada, referencia, clave: referencia, accion: "entrevista", rutaEsperada: "contextual",
          desdeMs, hastaMs: desdeMs + escalar(40000) });
      }
    }
    const entrega = ventana.entrega;
    if (entrega.agente !== "lr" || entregas.has(entrega.intento)) {
      throw new Error("Cada ventana M requiere una entrega LR independiente");
    }
    entregas.add(entrega.intento);
    const { texto: _texto, esperado: _esperado, ...datos } = entrega;
    const referencia = `m-${indice + 1}-entrega`;
    const desdeMs = escalar(indice * 300000 + 45000);
    ofertas.push({ ...datos, referencia, clave: referencia, accion: "entrega", desdeMs,
      hastaMs: desdeMs + escalar(240000) });
  }
  const intentos = [...participantes.values()].map(p => p.intento);
  if (new Set([...participantes.values()].map(p => p.identidad)).size !== 2 ||
    new Set(intentos).size !== 2 || intentos.some(id => entregas.has(id))) {
    throw new Error("M requiere titulares distintos y cada entrega debe usar un intento independiente");
  }
  ofertas.sort((a, b) => a.desdeMs - b.desdeMs);
  const calendario: Calendario = { serie: "M", corteMs: escalar(940000), ofertas };
  validarCalendario(calendario);
  return calendario;
}

export function calendarioPilotoF(modalidad: "rafaga" | "programada", ciclos: readonly CicloF[]): Calendario {
  if (!["rafaga", "programada"].includes(modalidad) || ciclos.length !== 3) {
    throw new Error("F requiere una modalidad válida y tres ciclos");
  }
  const papeles = ["lr1", "lr2", "dan1", "dan2", "nannu"] as const;
  const identidades = new Map<PapelF, { identidad: string; sesion: string }>();
  const intentos = new Set<string>();
  const ofertas: OfertaFocal[] = [];
  for (const [ciclo, datos] of ciclos.entries()) {
    if (datos.actores.length !== 5 || new Set(datos.actores.map(a => a.papel)).size !== 5) {
      throw new Error("Cada ciclo F requiere cinco papeles distintos");
    }
    for (const [i, papel] of papeles.entries()) {
      const actor = datos.actores.find(a => a.papel === papel);
      const agente = i < 2 ? "lr" : i < 4 ? "dan_sparks" : "nannu";
      if (!actor || actor.agente !== agente || !actor.identidad || !actor.sesion || !actor.intento) {
        throw new Error("Los actores F deben conservar su paciente, sesión y titular");
      }
      const anterior = identidades.get(papel);
      if (anterior && (anterior.identidad !== actor.identidad || anterior.sesion !== actor.sesion)) {
        throw new Error("Un papel F no puede cambiar de titular o sesión");
      }
      identidades.set(papel, actor);
      if (intentos.has(actor.intento)) throw new Error("Cada oferta F requiere un intento independiente");
      intentos.add(actor.intento);
      const primero = ciclo % 2 === 0;
      const accion = i === 0 ? primero ? "entrega" : "entrevista"
        : i === 1 ? primero ? "entrevista" : "entrega"
        : i === 2 ? primero ? "lectura" : "entrevista"
        : i === 3 ? primero ? "entrevista" : "lectura" : "entrevista";
      if (accion === "entrevista" && (!actor.texto?.trim() || !actor.esperado || !actor.rutaEsperada)) {
        throw new Error("Cada entrevista F requiere pregunta, ruta y oráculo fijados");
      }
      if (papel === "nannu" && actor.rutaEsperada !== "contextual") {
        throw new Error("Nannu debe retomar un antecedente contextual en F");
      }
      const { papel: _papel, texto, esperado, rutaEsperada, ...entrada } = actor;
      const referencia = `f-${modalidad}-${ciclo + 1}-${papel}`;
      const desdeMs = ciclo * 300000 + (modalidad === "programada" ? i * 15000 : 0);
      ofertas.push({ ...entrada, ...(accion === "entrevista" ? { texto, esperado, rutaEsperada } : {}),
        referencia, clave: accion === "lectura" ? undefined : referencia, accion,
        desdeMs, hastaMs: desdeMs + (accion === "entrega" ? 240000 : 40000) });
    }
  }
  if (new Set([...identidades.values()].map(i => i.identidad)).size !== 5) {
    throw new Error("F requiere cinco titulares distintos");
  }
  const calendario: Calendario = { serie: "F", corteMs: 900000, ofertas };
  validarCalendario(calendario);
  return calendario;
}
type PeticionFocal = {
  metodo: "GET" | "POST";
  ruta: string;
  cabeceras: Record<string, string>;
  cuerpo?: unknown;
};
export type ClienteFocal = {
  ahora(): number;
  esperar(ms: number): Promise<void>;
  solicitar(sesion: string, peticion: PeticionFocal): Promise<{ estado: number | null; cuerpo: unknown; esperaMs?: number }>;
  recuperacionVerificada?(sesion: string, motivo: string): Promise<boolean>;
  pruebaConciliacion?(sesion: string, respuesta: { estado: number | null; cuerpo: unknown }): PruebaConciliacion | null;
  autorizarReintento?(referencia: string, estadoAnterior: number | null): Promise<boolean>;
  telemetria?(): Promise<{
    eventos: EventoComparativo[];
    cobertura: { admision: boolean; cola: boolean; llamada: boolean; acuse: boolean };
  }>;
};

function validarCalendario(calendario: Calendario) {
  if (!["L", "S", "M", "P", "F", "R", "X", "U", "D"].includes(calendario.serie) || !Number.isSafeInteger(calendario.corteMs) ||
    calendario.corteMs <= 0 || !Array.isArray(calendario.ofertas) || calendario.ofertas.length === 0) {
    throw new Error("Calendario focal no válido");
  }
  const ids = new Set<string>();
  const claves = new Set<string>();
  const revisionesIniciales = new Map<string, number>();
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
    if (!o.referencia || ids.has(o.referencia) || !o.sesion || !o.intento || !o.identidad ||
      !["entrevista", "entrega", "lectura", "medicion"].includes(o.accion) ||
      !Number.isSafeInteger(o.revision) || o.revision < 0 ||
      !Number.isSafeInteger(o.desdeMs) || !Number.isSafeInteger(o.hastaMs) ||
      o.desdeMs < 0 || o.desdeMs >= o.hastaMs || o.hastaMs > calendario.corteMs ||
      (o.accion === "entrevista" && !o.texto?.trim()) ||
      (o.accion === "medicion" && (!o.toma?.instrumento || !o.toma.accion))) throw new Error("Oferta focal inválida o duplicada");
    ids.add(o.referencia);
    const ambitoRevision = JSON.stringify([o.identidad, o.intento]);
    const previa = revisionesIniciales.get(ambitoRevision);
    if (previa !== undefined && previa !== o.revision) throw new Error("La revisión inicial del intento no es coherente");
    revisionesIniciales.set(ambitoRevision, o.revision);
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
  const revisiones = new Map<string, number>();
  const resultados = await Promise.all(calendario.ofertas.map(async o => {
    const programada = t0 + o.desdeMs;
    const hasta = t0 + o.hastaMs;
    const pausa = programada - cliente.ahora();
    if (pausa > 0) await cliente.esperar(pausa);
    const inicio = cliente.ahora();
    const ambito = JSON.stringify([o.identidad, o.intento]);
    const revision = Math.max(o.revision, revisiones.get(ambito) ?? o.revision);
    const base = { referencia: o.referencia, identidad: o.identidad, intento: o.intento,
      agente: o.agente, accion: o.accion, programada, revisionOfrecida: revision };
    if (inicio >= hasta) return { ...base, inicio: null, terminal: null, confirmado: null, acuse: null,
      util: o.esperado ? false : null, lectura: o.accion === "lectura" ? "sin_verificar" as const : null,
      finConciliado: false, envios: [] };
    const ruta = "/api/intentos/" + encodeURIComponent(o.intento);
    const solicitar = (p: PeticionFocal) => cliente.solicitar(o.sesion, p);
    if (o.accion === "entrevista") {
      const res = await ejecutarOfertaComparativa({ ruta: ruta + "/turnos", intento: o.intento,
        clave: o.clave!, texto: o.texto!, revision, hasta,
        autorizaReintento: o.autorizaReintento || Boolean(cliente.autorizarReintento) }, {
        ahora: () => cliente.ahora(), esperar: ms => cliente.esperar(ms), solicitar,
        recuperacionVerificada: motivo => cliente.recuperacionVerificada?.(o.sesion, motivo) ?? Promise.resolve(false),
        pruebaConciliacion: respuesta => cliente.pruebaConciliacion?.(o.sesion, respuesta) ?? null,
        autorizarReintento: estado => cliente.autorizarReintento?.(o.referencia, estado) ?? Promise.resolve(true),
      });
      const ultimo = res.envios.at(-1);
      const acuse = objeto(res.acuse);
      if (res.acuse) revisiones.set(ambito, Math.max(revisiones.get(ambito) ?? revision, res.acuse.revision));
      const util = o.esperado ? Boolean(ultimo && ultimo.recibido <= hasta &&
        Object.entries(o.esperado).every(([campo, valor]) => acuse[campo] === valor)) : null;
      return { ...base, inicio,
        terminal: ultimo && res.estado !== null && res.estado !== 202 &&
          (![200, 201].includes(res.estado) || res.acuse !== null || res.finConciliado) ? ultimo.recibido : null,
        confirmado: res.acuse && ultimo ? ultimo.recibido : null,
        acuse: res.acuse?.operacion_id ?? null, util, lectura: null, finConciliado: res.finConciliado, envios: res.envios };
    }
    const metodo = o.accion === "lectura" ? "GET" as const : "POST" as const;
    let respuesta: { estado: number | null; cuerpo: unknown };
    try {
      respuesta = await solicitar(o.accion === "lectura"
        ? { metodo, ruta, cabeceras: {} }
        : o.accion === "medicion"
          ? { metodo, ruta: ruta + "/mediciones", cabeceras: { "Idempotency-Key": o.clave!, "X-Revision-Esperada": String(revision) },
            cuerpo: o.toma }
          : { metodo, ruta: ruta + "/entrega", cabeceras: { "Idempotency-Key": o.clave! },
            cuerpo: { revision_esperada: revision } });
    } catch {
      respuesta = { estado: null, cuerpo: null };
    }
    const terminal = cliente.ahora();
    const cuerpo = objeto(respuesta.cuerpo);
    const cruzada = respuesta.estado === 200 && ((typeof cuerpo.intento_id === "string" && cuerpo.intento_id !== o.intento) ||
      (typeof cuerpo.estudiante_id === "string" && cuerpo.estudiante_id !== o.identidad));
    const propia = respuesta.estado === 200 && cuerpo.intento_id === o.intento && cuerpo.estudiante_id === o.identidad;
    const lectura = o.accion === "lectura" ? cruzada ? "cruzada" as const : propia ? "propia" as const : "sin_verificar" as const : null;
    if (lectura === "propia" && typeof cuerpo.revision === "number" && Number.isSafeInteger(cuerpo.revision) && cuerpo.revision >= 0) {
      revisiones.set(ambito, Math.max(revisiones.get(ambito) ?? revision, cuerpo.revision));
    }
    const id = o.accion === "entrega" ? cuerpo.entrega_id : o.accion === "medicion" ? cuerpo.medicion_id : null;
    const revisionAcuse = o.accion === "medicion" ? revision + 1 : revision;
    const acuse = [200, 201].includes(respuesta.estado ?? 0) && cuerpo.intento_id === o.intento &&
      typeof id === "string" && id.length > 0 && cuerpo.revision === revisionAcuse ? id : null;
    if (acuse && o.accion === "medicion") revisiones.set(ambito, Math.max(revisiones.get(ambito) ?? revision, revisionAcuse));
    return { ...base, inicio, terminal: respuesta.estado === null ? null : terminal,
      confirmado: acuse === null ? null : terminal, acuse, util: null, lectura, finConciliado: false,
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
  const lecturas = resultados.filter(r => r.accion === "lectura");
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
      porClase: Object.fromEntries(["entrevista", "entrega", ...(calendario.serie === "X" ? ["medicion"] : [])].map(clase => [clase, {
        numerador: confirmaciones.filter(r => r.accion === clase).length,
        denominador: requiereConfirmacion.filter(r => r.accion === clase).length,
      }])) },
    lecturas: { ofrecidas: lecturas.length, propias: lecturas.filter(r => r.lectura === "propia").length,
      cruzadas: lecturas.filter(r => r.lectura === "cruzada").length,
      sinVerificar: lecturas.filter(r => r.lectura === "sin_verificar").length },
    identidades: new Set(calendario.ofertas.map(r => r.identidad)).size,
    estudiantesActivos: new Set(activas.map(r => r.identidad)).size,
    sesiones: new Set(calendario.ofertas.map(r => r.sesion)).size };
}

/** La reflexión empieza tras cada lectura propia; los ciclos no se desplazan. */
export async function ejecutarReflexionF(ciclos: readonly CicloF[], cliente: ClienteFocal) {
  const plan = calendarioPilotoF("rafaga", ciclos);
  const t0 = cliente.ahora();
  const clienteAccion: ClienteFocal = {
    ahora: () => cliente.ahora(), esperar: ms => cliente.esperar(ms),
    solicitar: (sesion, peticion) => cliente.solicitar(sesion, peticion),
    recuperacionVerificada: (sesion, motivo) => cliente.recuperacionVerificada?.(sesion, motivo) ?? Promise.resolve(false),
    pruebaConciliacion: (sesion, respuesta) => cliente.pruebaConciliacion?.(sesion, respuesta) ?? null,
  };
  const ofertas = await Promise.all(plan.ofertas.map(async (oferta, indice) => {
    const ciclo = Math.floor(indice / 5);
    const apertura = t0 + ciclo * 300000;
    const cierre = apertura + 300000;
    const referencia = oferta.referencia.replace("f-rafaga-", "f-reflexion-");
    const omitir = (motivo: string, auxiliar: { inicio: number; terminal: number; estado: number | null;
      propia: boolean; cruzada: boolean } | null, programada: number | null = null) => ({
      referencia, ciclo: ciclo + 1, auxiliar, programada, omision: motivo, resultado: null,
    });
    if (cliente.ahora() < apertura) await cliente.esperar(apertura - cliente.ahora());
    if (cliente.ahora() < apertura) return omitir("reloj_no_verificado", null);
    if (cliente.ahora() >= cierre) return omitir("ciclo_cerrado", null);
    const inicio = cliente.ahora();
    let lectura: { estado: number | null; cuerpo: unknown };
    try {
      lectura = await cliente.solicitar(oferta.sesion, { metodo: "GET",
        ruta: "/api/intentos/" + encodeURIComponent(oferta.intento), cabeceras: {} });
    } catch {
      lectura = { estado: null, cuerpo: null };
    }
    const terminal = cliente.ahora();
    const cuerpo = objeto(lectura.cuerpo);
    const cruzada = lectura.estado === 200 && ((typeof cuerpo.intento_id === "string" && cuerpo.intento_id !== oferta.intento) ||
      (typeof cuerpo.estudiante_id === "string" && cuerpo.estudiante_id !== oferta.identidad));
    const propia = lectura.estado === 200 && cuerpo.intento_id === oferta.intento && cuerpo.estudiante_id === oferta.identidad &&
      typeof cuerpo.revision === "number" && Number.isSafeInteger(cuerpo.revision) && cuerpo.revision >= 0;
    const auxiliar = { inicio, terminal, estado: lectura.estado, propia, cruzada };
    if (terminal < inicio) return omitir("reloj_no_verificado", auxiliar);
    if (!propia) return omitir("lectura_no_verificada", auxiliar);
    if (terminal >= cierre) return omitir("lectura_fuera_del_ciclo", auxiliar);
    if (cuerpo.revision !== oferta.revision) return omitir("revision_incompatible", auxiliar);
    const programada = terminal + (oferta.agente === "dan_sparks" ? 50000 : 35000);
    if (programada >= cierre) return omitir("reflexion_fuera_del_ciclo", auxiliar, programada);
    if (cliente.ahora() < programada) await cliente.esperar(programada - cliente.ahora());
    if (cliente.ahora() < programada) return omitir("reloj_no_verificado", auxiliar, programada);
    if (cliente.ahora() >= cierre) return omitir("ciclo_cerrado", auxiliar, programada);
    const duracion = oferta.accion === "entrega" ? 240000 : 40000;
    const accion: OfertaFocal = { ...oferta, referencia, clave: oferta.accion === "lectura" ? undefined : referencia,
      revision: cuerpo.revision as number, desdeMs: 0, hastaMs: duracion };
    const resultado = await ejecutarCalendarioFocal({ serie: "F", corteMs: duracion, ofertas: [accion] }, clienteAccion);
    return { referencia, ciclo: ciclo + 1, auxiliar, programada, omision: null, resultado: resultado.resultados[0] };
  }));
  const auxiliares = ofertas.flatMap(oferta => oferta.auxiliar ? [oferta.auxiliar] : []);
  return { modalidad: "reflexion" as const, t0, corte: t0 + 900000, ofertas,
    auxiliares: { programadas: ofertas.length, ofrecidas: auxiliares.length, noEmitidas: ofertas.length - auxiliares.length,
      propias: auxiliares.filter(a => a.propia).length,
      cruzadas: auxiliares.filter(a => a.cruzada).length,
      sinVerificar: auxiliares.filter(a => !a.propia && !a.cruzada).length } };
}

/** Diez ráfagas de R, sin abrir otra mientras la anterior siga incierta. */
export async function ejecutarRafagasR(
  configuracion: "lr" | "dan_sparks" | "nannu" | "mezcla",
  rafagas: readonly (readonly EntradaM[])[], cliente: ClienteFocal,
) {
  if (!["lr", "dan_sparks", "nannu", "mezcla"].includes(configuracion) || rafagas.length !== 10) {
    throw new Error("R requiere una configuración válida y diez ráfagas");
  }
  const revisionesIniciales = new Map<string, number>();
  for (const rafaga of rafagas) {
    const agentes = rafaga.map(o => o.agente);
    if (rafaga.length !== 3 || new Set(rafaga.map(o => o.identidad)).size !== 3 ||
      new Set(rafaga.map(o => o.intento)).size !== 3 ||
      (configuracion === "mezcla" ? ["lr", "dan_sparks", "nannu"].some(a => !agentes.includes(a as OfertaFocal["agente"]))
        : agentes.some(a => a !== configuracion)) ||
      rafaga.some(o => !o.identidad || !o.intento || !o.sesion || !o.texto?.trim() || !o.esperado ||
        !Number.isSafeInteger(o.revision) || o.revision < 0)) {
      throw new Error("La ráfaga R no cumple la configuración, titulares u oráculos fijados");
    }
    for (const o of rafaga) {
      const ambito = JSON.stringify([o.identidad, o.intento]);
      const inicial = revisionesIniciales.get(ambito);
      if (inicial !== undefined && inicial !== o.revision) throw new Error("La revisión inicial de R no es coherente");
      revisionesIniciales.set(ambito, o.revision);
    }
  }
  const revisiones = new Map(revisionesIniciales);
  const resultados = [];
  let detencion: string | null = null;
  for (const [indice, rafaga] of rafagas.entries()) {
    const ofertas = rafaga.map((o, actor): OfertaFocal => {
      const referencia = `r-${configuracion}-${String(indice + 1).padStart(2, "0")}-${actor + 1}`;
      return { ...o, referencia, clave: referencia, revision: revisiones.get(JSON.stringify([o.identidad, o.intento]))!,
        accion: "entrevista", desdeMs: 0, hastaMs: 40000 };
    });
    const propias = new Set(ofertas.map(o => o.referencia));
    const fuente: ClienteFocal = {
      ahora: () => cliente.ahora(), esperar: ms => cliente.esperar(ms),
      solicitar: (sesion, peticion) => cliente.solicitar(sesion, peticion),
      recuperacionVerificada: (sesion, motivo) => cliente.recuperacionVerificada?.(sesion, motivo) ?? Promise.resolve(false),
      pruebaConciliacion: (sesion, respuesta) => cliente.pruebaConciliacion?.(sesion, respuesta) ?? null,
      ...(cliente.telemetria ? { telemetria: async () => {
        const medicion = await cliente.telemetria!();
        return { ...medicion, eventos: medicion.eventos.filter(e => propias.has(e.operacion)) };
      } } : {}),
    };
    const resultado = await ejecutarCalendarioFocal({ serie: "R", corteMs: 40000, ofertas }, fuente);
    resultados.push(resultado);
    for (const r of resultado.resultados) {
      if (r.confirmado !== null) revisiones.set(JSON.stringify([r.identidad, r.intento]), r.revisionOfrecida + 1);
    }
    const drenada = resultado.resultados.every(r => r.confirmado !== null ||
      (r.envios.length === 1 && r.envios[0].metodo === "POST" && [400, 401, 403, 422].includes(r.envios[0].estado ?? 0)));
    if (!drenada) { detencion = "resultado_sin_conciliar"; break; }
  }
  return { serie: "R" as const, configuracion, rafagas: resultados, omitidas: rafagas.length - resultados.length, detencion };
}

/** S conserva el orden de oferta aunque los primeros HTTP respondan fuera de orden. */
export async function ejecutarRafagasS(
  rafagas: readonly { entrevistas: readonly EntradaM[]; lectura: EntradaM; rapida: EntradaM }[], cliente: ClienteFocal,
) {
  if (rafagas.length !== 10) throw new Error("S requiere diez ráfagas");
  const revisiones = new Map<string, number>();
  const titulares = new Map<string, string>();
  for (const rafaga of rafagas) {
    const entradas = [...rafaga.entrevistas, rafaga.lectura, rafaga.rapida];
    if (rafaga.entrevistas.length !== 5 || new Set(entradas.map(o => o.identidad)).size !== 7 ||
      new Set(entradas.map(o => o.intento)).size !== 7 || new Set(entradas.map(o => o.sesion)).size !== 7) {
      throw new Error("S requiere cinco entrevistas y dos controles de titulares e intentos distintos");
    }
    for (const [i, entrada] of entradas.entries()) {
      if (!entrada.identidad || !entrada.intento || !entrada.sesion || entrada.agente === "evaluador" ||
        !Number.isSafeInteger(entrada.revision) || entrada.revision < 0 ||
        (i !== 5 && (!entrada.texto?.trim() || !entrada.esperado))) {
        throw new Error("La oferta S requiere titulares, revisión y oráculos válidos");
      }
      const ambito = JSON.stringify([entrada.identidad, entrada.intento]);
      const previa = revisiones.get(ambito);
      if (previa !== undefined && previa !== entrada.revision) throw new Error("La revisión inicial de S no es coherente");
      if (titulares.has(entrada.intento) && titulares.get(entrada.intento) !== entrada.identidad) {
        throw new Error("Un intento S no puede cambiar de titular");
      }
      titulares.set(entrada.intento, entrada.identidad);
      revisiones.set(ambito, entrada.revision);
    }
  }
  const resultados = [];
  let detencion: string | null = null;
  for (const [ronda, rafaga] of rafagas.entries()) {
    const entradas = [...rafaga.entrevistas, rafaga.lectura, rafaga.rapida];
    const ofertas = entradas.map((o, i): OfertaFocal => {
      const referencia = `s-${String(ronda + 1).padStart(2, "0")}-${i + 1}`;
      const accion = i === 5 ? "lectura" : "entrevista";
      return { ...o, referencia, clave: accion === "lectura" ? undefined : referencia,
        revision: revisiones.get(JSON.stringify([o.identidad, o.intento]))!, accion, desdeMs: 0, hastaMs: 40000,
        ...(accion === "entrevista" ? { rutaEsperada: i === 6 ? "rapida" as const : "contextual" as const } : {}) };
    });
    const sesionInicial = new Map(rafaga.entrevistas.map((o, i) => [o.sesion, i]));
    const estados: (number | null | undefined)[] = Array(5).fill(undefined);
    let pendientes = 5;
    const controlesDuranteEspera = { lectura: false, rapida: false };
    let resolver!: () => void;
    const primeras = new Promise<void>(r => { resolver = r; });
    const referencias = new Map(ofertas.slice(0, 5).map((o, i) => [o.referencia, i]));
    const propias = new Set(ofertas.map(o => o.referencia));
    const fuente: ClienteFocal = {
      ahora: () => cliente.ahora(), esperar: ms => cliente.esperar(ms),
      solicitar: async (sesion, peticion) => {
        const i = sesionInicial.get(sesion);
        if (sesion === rafaga.lectura.sesion && peticion.metodo === "GET") controlesDuranteEspera.lectura = pendientes > 0;
        if (sesion === rafaga.rapida.sesion && peticion.metodo === "POST") controlesDuranteEspera.rapida = pendientes > 0;
        if (i === undefined || peticion.metodo !== "POST" || estados[i] !== undefined) {
          return cliente.solicitar(sesion, peticion);
        }
        let respuesta: { estado: number | null; cuerpo: unknown; esperaMs?: number };
        try { respuesta = await cliente.solicitar(sesion, peticion); }
        catch { respuesta = { estado: null, cuerpo: null }; }
        estados[i] = respuesta.estado;
        if (--pendientes === 0) resolver();
        return respuesta;
      },
      recuperacionVerificada: (sesion, motivo) => cliente.recuperacionVerificada?.(sesion, motivo) ?? Promise.resolve(false),
      pruebaConciliacion: (sesion, respuesta) => cliente.pruebaConciliacion?.(sesion, respuesta) ?? null,
      autorizarReintento: async (referencia, estado) => {
        if (estado !== 429 || !referencias.has(referencia)) return false;
        await primeras;
        return estados.findIndex(inicial => inicial === 429) === referencias.get(referencia);
      },
      ...(cliente.telemetria ? { telemetria: async () => {
        const medicion = await cliente.telemetria!();
        return { ...medicion, eventos: medicion.eventos.filter(e => propias.has(e.operacion)) };
      } } : {}),
    };
    const resultado = await ejecutarCalendarioFocal({ serie: "S", corteMs: 40000, ofertas }, fuente);
    resultados.push({ ...resultado, controlesDuranteEspera });
    for (const r of resultado.resultados) {
      if (r.confirmado !== null) revisiones.set(JSON.stringify([r.identidad, r.intento]), r.revisionOfrecida + 1);
    }
    const drenada = resultado.resultados.every(r => r.accion === "lectura" ? r.lectura === "propia"
      : r.confirmado !== null || r.finConciliado || (r.envios.length === 1 && r.envios[0].metodo === "POST" &&
        [400, 401, 403, 422].includes(r.envios[0].estado ?? 0)));
    if (!drenada) { detencion = "resultado_sin_conciliar"; break; }
  }
  return { serie: "S" as const, rafagas: resultados, omitidas: rafagas.length - resultados.length, detencion };
}

type EntradaL = Parameters<typeof cotejarContextoL>;

type ManifiestoFocal = {
  modalidad: "doble";
  calendario: Calendario;
  reservaC?: Parameters<typeof verificarReservaC>[0];
  brazos: {
    id: string;
    revision: string;
    puerto: number;
    sesiones: Record<string, string>;
    docente?: string;
    observaciones?: (PoliticaVisibilidad & { commitMs?: number })[];
    contextoL?: { esperados: EntradaL[0]; observados: EntradaL[1]; recortes: EntradaL[2] };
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
  // C se coteja por metadatos congelados. Un déficit no invalida una serie independiente.
  const reservaC = manifiesto.reservaC ? verificarReservaC(manifiesto.reservaC) : null;
  if (manifiesto.brazos.some(b => b.contextoL) &&
      (manifiesto.calendario.serie !== "L" || !manifiesto.brazos.every(b => b.contextoL))) {
    throw new Error("El cotejo L requiere evidencia de contexto en ambos brazos de la serie L");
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
    const contexto = brazo.contextoL;
    const oraculoL = contexto ? cotejarContextoL(contexto.esperados, contexto.observados, contexto.recortes) : null;
    miembros.push({ id: brazo.id, revision: brazo.revision, resultado, visibilidad, oraculoL });
  }
  const [a, b] = miembros;
  const { variacion } = await import("./perfiles.ts");
  const a95 = a.resultado.resumen.confirmadas.p95;
  const b95 = b.resultado.resumen.confirmadas.p95;
  const p95 = a95[0] === a95[1] && b95[0] === b95[1] ? variacion(a95[1], b95[1]) : variacion(null, null);
  return { modalidad: "doble" as const, miembros, reservaC, diferencias: {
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

type MetricaSC15 = "memoriaMediaBytes" | "p95ConfirmadoMs" | "utilesPorMinuto" | "llamadasPorUtil";
type BrazoSC15 = Record<MetricaSC15, number | null> & {
  ofrecidas: number | null;
  rechazadas: number | null;
  utiles: number | null;
  llamadasEntrevista: number | null;
  calidad: {
    correctas: number | null;
    naturales: number | null;
    precision: number | null;
    cobertura: number | null;
    abstencion: number | null;
    falsosPositivos: number | null;
  };
};
type ParSC15 = {
  semilla: number;
  orden: "AA" | "AB" | "BA";
  ofertaA: string;
  ofertaB: string;
  condicionesEquivalentes: boolean;
  interrumpido: boolean;
  a: BrazoSC15;
  b: BrazoSC15;
};
type SerieSC15 = {
  observacionControlada: boolean;
  sesgoExplicativo: boolean;
  controlesObligatorios: boolean;
  referencia: readonly ParSC15[];
  comparacion: readonly ParSC15[];
};

/** Calcula una decisión a partir de réplicas ya observadas, nunca simula campañas. */
export function evaluarSC15(entrada: {
  reserva: { intencionesComunes: number; integra: boolean; independiente: boolean;
    familiasIneditas: boolean; controlesCompletos: boolean };
  p: SerieSC15;
  c: SerieSC15;
  resolucion: Record<MetricaSC15, number>;
}) {
  type Estado = "cumple" | "incumple" | "sin_demostrar";
  const enteroNoNegativo = (n: number | null) => n !== null && Number.isSafeInteger(n) && n >= 0;
  const numeroNoNegativo = (n: number | null) => n !== null && Number.isFinite(n) && n >= 0;
  const proporcion = (n: number | null) => numeroNoNegativo(n) && n! <= 1;
  const ordenes = ["AB", "BA", "BA", "AB", "AB", "BA"];

  function evaluarSerie(serie: SerieSC15, metricas: readonly MetricaSC15[], reservaValida: boolean,
    ofertaEsperada: number, perfil: "P" | "C") {
    const motivos: string[] = [];
    const detalle: Partial<Record<MetricaSC15, {
      mediana: number; rango: (number | undefined)[]; rangoIntercuartil: number[];
      banda: number; cumple: boolean;
    }>> = {};
    if (!reservaValida) motivos.push("reserva_insuficiente_o_contaminada");
    if (serie.observacionControlada !== true || serie.sesgoExplicativo !== false) motivos.push("observacion_no_comparable");
    if (serie.controlesObligatorios !== true) motivos.push("controles_obligatorios_pendientes");
    const referencia = [...serie.referencia].sort((a, b) => a.semilla - b.semilla);
    const comparacion = [...serie.comparacion].sort((a, b) => a.semilla - b.semilla);
    if (referencia.length !== 5 || referencia.some((par, i) => par.semilla !== i + 1 || par.orden !== "AA") ||
      comparacion.length !== 6 || comparacion.some((par, i) => par.semilla !== i + 1 || par.orden !== ordenes[i])) {
      motivos.push("pares_o_orden_incompletos");
    }
    for (const par of [...referencia, ...comparacion]) {
      if (par.interrumpido !== false || par.condicionesEquivalentes !== true || !/^[a-f0-9]{64}$/.test(par.ofertaA) ||
        par.ofertaA !== par.ofertaB) {
        motivos.push("replica_no_comparable");
      }
      for (const brazo of [par.a, par.b]) {
        if (!enteroNoNegativo(brazo.ofrecidas) || brazo.ofrecidas === 0 ||
          !enteroNoNegativo(brazo.rechazadas) || !enteroNoNegativo(brazo.utiles) || brazo.utiles === 0 ||
          brazo.rechazadas! > brazo.ofrecidas! || brazo.utiles! > brazo.ofrecidas! ||
          brazo.rechazadas! + brazo.utiles! > brazo.ofrecidas! ||
          metricas.some(m => !numeroNoNegativo(brazo[m])) ||
          ![brazo.calidad.correctas, brazo.calidad.naturales, brazo.calidad.precision,
            brazo.calidad.cobertura, brazo.calidad.abstencion].every(proporcion) ||
          !enteroNoNegativo(brazo.calidad.falsosPositivos)) motivos.push("medicion_incompleta");
        if (brazo.ofrecidas !== ofertaEsperada) motivos.push("oferta_incompleta");
        if (perfil === "P" && brazo.utiles !== null && brazo.utilesPorMinuto !== null &&
          Math.abs(brazo.utilesPorMinuto - brazo.utiles / 15) > 1e-9) motivos.push("capacidad_no_conciliada");
        if (perfil === "C" && (!enteroNoNegativo(brazo.llamadasEntrevista) || brazo.utiles === null ||
          brazo.utiles === 0 || brazo.llamadasPorUtil === null ||
          Math.abs(brazo.llamadasPorUtil - brazo.llamadasEntrevista! / brazo.utiles) > 1e-9)) {
          motivos.push("llamadas_no_conciliadas");
        }
      }
      if (par.a.ofrecidas !== par.b.ofrecidas) motivos.push("oferta_desbalanceada");
      if (par.orden !== "AA") {
        if (par.a.rechazadas !== null && par.b.rechazadas !== null && par.b.rechazadas > par.a.rechazadas) {
          motivos.push("mas_rechazos");
        }
        const calidad = ["correctas", "naturales", "precision", "cobertura", "abstencion"] as const;
        if (calidad.some(campo => par.a.calidad[campo] !== null && par.b.calidad[campo] !== null &&
          par.b.calidad[campo]! < par.a.calidad[campo]!) || par.b.calidad.falsosPositivos !== 0 ||
          (par.b.calidad.correctas !== null && par.b.calidad.correctas < 0.95)) {
          motivos.push("calidad_no_acreditada");
        }
      }
    }
    for (const metrica of metricas) {
      const resolucion = entrada.resolucion[metrica];
      if (!numeroNoNegativo(resolucion)) {
        motivos.push("resolucion_invalida");
        continue;
      }
      const ruido = bandaPorPares(referencia.map(par => ({ a: par.a[metrica], b: par.b[metrica] })), resolucion);
      const diferencia = bandaPorPares(comparacion.map(par => ({ a: par.a[metrica], b: par.b[metrica] })), 0);
      if (!ruido || !diferencia || referencia.length !== 5 || comparacion.length !== 6) {
        motivos.push("metrica_indeterminada");
        continue;
      }
      const direccion = metrica === "utilesPorMinuto" ? 1 : -1;
      const favorable = comparacion.every(par => direccion * (par.b[metrica]! - par.a[metrica]!) > 0);
      detalle[metrica] = { mediana: diferencia.mediana, rango: diferencia.rango,
        rangoIntercuartil: diferencia.rangoIntercuartil, banda: ruido.banda,
        cumple: favorable && direccion * diferencia.mediana > ruido.banda };
    }
    const razones = [...new Set(motivos)];
    const estado: Estado = razones.length ? "sin_demostrar"
      : metricas.every(m => detalle[m]?.cumple) ? "cumple" : "incumple";
    return { estado, motivos: razones, metricas: detalle };
  }

  const reserva = entrada.reserva;
  const reservaValida = Number.isInteger(reserva.intencionesComunes) && reserva.intencionesComunes >= 50 &&
    reserva.intencionesComunes <= 100 && reserva.integra === true && reserva.independiente === true &&
    reserva.familiasIneditas === true && reserva.controlesCompletos === true;
  const p = evaluarSerie(entrada.p, ["memoriaMediaBytes", "p95ConfirmadoMs", "utilesPorMinuto"], true, 108, "P");
  const c = evaluarSerie(entrada.c, ["llamadasPorUtil"], reservaValida, 5 * reserva.intencionesComunes + 80, "C");
  const estado: Estado = p.estado === "sin_demostrar" || c.estado === "sin_demostrar" ? "sin_demostrar"
    : p.estado === "cumple" && c.estado === "cumple" ? "cumple" : "incumple";
  return { estado, p, c };
}

async function ejecutarCli(argv: string[]) {
  const { readFile, mkdir, writeFile, realpath } = await import("node:fs/promises");
  const { join } = await import("node:path");
  const { setTimeout: dormir } = await import("node:timers/promises");
  const { randomUUID, createHash } = await import("node:crypto");
  const { parseArgs } = await import("node:util");
  const { DatabaseSync } = await import("node:sqlite");
  const { values } = parseArgs({ args: argv, options: {
    manifiesto: { type: "string" }, dictamen: { type: "string" }, salida: { type: "string" },
  } });
  if (!values.salida || Boolean(values.manifiesto) === Boolean(values.dictamen)) {
    throw new Error("Indicar --salida nueva y exactamente uno de --manifiesto o --dictamen");
  }
  if (values.dictamen) {
    const datos = await readFile(values.dictamen, "utf8");
    const decision = evaluarSC15(JSON.parse(datos));
    await mkdir(values.salida, { mode: 0o700 });
    await writeFile(join(values.salida, "dictamen-sc15.json"), JSON.stringify({
      tipo: "controles_sc15", entrada_sha256: createHash("sha256").update(datos).digest("hex"), decision,
    }, null, 2) + "\n", { flag: "wx", mode: 0o600 });
    return;
  }
  const manifestado = await readFile(values.manifiesto!, "utf8");
  const manifesto = JSON.parse(manifestado) as Omit<ManifiestoFocal, "brazos"> & {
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
