#!/usr/bin/env python3
"""Mide una carga real con reflexión y admisión por temperatura, en una estación."""
import argparse
import json
from pathlib import Path
import threading
import time
from campana import Lab, http, rd
from conversaciones import SPECIAL


def cooling(lab, sensor):
    began = time.monotonic()
    while not lab.safety.is_set() and time.monotonic() - began <= 120:
        value = rd(sensor)
        if value and value.isdigit() and int(value) <= 65000:
            return began, time.monotonic(), int(value) / 1000
        lab.stop.wait(2)
    return None


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("project")
    parser.add_argument("output", type=Path)
    parser.add_argument("earlier", type=Path)
    opts = parser.parse_args()
    lab = Lab(opts.project, opts.output)
    lab.power_guard = True
    sensor = next(path / "temp" for path in Path("/sys/class/thermal").glob("thermal_zone*")
                  if rd(path / "type") == "x86_pkg_temp")
    history = opts.earlier / "turnos.jsonl"
    older = [json.loads(l) for l in history.read_text().splitlines()] if history.is_file() else []
    lab.wait()
    if not older:
        lab.seed(25)
    lab.teacher_session()
    lab.inspect("antes")
    users = [lab.user(actor+19, actor) for actor in range(3)]
    for row in older:
        if row["status"] == 201:
            assert row["attempt"] == users[row["actor"]].attempt
    thread = threading.Thread(target=lab.monitor, daemon=True)
    thread.start()
    rows = []
    began = time.monotonic()
    initial_deadline = began + 3600
    continuation_deadline = initial_deadline + 2100
    cuts = [900, 1800, 3600]
    last = None
    interrupted = None
    try:
        for actor in (1, 2, 0):
            if lab.safety.is_set() or interrupted:
                break
            lab.phase = f"E07-pausada-{actor}"
            existing = [r for r in older if r["actor"] == actor and r["status"] == 201]
            after = list(existing)
            deadline = initial_deadline if actor == 0 else continuation_deadline
            max_turns = 10000 if actor == 0 else 50
            for index in range(len(existing) + 1, max_turns + 1):
                if lab.safety.is_set() or time.monotonic() >= deadline:
                    break
                if last is not None:
                    lab.stop.wait(min(max(0, 12 - (time.monotonic()-last)),
                                      max(0, deadline-time.monotonic())))
                hold = cooling(lab, sensor)
                if hold is None:
                    interrupted = "sin enfriamiento hasta 65 °C en 120 s" if not lab.safety.is_set() else "guardia"
                    break
                sent = time.monotonic()
                if sent >= deadline or lab.safety.is_set():
                    break
                q, exp, target = SPECIAL.get(actor, {}).get(index, (None, None, None))
                if actor == 0 and index % 2 == 0:
                    q, exp = "¿Qué antecedentes de enfermedad conoces en tu familia?", "lr-antecedentes-familiares"
                turn = lab.turn(users[actor], lab.phase, index, q, exp, target=target)
                if not turn:
                    break
                last = time.monotonic()
                after.append(turn)
                rows.append(turn)
                lab.record("progreso.jsonl", {"t": last, "elapsed_s": last-began,
                            "actor": actor, "index": index, "status": turn["status"],
                            "wait_cooling_s": hold[1]-hold[0], "temperature_dispatch_c": hold[2]})
                if index in (1, 5, 10, 20, 30, 50):
                    lab.record("cortes-actor.jsonl", {"actor": actor, "turns": index,
                        "same_attempt": users[actor].attempt, "previous_successes": len(existing),
                        "successes": sum(r["status"] == 201 for r in after)})
                while cuts and last-began >= cuts[0]:
                    target_time = cuts.pop(0)
                    included = [r for r in rows if r["start"]-began < target_time]
                    lab.record("cortes-tiempo.jsonl", {"target_s": target_time, "elapsed_s": last-began,
                        "n": len(included), "ok": sum(r["status"] == 201 for r in included)})
                    lab.summary(f"E07-pausada-corte-{target_time}", included)
                if len(after) > 1 and all(r["status"] != 201 for r in after[-2:]):
                    interrupted = "dos fallos consecutivos"
                    break
            if after:
                lab.summary(f"{lab.phase}-nuevos", after[len(existing):])
        finished = time.monotonic()
        while cuts and finished-began >= cuts[0]:
            target_time = cuts.pop(0)
            included = [r for r in rows if r["start"]-began < target_time]
            lab.record("cortes-tiempo.jsonl", {"target_s": target_time, "elapsed_s": finished-began,
                        "n": len(included), "ok": sum(r["status"] == 201 for r in included)})
            lab.summary(f"E07-pausada-corte-{target_time}", included)
        lab.record("termino.jsonl", {"interrupted": interrupted, "safety": lab.safety.is_set(),
                   "observed_s": time.monotonic()-began, "remaining_checkpoints": cuts})
        lab.summary("E07-pausada-total", rows)
        if not lab.safety.is_set() and not interrupted:
            lab.phase = "E07-reposo-residente"
            lab.stop.wait(30)
            code, running, *_ = http(lab.engine, "/api/ps", timeout=8)
            lab.record("reposo.jsonl", {"phase": lab.phase, "code": code, "models": running})
            lab.phase = "E07-descarga-explicita"
            code, response, *_ = http(lab.engine, "/api/generate",
                                      {"model": "qwen3.5:4b", "keep_alive": 0}, timeout=10)
            lab.stop.wait(15)
            check, running, *_ = http(lab.engine, "/api/ps", timeout=8)
            lab.record("reposo.jsonl", {"phase": lab.phase, "code": code, "response": response,
                                       "code_ps": check, "models": running})
    finally:
        lab.stop.set()
        thread.join(timeout=15)
        lab.inspect("despues")
        lab.verify()
        lab.save_logs()
        if lab.safety.is_set():
            raise SystemExit("Intervención de la guardia de laboratorio")


if __name__ == "__main__":
    main()
