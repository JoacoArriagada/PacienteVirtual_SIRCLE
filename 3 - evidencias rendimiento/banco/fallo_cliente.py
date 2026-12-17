#!/usr/bin/env python3
"""Fuerza un timeout de lectura y busca el resultado de la misma operación."""
import json
from pathlib import Path
import sys
import threading
import time
from campana import ACTORS, Lab

lab = Lab(sys.argv[1], Path(sys.argv[2]))
lab.wait()
lab.seed(25)
lab.teacher_session()
lab.inspect("antes")
monitor = threading.Thread(target=lab.monitor, daemon=True)
monitor.start()
try:
    user = lab.user(23, 0)
    lab.phase = "E09-timeout-cliente"
    key = "E09-timeout-lectura"
    q = {"texto": ACTORS[0][1] + " PVX0023Z"}
    first = lab.api(user, "/turnos", q, key, timeout=.3)
    pending = lab.api(user, "/turnos", q, key, timeout=2)
    limit = time.monotonic() + 55
    op = pending[1].get("operacion_id")
    final = pending
    while final[0] in (0, 202) and time.monotonic() < limit and not lab.safety.is_set():
        time.sleep(2)
        final = lab.api(user, "/turnos", q, key, timeout=4)
    turn_id = final[1].get("turno_id")
    view = lab.api(user, timeout=5)
    operation = {"first": [first[0], first[1]], "pending": [pending[0], pending[1]],
                 "final": [final[0], final[1]], "operation_id_unchanged": bool(op) and op == final[1].get("operacion_id"),
                 "turn_id": turn_id, "occurrences_in_view": json.dumps(view[1]).count(turn_id) if turn_id else 0,
                 "elapsed_s": final[4] - first[3]}
    lab.record("desconexion.jsonl", operation)
finally:
    lab.stop.set()
    monitor.join(timeout=15)
    lab.inspect("despues")
    lab.save_logs()
    if lab.safety.is_set():
        raise SystemExit("Intervención de la guardia en el motor")
