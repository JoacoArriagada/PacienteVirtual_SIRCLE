import assert from "node:assert/strict";
import { test } from "node:test";
import { textoDemora } from "../src/modules/devolucion/demora.ts";

test("el listado docente distingue una demora estimada de un plazo verificado", () => {
  assert.equal(textoDemora(false, true), " · Demora posible (recepción aproximada)");
  assert.equal(textoDemora(true, true), " · Fuera de plazo");
  assert.equal(textoDemora(false, false), undefined);
  assert.equal(textoDemora(true, false), undefined);
});
