import { DatabaseSync } from "node:sqlite";
const db = new DatabaseSync("/d-data/lectura.sqlite", { readOnly: true });
const tablas = new Set(db.prepare("SELECT name FROM sqlite_master WHERE type='table'").all().map((r) => r.name));
const nombres = ["ejecuciones", "turnos", "entregas", "evaluaciones"];
const conteos = Object.fromEntries(nombres.map((t) => [t, tablas.has(t)
  ? db.prepare("SELECT count(*) AS cantidad FROM \"" + t + "\"").get().cantidad
  : null]));
const integridad = db.prepare("PRAGMA integrity_check").all().map((r) => r.integrity_check);
const fk = db.prepare("PRAGMA foreign_key_check").all();
console.log(JSON.stringify({conteos, integridad, violaciones_fk: fk.length}));
db.close();
