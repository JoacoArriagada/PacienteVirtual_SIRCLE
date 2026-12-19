type FragmentoL = {
  origen: string;
  version: string;
  voz: string;
  fase: string;
  polaridad: string;
  momento: string;
  proposito: string;
};
type GrupoL = { id: string; indispensable: boolean; alternativas: readonly FragmentoL[] };

function identidad(fragmento: FragmentoL) {
  const { origen, version, voz, fase, polaridad, momento, proposito } = fragmento;
  return JSON.stringify([origen, version, voz, fase, polaridad, momento, proposito]);
}

export function cotejarContextoL(
  grupos: readonly GrupoL[], observados: readonly FragmentoL[], recortes: readonly string[],
) {
  const indice = new Map<string, string>();
  const ids = new Set<string>();
  for (const grupo of grupos) {
    if (!grupo.id || ids.has(grupo.id) || grupo.alternativas.length === 0) {
      throw new Error("El oráculo L requiere grupos únicos y alternativas explícitas");
    }
    ids.add(grupo.id);
    for (const alternativa of grupo.alternativas) {
      const clave = identidad(alternativa);
      if (indice.has(clave)) throw new Error("Una alternativa de L aparece más de una vez o en más de un grupo");
      indice.set(clave, grupo.id);
    }
  }
  const cubiertos = new Set<string>();
  const redundantes: FragmentoL[] = [];
  const innecesarios: FragmentoL[] = [];
  for (const fragmento of observados) {
    const grupo = indice.get(identidad(fragmento));
    if (grupo === undefined) innecesarios.push(fragmento);
    else if (cubiertos.has(grupo)) redundantes.push(fragmento);
    else cubiertos.add(grupo);
  }
  const ausentes = grupos.filter(g => g.indispensable && !cubiertos.has(g.id)).map(g => g.id);
  return {
    estado: ausentes.length || redundantes.length || innecesarios.length || recortes.length
      ? "incumple" as const : "cumple" as const,
    cubiertos: [...cubiertos], ausentes, redundantes, innecesarios, recortes: [...recortes],
  };
}

const VOCES = ["LR", "Dan", "Nannu", "Acompañante"] as const;
const ADICIONALES = ["contextual", "ambigua", "compuesta", "fuera_de_alcance"] as const;
const CLASES_INTENCION = ["referencia", "parafrasis", "contraste"] as const;
type ClaseAdicional = typeof ADICIONALES[number];
type ClaseIntencion = typeof CLASES_INTENCION[number];
export type ControlC = {
  tipo: ClaseIntencion | ClaseAdicional;
  voz: typeof VOCES[number];
  familia: string;
  huella: string;
  intencion?: string;
};

export function verificarReservaC(reserva: {
  intencionesComunes: readonly string[];
  controles: readonly ControlC[];
  familiasExpuestas: readonly string[];
  huellasExpuestas: readonly string[];
}) {
  const intenciones = new Set(reserva.intencionesComunes);
  const expuestas = new Set(reserva.familiasExpuestas);
  const huellasExpuestas = new Set(reserva.huellasExpuestas);
  const vistas = new Set<string>();
  const incidencias = new Set<string>();
  const porIntencion = new Map<string, ControlC[]>();
  const porVoz = new Map<string, number>();
  const totalEsperado = 5 * intenciones.size + 80;
  if (intenciones.size < 50 || intenciones.size > 100 || intenciones.has("") ||
      intenciones.size !== reserva.intencionesComunes.length) incidencias.add("inventario_insuficiente_o_invalido");
  if (reserva.controles.length !== totalEsperado) incidencias.add("total_incorrecto");
  for (const control of reserva.controles) {
    if (!control.familia || !/^[0-9a-f]{64}$/.test(control.huella) || !VOCES.includes(control.voz)) {
      incidencias.add("identificacion_invalida");
      continue;
    }
    if (expuestas.has(control.familia)) incidencias.add("familia_expuesta");
    if (huellasExpuestas.has(control.huella)) incidencias.add("pregunta_expuesta");
    if (vistas.has(control.huella)) incidencias.add("huella_repetida");
    vistas.add(control.huella);
    if (CLASES_INTENCION.some(tipo => tipo === control.tipo)) {
      if (!control.intencion || !intenciones.has(control.intencion)) incidencias.add("intencion_incompatible");
      else {
        const filas = porIntencion.get(control.intencion) ?? [];
        filas.push(control);
        porIntencion.set(control.intencion, filas);
      }
    } else if (ADICIONALES.some(tipo => tipo === control.tipo) && control.intencion === undefined) {
      const clave = JSON.stringify([control.voz, control.tipo]);
      porVoz.set(clave, (porVoz.get(clave) ?? 0) + 1);
    } else incidencias.add("control_incompatible");
  }
  for (const intencion of intenciones) {
    const filas = porIntencion.get(intencion) ?? [];
    const parafrasis = filas.filter(c => c.tipo === "parafrasis");
    if (filas.filter(c => c.tipo === "referencia").length !== 1 || parafrasis.length !== 2 ||
        filas.filter(c => c.tipo === "contraste").length !== 2) incidencias.add("controles_por_intencion_incompletos");
    if (new Set(parafrasis.map(c => c.familia)).size !== parafrasis.length ||
        parafrasis.some(c => filas.some(f => f.tipo === "referencia" && c.familia === f.familia))) {
      incidencias.add("familias_de_parafrasis_incompatibles");
    }
  }
  if (VOCES.some(voz => ADICIONALES.some(tipo => porVoz.get(JSON.stringify([voz, tipo])) !== 5))) {
    incidencias.add("controles_por_voz_incompletos");
  }
  return { apta: incidencias.size === 0, intencionesComunes: intenciones.size,
    totalEsperado, total: reserva.controles.length, incidencias: [...incidencias] };
}
