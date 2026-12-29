import { ejecutarCalendarioFocal } from "./comparar.ts";
import type { Calendario, ClienteFocal, OfertaFocal } from "./comparar.ts";

const ESCALONES = ["rafaga-4", "activos-20", "sesiones-mixtas", "rafaga-100"] as const;
type Escalon = typeof ESCALONES[number];
type Resultado = Awaited<ReturnType<typeof ejecutarCalendarioFocal>>;
type GuiaX = Record<Escalon, Calendario[]>;

function validarEscalon(escalon: Escalon, series: readonly Calendario[]) {
  if (series.length !== (escalon === "rafaga-4" ? 10 : 1)) throw new Error("Cantidad de series X incorrecta");
  const actores = escalon === "rafaga-4" ? 4 : escalon === "activos-20" ? 20 : 100;
  const vinculados = new Map<string, OfertaFocal>();
  for (const calendario of series) {
    const { ofertas, corteMs } = calendario;
    if (calendario.serie !== "X" || new Set(ofertas.map(o => o.identidad)).size !== actores ||
        new Set(ofertas.map(o => o.sesion)).size !== actores || new Set(ofertas.map(o => o.intento)).size !== actores) {
      throw new Error(`Titulares, sesiones o intentos incompatibles con X ${escalon}`);
    }
    for (const oferta of ofertas) {
      const previa = vinculados.get(oferta.identidad);
      if (previa && (previa.sesion !== oferta.sesion || previa.intento !== oferta.intento || previa.agente !== oferta.agente)) {
        throw new Error("Una identidad X cambió de sesión o intento dentro del escalón");
      }
      vinculados.set(oferta.identidad, oferta);
    }
    if (escalon !== "activos-20" && (ofertas.length !== actores || ofertas.some(o => o.desdeMs !== 0))) {
      throw new Error("La ráfaga y las sesiones mixtas X requieren ofertas simultáneas");
    }
    if (escalon === "rafaga-4" || escalon === "rafaga-100") {
      if (ofertas.some(o => o.accion !== "entrevista" || o.rutaEsperada !== "contextual")) {
        throw new Error("La ráfaga X requiere preguntas contextuales");
      }
    } else if (escalon === "sesiones-mixtas") {
      for (const clase of ["lectura", "medicion", "entrevista", "entrega"]) {
        if (ofertas.filter(o => o.accion === clase).length !== 25) throw new Error("X mixto requiere 25 ofertas por clase");
      }
    } else {
      if (corteMs < 900_000 || ofertas.some(o => o.desdeMs >= 900_000)) {
        throw new Error("X veinte activos requiere corte de oferta a 900 s y drenaje");
      }
      for (let tramo = 0; tramo < 3; tramo++) {
        const activos = ofertas.filter(o => Math.floor(o.desdeMs / 300_000) === tramo);
        if (new Set(activos.map(o => o.identidad)).size !== actores) {
          throw new Error("Los veinte actores deben tener oferta en los tres tramos de X");
        }
      }
    }
  }
  if (vinculados.size !== actores) throw new Error("X cambió la población entre ráfagas");
}

type FuenteX = {
  restaurar(escalon: Escalon): Promise<{ copia: string; cliente: ClienteFocal }>;
  causaDeProteccion(): Promise<string | null>;
  drenarYConciliar(escalon: Escalon, resultado: Resultado): Promise<boolean>;
};

export async function ejecutarExploracionX(guia: GuiaX, modo: "doble" | "motor_real", fuente: FuenteX) {
  for (const escalon of ESCALONES) validarEscalon(escalon, guia[escalon]);
  const copias = new Set<string>();
  const niveles = [];
  let motivo: string | null = null;
  let etapa: Escalon | null = null;
  for (const escalon of ESCALONES) {
    motivo ??= await fuente.causaDeProteccion();
    if (motivo !== null) {
      etapa ??= escalon;
      niveles.push({ escalon, estado: "omitido" as const, motivo, resultados: [], ofertasNoEmitidas:
        guia[escalon].reduce((n, serie) => n + serie.ofertas.length, 0) });
      continue;
    }
    const { copia, cliente } = await fuente.restaurar(escalon);
    if (!copia || copias.has(copia)) throw new Error("Cada escalón X requiere una restauración independiente");
    copias.add(copia);
    const resultados: Resultado[] = [];
    const revisiones = new Map<string, number>();
    for (const serie of guia[escalon]) {
      motivo = await fuente.causaDeProteccion();
      if (motivo !== null) break;
      const referencias = new Set(serie.ofertas.map(o => o.referencia));
      const calendario = { ...serie, ofertas: serie.ofertas.map(o => ({
        ...o, revision: revisiones.get(o.intento) ?? o.revision,
      })) };
      const resultado = await ejecutarCalendarioFocal(calendario, {
        ...cliente,
        ...(cliente.telemetria ? { telemetria: async () => {
          const muestra = await cliente.telemetria!();
          return { ...muestra, eventos: muestra.eventos.filter(e => referencias.has(e.operacion)) };
        } } : {}),
      });
      resultados.push(resultado);
      for (const r of resultado.resultados) {
        if (r.accion === "entrevista" && r.confirmado !== null) revisiones.set(r.intento, r.revisionOfrecida + 1);
      }
      if (!await fuente.drenarYConciliar(escalon, resultado)) {
        motivo = "operaciones_sin_conciliar";
        break;
      }
      motivo = await fuente.causaDeProteccion();
      if (motivo !== null) break;
    }
    if (motivo !== null) etapa = escalon;
    const ofertasNoEmitidas = guia[escalon].slice(resultados.length).reduce((n, serie) => n + serie.ofertas.length, 0)
      + resultados.reduce((n, r) => n + r.resultados.filter(o => o.inicio === null).length, 0);
    niveles.push({ escalon, estado: motivo === null ? "ejecutado" as const : "interrumpido" as const,
      motivo, resultados, ofertasNoEmitidas });
  }
  return { perfil: "X" as const, modo, etapa, niveles };
}
