import { api, escribir, observarOperacion, type RevisionIntento } from "../../app/api.js";
import { montarSugerencias, type Sugerencia } from "./sugerencias.js";

export interface Turno {
  turno_id: string;
  intento_id: string;
  operacion_id: string;
  orden: number;
  hablante: string;
  pregunta: string;
  respuesta: string;
  tipo_respuesta: string;
  revision?: number;
}

export interface OperacionEntrevista {
  operacion_id: string;
  estado: "en_curso" | "incierta" | "resuelta";
  accion: "entrevista";
}

type RespuestaEntrevista = Partial<Turno & OperacionEntrevista> & {
  mensaje?: string;
  codigo?: string;
  acuse?: Turno;
  recuperacion_id?: string;
};

interface VistaEntrevista {
  intento_id: string;
  revision: number;
  turnos?: Turno[];
  operaciones?: OperacionEntrevista[];
}
const PLAZO_MS = 40_000;
const PREFIJO_PENDIENTE = "sircle:entrevista:";

export function limpiarEntrevistasPendientes(): void {
  for (let indice = sessionStorage.length - 1; indice >= 0; indice--) {
    const clave = sessionStorage.key(indice);
    if (clave?.startsWith(PREFIJO_PENDIENTE)) sessionStorage.removeItem(clave);
  }
}

interface Sondeo {
  clave?: string;
  id?: string;
  demora?: number;
  rechazoPrevio?: boolean;
  corte?: number;
  unaVez?: boolean;
}

