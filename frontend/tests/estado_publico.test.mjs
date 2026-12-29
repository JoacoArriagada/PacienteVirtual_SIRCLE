import assert from "node:assert/strict";
import test from "node:test";
import { accionSeguraDisponibilidad, inferenciaDisponible, textoEstadoPublico } from "../src/app/disponibilidad.ts";

test("el estado público traduce todos los bloqueos a acciones seguras", () => {
  const motivos = [
    "base_no_disponible", "sensores_sin_verificar", "margen_ram", "temperatura", "alimentacion",
    "intercambio_u_oom", "presion_memoria", "cuota_inferencia", "espera_termica", "calibracion_pendiente",
    "recalibracion_requerida", "conciliacion_pendiente", "ensayo_restringido", "proteccion_activa", "motor_no_verificado",
  ];
  const respaldo = accionSeguraDisponibilidad("motivo_nuevo");
  for (const motivo of motivos) {
    const mensaje = accionSeguraDisponibilidad(motivo);
    assert.notEqual(mensaje, respaldo, `falta una acción pública para ${motivo}`);
  }
  assert.match(accionSeguraDisponibilidad("base_no_disponible"), /No confirmes ni reenvíes/);
  assert.match(accionSeguraDisponibilidad("conciliacion_pendiente"), /concilia.*antes de volver a enviar/i);
  assert.equal(accionSeguraDisponibilidad("motor_no_verificado", "Motor aún cargando."), "Motor aún cargando.");
});

test("un motivo desconocido mantiene protegido el despacho y no concede permiso", () => {
  assert.match(accionSeguraDisponibilidad("motivo_nuevo"), /despacho está protegido/);
});

test("el estado comunica continuidad segura según la disponibilidad de SQLite", () => {
  assert.match(textoEstadoPublico(true, "sensores_sin_verificar"), /Puedes continuar con las actividades disponibles/);
  assert.match(textoEstadoPublico(false, "base_no_disponible"), /No envíes cambios hasta confirmar/);
  assert.doesNotMatch(textoEstadoPublico(false, "base_no_disponible"), /Puedes continuar/);
});

test("el diálogo solo declara inferencia disponible con permiso explícito de despacho", () => {
  assert.equal(inferenciaDisponible(true, true), true);
  assert.equal(inferenciaDisponible(true, false), false);
  assert.equal(inferenciaDisponible(true, undefined), false);
  assert.equal(inferenciaDisponible(false, true), false);
});
