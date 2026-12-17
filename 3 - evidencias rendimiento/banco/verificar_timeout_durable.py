#!/usr/bin/env python3
"""Reconciliación posterior, con los volúmenes sintéticos montados en solo lectura."""
from contextlib import closing, contextmanager
import json
from pathlib import Path
import sqlite3
import subprocess
from tempfile import TemporaryDirectory


@contextmanager
def snapshot(project):
    if project not in ("sircle-rend26-8g", "sircle-rend26-8g-e07"):
        raise ValueError("El volumen debe pertenecer a las campañas de laboratorio")
    with TemporaryDirectory(prefix="sircle-rend-verify-") as directory:
        file = Path(directory) / "sintetica.sqlite"
        with file.open("wb") as save:
            subprocess.run(["docker", "run", "--rm", "--pull", "never", "--network", "none",
                            "--memory", "256m", "--memory-swap", "256m",
                            "--mount", f"type=volume,source={project}_laboratorio-datos,target=/verificar,readonly",
                            "--entrypoint", "/bin/cat", "sircle-rend26-backend:ee733de",
                            "/verificar/sircle.sqlite"], stdout=save, check=True)
        with closing(sqlite3.connect(f"file:{file}?mode=ro", uri=True)) as db:
            yield db


def integrity(db):
    return {"integrity": db.execute("PRAGMA integrity_check").fetchall(),
            "fk": db.execute("PRAGMA foreign_key_check").fetchall()}


def export(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n")


root = Path(__file__).resolve().parents[1]
folder = root / "bruto" / "timeout-cliente"
observation = json.loads((folder / "desconexion.jsonl").read_text())
turn_id = observation["turn_id"]
with snapshot("sircle-rend26-8g") as db:
    turns = db.execute("SELECT COUNT(*) FROM turnos WHERE id=? AND intento_id=?",
                       (turn_id, observation["final"][1]["intento_id"])).fetchone()[0]
    operations = db.execute("SELECT COUNT(*) FROM operaciones WHERE clave=?",
                            ("E09-timeout-lectura",)).fetchone()[0]
    record = {"turn_id": turn_id, "turns": turns, "operation_rows": operations, **integrity(db)}
export(folder / "durable.json", record)
assert turns == operations == 1 and record["integrity"] == [("ok",)] and not record["fk"], record

folder = root / "bruto" / "resistencia-3600"
confirmations = {row["body"]["turno_id"] for row in map(json.loads, (folder / "turnos.jsonl").read_text().splitlines())
                 if row["status"] == 201}
with snapshot("sircle-rend26-8g-e07") as db:
    all_turns = db.execute("SELECT id,intento_id,orden,operacion_id,agente,pregunta FROM turnos ORDER BY orden").fetchall()
    extra = [{"id": t[0], "attempt": t[1], "sequence": t[2], "operation": t[3],
              "actor": t[4], "question": t[5]} for t in all_turns if t[0] not in confirmations]
    record = {"http_confirmations": len(confirmations), "sqlite_turns": len(all_turns),
              "additional_durable": extra, "missing": sorted(confirmations - {t[0] for t in all_turns}),
              **integrity(db)}
export(folder / "reconciliacion-final.json", record)
assert not record["missing"] and record["integrity"] == [("ok",)] and not record["fk"], record
