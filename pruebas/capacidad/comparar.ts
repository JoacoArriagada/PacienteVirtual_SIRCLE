import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import type { EventoComparativo } from "./perfiles.ts";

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
