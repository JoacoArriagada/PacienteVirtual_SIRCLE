import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import test from "node:test";
import { cotejarContextoL, verificarReservaC } from "./oraculos.ts";
import type { ControlC } from "./oraculos.ts";

const temprano = { origen: "turno-a", version: "1", voz: "LR", fase: "inicio",
  polaridad: "positiva", momento: "antecedente", proposito: "inicio del síntoma" };
const alternativo = { ...temprano, origen: "turno-b" };
const negacion = { ...temprano, origen: "turno-n", polaridad: "negativa", proposito: "negación posterior" };
const otro = { ...temprano, voz: "Dan" };

test("L distingue alternativas equivalentes, negaciones, duplicados y apoyos", () => {
  const grupos = [
    { id: "inicio", indispensable: true, alternativas: [temprano, alternativo] },
    { id: "negacion", indispensable: true, alternativas: [negacion] },
    { id: "apoyo", indispensable: false, alternativas: [{ ...temprano, proposito: "voz" }] },
  ];
  const exacto = cotejarContextoL(grupos, [alternativo, negacion], []);
  assert.equal(exacto.estado, "cumple");
  assert.deepEqual(exacto.cubiertos, ["inicio", "negacion"]);
  const incompleto = cotejarContextoL(grupos, [alternativo, temprano, otro], ["turno-n"]);
  assert.equal(incompleto.estado, "incumple");
  assert.deepEqual(incompleto.ausentes, ["negacion"]);
  assert.deepEqual(incompleto.redundantes, [temprano]);
  assert.deepEqual(incompleto.innecesarios, [otro]);
  assert.deepEqual(incompleto.recortes, ["turno-n"]);
  assert.throws(() => cotejarContextoL([...grupos, { ...grupos[0], id: "repetido" }], [], []), /más de un grupo/);
});

function reserva(n: number) {
  const intencionesComunes = Array.from({ length: n }, (_, i) => "intencion-" + i);
  const voces = ["LR", "Dan", "Nannu", "Acompañante"] as const;
  const control = (tipo: ControlC["tipo"], voz: ControlC["voz"], id: string, intencion?: string): ControlC => ({
    tipo, voz, familia: id, huella: createHash("sha256").update(id).digest("hex"), intencion,
  });
  const controles = intencionesComunes.flatMap(intencion => [
    control("referencia", "LR", intencion + "-ref", intencion),
    control("parafrasis", "LR", intencion + "-p1", intencion),
    control("parafrasis", "LR", intencion + "-p2", intencion),
    control("contraste", "LR", intencion + "-c1", intencion),
    control("contraste", "LR", intencion + "-c2", intencion),
  ]);
  for (const voz of voces) {
    for (const tipo of ["contextual", "ambigua", "compuesta", "fuera_de_alcance"] as const) {
      for (let n = 0; n < 5; n++) controles.push(control(tipo, voz, voz + "-" + tipo + n));
    }
  }
  return { intencionesComunes, controles, familiasExpuestas: ["desarrollo"], huellasExpuestas: [] };
}

test("C exige 5N + 80, las cuatro voces y familias de paráfrasis inéditas", () => {
  assert.equal(verificarReservaC(reserva(50)).apta, true);
  assert.equal(verificarReservaC(reserva(49)).apta, false);
  const contaminada = reserva(50);
  contaminada.familiasExpuestas.push(contaminada.controles[1].familia);
  contaminada.controles[2].familia = contaminada.controles[1].familia;
  contaminada.huellasExpuestas.push(contaminada.controles[3].huella);
  assert.deepEqual(verificarReservaC(contaminada).incidencias, [
    "familia_expuesta", "pregunta_expuesta", "familias_de_parafrasis_incompatibles",
  ]);
  const desbalanceada = reserva(51);
  desbalanceada.controles.at(-1)!.voz = "LR";
  assert.deepEqual(verificarReservaC(desbalanceada).incidencias, ["controles_por_voz_incompletos"]);
  desbalanceada.controles.pop();
  assert.ok(verificarReservaC(desbalanceada).incidencias.includes("total_incorrecto"));
});

test("C rechaza repeticiones ocultas por otra voz o intención ajena al inventario", () => {
  const incompleta = reserva(50);
  incompleta.controles[0].huella = incompleta.controles.at(-1)!.huella;
  incompleta.controles[1].intencion = "fuera-del-inventario";
  assert.deepEqual(new Set(verificarReservaC(incompleta).incidencias), new Set([
    "huella_repetida", "intencion_incompatible", "controles_por_intencion_incompletos",
  ]));
});
