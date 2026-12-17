#!/usr/bin/env python3
"""Dos alumnos en circuito cerrado y una única puerta experimental de despacho."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import sys
import threading
import time
from campana import Lab, percentile, rd
from resistencia_pausada import cooling

lab = Lab(sys.argv[1], Path(sys.argv[2]))
lab.power_guard = True
sensor = next(path / "temp" for path in Path("/sys/class/thermal").glob("thermal_zone*")
              if rd(path / "type") == "x86_pkg_temp")
lab.wait()
lab.teacher_session()
lab.inspect("antes")
lab.phase = "E07-dos-activos"
users = [lab.user(23, 0), lab.user(24, 2)]
samples = []
thread = threading.Thread(target=lab.monitor, daemon=True)
thread.start()
lane = threading.Lock()
stop = threading.Event()
start_barrier = threading.Barrier(2)
start = time.monotonic()
deadline = start + 900
last = 0.0
faults = []


def run(item):
    global last
    user, think = item
    start_barrier.wait(timeout=10)
    for index in range(150):
        arrived = time.monotonic()
        if arrived >= deadline or lab.safety.is_set() or stop.is_set():
            return
        with lane:
            if lab.safety.is_set() or stop.is_set():
                return
            stop.wait(max(0, 4 - (time.monotonic() - last)))
            safe_temperature = cooling(lab, sensor)
            if safe_temperature is None:
                stop.set()
                return
            dispatched = time.monotonic()
            row = lab.turn(user, lab.phase, index)
            last = time.monotonic()
            if row is None:
                return
            trace = row.get("trace") or {}
            decision = (trace.get("hecho") or {}).get("id")
            entry = {"student": user.index, "actor": user.actor, "attempt": user.attempt,
                     "status": row["status"], "exact": decision == row["expected"],
                     "arrive": arrived, "dispatch": dispatched, "end": row["end"],
                     "lat_s": row["end"]-arrived, "wait_s": dispatched-arrived,
                     "temperature_dispatch_c": safe_temperature[2]}
            samples.append(entry)
            lab.record("admisiones.jsonl", entry)
            if row["status"] != 201:
                faults.append(entry)
                if len(faults) >= 2:
                    stop.set()
        stop.wait(min(think, max(0, deadline-time.monotonic())))


try:
    with ThreadPoolExecutor(max_workers=2) as pool:
        list(pool.map(run, zip(users, (35, 50))))
    lab.summary(lab.phase, lab.rows)
    if samples:
        last_confirmed = max(r["end"] for r in samples)
        seconds = max(last_confirmed - start, min(900, time.monotonic()-start))
        p = [.5, .95, .99]
        lab.record("dos-activos.jsonl", {"n": len(samples), "ok": sum(r["status"]==201 for r in samples),
            "quality": sum(r["exact"] for r in samples), "p_s": [percentile([r["lat_s"] for r in samples],v) for v in p],
            "p_wait_s": [percentile([r["wait_s"] for r in samples],v) for v in p],
            "goodput_min": sum(r["status"]==201 for r in samples)*60/seconds,
            "span_s": seconds, "completed_window": time.monotonic()-start>=900,
            "stop_safety": lab.safety.is_set(), "custom_stop": stop.is_set(),
            "reflect_s": {"LR": 35, "Dan": 50}})
finally:
    lab.stop.set()
    thread.join(timeout=15)
    lab.inspect("despues")
    lab.verify()
    lab.save_logs()
    if lab.safety.is_set():
        raise SystemExit("Intervención de la guardia de laboratorio")
