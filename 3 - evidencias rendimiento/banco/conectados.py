#!/usr/bin/env python3
"""Escalera real de sesiones y lecturas por Compose, sin cargar el canal de chat."""
from concurrent.futures import ThreadPoolExecutor
from collections import Counter
from pathlib import Path
import sys
import threading
from campana import LEVELS, Lab, percentile

lab = Lab(sys.argv[1], Path(sys.argv[2]))
lab.wait()
lab.seed(200)
lab.inspect("antes")
thread = threading.Thread(target=lab.monitor, daemon=True)
thread.start()
users = []
try:
    for n in LEVELS:
        if lab.safety.is_set():
            break
        users.extend(lab.user(i + 100, i % 3) for i in range(len(users), n))
        misses = 0
        for repeat in range(2):
            lab.phase = f"lecturas-{n}-r{repeat}"
            gate = threading.Barrier(n)
            def read(user):
                gate.wait(timeout=10)
                status, body, _, began, end = lab.api(user, timeout=12)
                attempt = body.get("intento_id") or (body.get("intento") or {}).get("intento_id")
                return {"id": user.index, "http": status, "attempt": user.attempt,
                        "returned_attempt": attempt, "start": began, "end": end}
            with ThreadPoolExecutor(max_workers=n) as pool:
                rows = list(pool.map(read, users))
            for row in rows:
                lab.record("lecturas.jsonl", {"phase": lab.phase, **row})
            good = sum(r["http"] == 200 for r in rows)
            checks = [r["returned_attempt"] == r["attempt"] for r in rows if r["returned_attempt"]]
            p95 = percentile([r["end"] - r["start"] for r in rows], .95)
            lab.record("escalera.jsonl", {"phase": lab.phase, "connections": n,
                "status": dict(Counter(r["http"] for r in rows)),
                "p95_s": p95, "id_checks": len(checks), "crossed": checks.count(False),
                "chat_requests": 0})
            if good != n or p95 > 1 or checks.count(False):
                misses += 1
        if misses >= 2:
            break
finally:
    lab.stop.set()
    thread.join(timeout=15)
    lab.inspect("despues")
    lab.save_logs()
    if lab.safety.is_set():
        raise SystemExit("Intervención de la guardia en el motor")
