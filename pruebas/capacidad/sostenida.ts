import { ejecutarCalendarioFocal } from "./comparar.ts";
import type { ClienteFocal, OfertaFocal } from "./comparar.ts";

const MINUTO = 60_000;
const PLAZO = 40_000;
type Pregunta = Pick<OfertaFocal, "referencia" | "esperado" | "rutaEsperada"> & { texto: string };
type Actor = Pick<OfertaFocal, "identidad" | "intento" | "sesion" | "revision"> & {
  agente: "lr" | "nannu" | "dan_sparks";
  preguntas: readonly Pregunta[];
};
type Guia = { perfil: "U"; actores: readonly Actor[] }
  | { perfil: "D"; minutos: 15 | 30 | 60; actores: readonly Actor[] };
type ResultadoOferta = Awaited<ReturnType<typeof ejecutarCalendarioFocal>>["resultados"][number];
type Fuente = {
  cliente: ClienteFocal;
  causaDeProteccion(): Promise<string | null>;
  finVerificado(resultado: ResultadoOferta): Promise<boolean>;
};

function validar(guia: Guia) {
  const orden = guia.perfil === "U" ? ["nannu", "dan_sparks", "lr"] : ["lr", "dan_sparks"];
  if (guia.actores.length !== orden.length || guia.actores.some((actor, i) => actor.agente !== orden[i]) ||
      (guia.perfil === "D" && ![15, 30, 60].includes(guia.minutos))) {
    throw new Error("El guion sostenido no corresponde a los actores o a la duración del perfil");
  }
  for (const campo of ["identidad", "intento", "sesion"] as const) {
    const ids = guia.actores.map(actor => actor[campo]);
    const exigeSeparacion = guia.perfil === "D" || campo === "intento";
    if (ids.some(id => !id) || (exigeSeparacion && new Set(ids).size !== orden.length)) {
      throw new Error("El guion sostenido requiere titulares, intentos y sesiones independientes");
    }
  }
  const referencias = new Set<string>();
  for (const actor of guia.actores) {
    if (actor.preguntas.length === 0 || !Number.isSafeInteger(actor.revision) || actor.revision < 0) {
      throw new Error("Faltan preguntas o revisión inicial en el guion sostenido");
    }
    for (const pregunta of actor.preguntas) {
      if (!pregunta.texto.trim() || !pregunta.referencia || referencias.has(pregunta.referencia)) {
        throw new Error("El guion sostenido contiene una pregunta vacía o duplicada");
      }
      referencias.add(pregunta.referencia);
    }
  }
}

export async function ejecutarSostenida(guia: Guia, fuente: Fuente) {
  validar(guia);
  const { cliente } = fuente;
  const t0 = cliente.ahora();
  const duracion = (guia.perfil === "U" ? 60 : guia.minutos) * MINUTO;
  let detencion: string | null = null;
  // Cada operación usa la misma conciliación que el calendario abierto.
  // La fuente entrega al cierre la telemetría completa de la serie.
  const clienteOperacion: ClienteFocal = {
    ahora: () => cliente.ahora(),
    esperar: ms => cliente.esperar(ms),
    solicitar: (sesion, peticion) => cliente.solicitar(sesion, peticion),
    recuperacionVerificada: (sesion, motivo) => cliente.recuperacionVerificada?.(sesion, motivo) ?? Promise.resolve(false),
    pruebaConciliacion: (sesion, respuesta) => cliente.pruebaConciliacion?.(sesion, respuesta) ?? null,
  };

  async function ejecutarActor(actor: Actor, apertura: number, cierre: number, reflexion: number) {
    const resultados: ResultadoOferta[] = [];
    let prevista = apertura;
    let revision = actor.revision;
    let fin = "guion_agotado";
    for (const pregunta of actor.preguntas) {
      if (detencion !== null) { fin = detencion; break; }
      const ahora = cliente.ahora();
      if (ahora < Math.min(prevista, cierre)) await cliente.esperar(Math.min(prevista, cierre) - ahora);
      if (detencion !== null) { fin = detencion; break; }
      if (cliente.ahora() >= cierre) { fin = "corte"; break; }
      if (cliente.ahora() < prevista) { fin = detencion = "reloj_no_verificado"; break; }
      const proteccion = await fuente.causaDeProteccion();
      if (proteccion !== null) detencion ??= proteccion;
      if (detencion !== null) { fin = detencion; break; }
      if (cliente.ahora() >= cierre) { fin = "corte"; break; }
      const { agente, identidad, intento, sesion } = actor;
      const oferta: OfertaFocal = { ...pregunta, agente, identidad, intento, sesion, revision,
        accion: "entrevista", clave: pregunta.referencia, desdeMs: 0, hastaMs: PLAZO };
      const { resultados: [resultado] } = await ejecutarCalendarioFocal(
        { serie: guia.perfil, corteMs: PLAZO, ofertas: [oferta] }, clienteOperacion);
      resultados.push({ ...resultado, programada: prevista });
      if ((resultado.confirmado === null && !resultado.finConciliado && !await fuente.finVerificado(resultado)) ||
          resultado.terminal === null) {
        detencion ??= "fin_sin_acreditar";
        fin = detencion;
        break;
      }
      if (resultado.confirmado !== null) revision = resultado.revisionOfrecida + 1;
      prevista = resultado.terminal + reflexion;
    }
    return { agente: actor.agente, apertura, cierre, resultados, fin, sinEmitir: actor.preguntas.length - resultados.length };
  }

  const actores = [];
  if (guia.perfil === "U") {
    for (const [i, actor] of guia.actores.entries()) {
      actores.push(await ejecutarActor(actor, t0 + i * 20 * MINUTO, t0 + (i + 1) * 20 * MINUTO, 12_000));
    }
  } else {
    actores.push(...await Promise.all(guia.actores.map(actor =>
      ejecutarActor(actor, t0, t0 + duracion, actor.agente === "lr" ? 35_000 : 50_000))));
  }
  const observadoHasta = cliente.ahora();
  const resultados = actores.flatMap(actor => actor.resultados);
  const cortes = [15, 30, 60].filter(minutos => minutos * MINUTO <= duracion).map(minutos => {
    const corte = t0 + minutos * MINUTO;
    return { minutos, corte, alcanzado: observadoHasta >= corte,
      ofrecidas: resultados.filter(r => r.inicio !== null && r.inicio < corte).length,
      confirmadas: resultados.filter(r => r.confirmado !== null && r.confirmado <= corte).length };
  });
  return { perfil: guia.perfil, t0, finOferta: t0 + duracion, observadoHasta, actores, cortes,
    telemetria: await cliente.telemetria?.() ?? null, detencion };
}