export function montarChat(
  contenedor: HTMLElement, intento: string, guardados: Turno[], sugerencias: Sugerencia[],
  inicio: { paciente: string; motivo: string }, alResponder: () => void,
  opciones: { revision: RevisionIntento; operaciones: OperacionEntrevista[]; vigente: () => boolean },
): (id: string) => void {
  contenedor.innerHTML = `
    <h2 class="visually-hidden">Entrevista</h2>
    <div id="chat-log" class="chat-log" tabindex="0" role="log" aria-live="polite"></div>
    <div data-formulario></div>
    <p class="small-text" role="status" data-conciliacion hidden></p>
    <button type="button" class="text-button" data-consultar-entrevista hidden>Consultar estado de la pregunta</button>`;
  const lista = contenedor.querySelector<HTMLElement>("#chat-log")!;
  lista.setAttribute("aria-label", "Conversación con " + inicio.paciente);
  const formulario = contenedor.querySelector<HTMLElement>("[data-formulario]")!;
  const aviso = contenedor.querySelector<HTMLElement>("[data-conciliacion]")!;
  const consultar = contenedor.querySelector<HTMLButtonElement>("[data-consultar-entrevista]")!;
  const ruta = "/intentos/" + encodeURIComponent(intento);
  const almacen = PREFIJO_PENDIENTE + intento;
  const vigente = () => lista.isConnected && opciones.vigente();
  let pendiente = sessionStorage.getItem(almacen);
  let conciliando = false;
  let permiso: string | undefined;
  let activas = opciones.operaciones.filter(operacion => operacion.estado !== "resuelta");
  let pendienteSinClave = activas.length === 1 ? activas[0].operacion_id : undefined;
  const mostrados = new Map<string, HTMLElement>();
  const motivo = inicio.motivo === "Falta de aire" ? "Me falta el aire." : inicio.motivo;
  lista.append(burbuja("patient", inicio.paciente, motivo));

  function agregarTurno(turno: Turno): void {
    if (mostrados.has(turno.turno_id)) return;
    const intercambio = document.createElement("div");
    intercambio.dataset.turno = turno.turno_id;
    intercambio.dataset.orden = String(turno.orden);
    intercambio.dataset.tipoRespuesta = turno.tipo_respuesta;
    intercambio.append(
      burbuja("student", "Estudiante", turno.pregunta),
      burbuja(turno.hablante === "Sistema" ? "system" : "patient", turno.hablante, turno.respuesta),
    );
    const siguiente = Array.from(lista.querySelectorAll<HTMLElement>("[data-orden]"))
      .find(elemento => Number(elemento.dataset.orden) > turno.orden);
    lista.insertBefore(intercambio, siguiente ?? null);
    mostrados.set(turno.turno_id, intercambio);
    opciones.revision.observar(turno.revision);
  }

  const aceptar = (respuesta: RespuestaEntrevista | null, id?: string) => {
    const turno = respuesta?.acuse ?? respuesta;
    if (!turno || turno.intento_id !== intento || typeof turno.turno_id !== "string" ||
        typeof turno.operacion_id !== "string" || (id && turno.operacion_id !== id) ||
        typeof turno.pregunta !== "string" || typeof turno.respuesta !== "string" ||
        typeof turno.orden !== "number") return false;
    if (!vigente()) return false;
    agregarTurno(turno as Turno);
    lista.scrollTop = lista.scrollHeight;
    alResponder();
    return true;
  };

  const limpiarPendiente = (clave?: string) => {
    if (clave && pendiente === clave) {
      sessionStorage.removeItem(almacen);
      pendiente = null;
    }
    mostrarPermiso(undefined);
  };

  function mostrarPermiso(recuperacion?: string): void {
    permiso = recuperacion;
    marcarRecuperacion(Boolean(permiso));
    aviso.textContent = permiso ? "Para recuperar la pregunta, vuelve a introducir el contenido original." : "";
    aviso.hidden = !permiso;
  }

  function actualizarConsulta(): void {
    consultar.hidden = !pendiente && !pendienteSinClave;
    consultar.disabled = conciliando;
  }

  async function conciliar({ clave, id, demora = 0, rechazoPrevio, corte = performance.now() + PLAZO_MS, unaVez }: Sondeo): Promise<boolean> {
    if (!id && !clave) return false;
    const url = ruta + "/operacion" + (!clave && id ? "?" + new URLSearchParams({ operacion_id: id }) : "");
    const headers = clave ? { "Idempotency-Key": clave } : undefined;
    while (vigente() && performance.now() + demora < corte) {
      if (demora) await new Promise(resolve => setTimeout(resolve, demora));
      if (!vigente()) return false;
      const respuesta = await observarOperacion<RespuestaEntrevista>(url, {
        headers, signal: AbortSignal.timeout(Math.max(1, Math.ceil(corte - performance.now()))),
      });
      if (!vigente()) return false;
      if (respuesta.estado === 200) {
        const aceptada = aceptar(respuesta.cuerpo, id);
        if (!aceptada && respuesta.cuerpo?.estado === "resuelta" && clave && pendiente === clave &&
            respuesta.cuerpo.recuperacion_id) {
          mostrarPermiso(respuesta.cuerpo.recuperacion_id);
          return false;
        }
        if (aceptada || respuesta.cuerpo?.estado === "resuelta") {
          limpiarPendiente(clave);
          if (pendienteSinClave === id) pendienteSinClave = undefined;
        }
        return aceptada;
      }
      if (respuesta.estado === 404 && clave && rechazoPrevio && vigente()) {
        limpiarPendiente(clave);
        const vista = await api<VistaEntrevista>(ruta);
        if (vigente() && vista.intento_id === intento) {
          opciones.revision.observar(vista.revision);
          vista.turnos?.forEach(agregarTurno);
          activas = (vista.operaciones ?? []).filter(operacion => operacion.estado !== "resuelta");
          pendienteSinClave = activas.length === 1 ? activas[0].operacion_id : undefined;
        }
        return false;
      }
      if (respuesta.estado !== 202 || unaVez) return false;
      demora = Math.max(1000, respuesta.esperaMs);
    }
    return false;
  }

  guardados.forEach(agregarTurno);
  const marcarRecuperacion = montarSugerencias(formulario, sugerencias, async (pregunta, claveNueva) => {
    if (conciliando) throw new Error("Se está consultando una operación de esta entrevista.");
    if (pendiente && !permiso) {
      if (await conciliar({ clave: pendiente, unaVez: true })) return;
      throw new Error("Consulta el estado de la pregunta anterior antes de enviar otra.");
    }
    if (pendienteSinClave || activas.length > 1) {
      if (pendienteSinClave && await conciliar({ id: pendienteSinClave, unaVez: true })) return;
      throw new Error("La entrevista anterior sigue sin confirmar. Vuelve a consultar la ficha.");
    }
    const clave = pendiente ?? claveNueva;
    pendiente = clave;
    sessionStorage.setItem(almacen, clave);
    const peticion = escribir("POST", pregunta, clave, opciones.revision.actual);
    if (permiso) (peticion.headers as Headers).set("X-Recuperar-Toma", permiso);
    mostrarPermiso(undefined);
    const corte = performance.now() + PLAZO_MS;
    let respuesta;
    try {
      respuesta = await observarOperacion<RespuestaEntrevista>(ruta + "/turnos", {
        ...peticion, signal: AbortSignal.timeout(PLAZO_MS),
      });
    } catch {
      if (vigente() && await conciliar({ clave, unaVez: true, corte: performance.now() + 5000 })) return;
      throw new Error("Pregunta sin confirmar. Consulta su estado antes de repetirla.");
    } finally {
      actualizarConsulta();
    }
    if (!vigente()) return;
    if ((respuesta.estado === 200 || respuesta.estado === 201) && aceptar(respuesta.cuerpo)) {
      limpiarPendiente(clave);
      actualizarConsulta();
      return;
    }
    if ([202, 409, 503].includes(respuesta.estado)) {
      const id = respuesta.estado === 202 ? respuesta.cuerpo?.operacion_id : undefined;
      const rechazoPrevio = respuesta.estado === 409 && respuesta.cuerpo?.codigo === "revision_obsoleta";
      if (await conciliar({ clave, id, demora: respuesta.estado === 202 ? respuesta.esperaMs : 0, rechazoPrevio, corte })) {
        actualizarConsulta();
        return;
      }
    } else if ([401, 403, 422, 429].includes(respuesta.estado)) {
      limpiarPendiente(clave);
    }
    actualizarConsulta();
    throw new Error(respuesta.cuerpo?.mensaje ?? "La pregunta sigue sin confirmar.");
  });

  async function consultarPendiente(): Promise<void> {
    if (conciliando || (!pendiente && !pendienteSinClave)) return;
    conciliando = true;
    actualizarConsulta();
    try {
      const confirmada = await conciliar({ clave: pendiente ?? undefined, id: pendienteSinClave, unaVez: true });
      if (vigente() && !confirmada && !permiso && (pendiente || pendienteSinClave)) {
        aviso.textContent = "La pregunta todavía no está confirmada.";
        aviso.hidden = false;
      }
    } catch {
      if (vigente()) {
        aviso.textContent = "No se pudo consultar el estado de la pregunta.";
        aviso.hidden = false;
      }
    } finally {
      conciliando = false;
      actualizarConsulta();
    }
  }
  consultar.addEventListener("click", () => { void consultarPendiente(); });
  if (pendiente || pendienteSinClave) void consultarPendiente();

  return (id) => {
    const mensaje = mostrados.get(id)?.lastElementChild as HTMLElement | undefined;
    if (!mensaje) return;
    lista.querySelector(".highlighted")?.classList.remove("highlighted");
    mensaje.classList.add("highlighted");
    mensaje.tabIndex = -1;
    mensaje.scrollIntoView({ block: "nearest" });
    mensaje.focus({ preventScroll: true });
  };
}

function burbuja(rol: string, hablante: string, texto: string): HTMLElement {
  const bloque = document.createElement("article");
  bloque.className = "bubble " + rol;
  const titulo = document.createElement("header");
  const nombre = document.createElement("strong");
  nombre.textContent = hablante;
  titulo.append(nombre);
  const mensaje = document.createElement("p");
  mensaje.textContent = texto;
  bloque.append(titulo, mensaje);
  return bloque;
}
