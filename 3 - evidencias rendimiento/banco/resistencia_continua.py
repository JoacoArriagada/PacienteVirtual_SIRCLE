#!/usr/bin/env python3
"""Ventana de una hora con una sola conversación activa a la vez."""
import argparse
from pathlib import Path
import threading
import time
from campana import ACTORS, Lab, http
from conversaciones import SPECIAL

parser = argparse.ArgumentParser()
parser.add_argument("project")
parser.add_argument("output", type=Path)
parser.add_argument("--duration", type=int, default=3600)
args = parser.parse_args()
lab = Lab(args.project, args.output)
lab.power_guard = True
lab.wait()
lab.seed(25)
lab.teacher_session()
lab.inspect("antes")
users = [lab.user(i + 19, i) for i in range(3)]
guard = threading.Thread(target=lab.monitor, daemon=True)
guard.start()
rows = []
first = time.monotonic()
deadline = first + args.duration
cuts = [i for i in (900, 1800, 3600) if i <= args.duration]
oracles = {**SPECIAL, 0: {
    10: ("Retomando los antecedentes que me contaste, ¿qué enfermedades conoces en tu familia biológica?", "lr-antecedentes-familiares", None),
    20: ("Respecto de la falta de aire que mencionaste, ¿cuándo comenzó?", "lr-inicio", None),
}}
try:
    for actor in (1, 2, 0):
        lab.phase = f"E07-AC-actor-{actor}"
        batch = []
        total_turns = 50 if actor != 0 else 10000
        for index in range(1, total_turns + 1):
            if lab.safety.is_set() or time.monotonic() >= deadline:
                break
            default = (None, None, None)
            if actor == 0 and index % 2 == 0:
                default = ("¿Qué antecedentes de enfermedad conoces en tu familia?", "lr-antecedentes-familiares", None)
            question, expected, target = oracles[actor].get(index, default)
            row = lab.turn(users[actor], lab.phase, index, question, expected, target=target)
            if not row:
                break
            rows.append(row)
            batch.append(row)
            lab.record("resistencia-progreso.jsonl", {"total": len(rows), "actor": actor,
                "actor_turn": index, "t": time.monotonic(), "elapsed_s": time.monotonic()-first,
                "status": row["status"]})
            if index in (1, 5, 10, 20, 30, 50):
                lab.summary(f"{lab.phase}-corte-{index}", batch)
            if len(batch) > 1 and all(r["status"] != 201 for r in batch[-2:]):
                lab.record("incidente.jsonl", {"reason": "dos fallos consecutivos", "actor": actor})
                break
            lab.stop.wait(min(4, max(0, deadline - time.monotonic())))
            elapsed = time.monotonic() - first
            while cuts and elapsed >= cuts[0]:
                target = cuts.pop(0)
                lab.record("resistencia-cortes.jsonl", {"target_s": target, "elapsed_s": elapsed,
                           "n": len(rows), "ok": sum(r["status"] == 201 for r in rows)})
                lab.summary(f"E07-AC-corte-{target}", rows)
        if batch:
            lab.summary(lab.phase, batch)
    lab.summary("E07-AC-total", rows)
    if not lab.safety.is_set():
        lab.phase = "E07-reposo-residente"
        lab.stop.wait(30)
        resident = http(lab.engine, "/api/ps", timeout=8)
        lab.record("reposo.jsonl", {"phase": lab.phase, "status": resident[0], "models": resident[1]})
        lab.phase = "E07-descarga-explicita"
        unload = http(lab.engine, "/api/generate",
                      {"model": "qwen3.5:4b", "keep_alive": 0, "stream": False}, timeout=12)
        lab.stop.wait(16)
        after = http(lab.engine, "/api/ps", timeout=8)
        lab.record("reposo.jsonl", {"phase": lab.phase, "status": unload[0],
                                   "payload": unload[1], "ps_status": after[0], "models": after[1]})
finally:
    lab.stop.set()
    guard.join(timeout=15)
    lab.inspect("despues")
    lab.verify()
    lab.save_logs()
    if lab.safety.is_set():
        raise SystemExit("Intervención del monitor")
