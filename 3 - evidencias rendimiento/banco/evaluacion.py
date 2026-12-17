#!/usr/bin/env python3
"""Exporta la evaluación sintética observada por un docente sin guardar cookies."""
import json
from pathlib import Path
import sys
from campana import Lab, http

lab = Lab(sys.argv[1], Path(sys.argv[2]))
lab.wait()
lab.teacher_session()
source = Path(sys.argv[3])
observations = [json.loads(line) for line in source.read_text().splitlines()]
observed = next(x for row in observations for x in row["body"] if x.get("evaluacion_id"))
ident = observed["evaluacion_id"]
for path in (f"/api/evaluaciones/{ident}", f"/api/evaluaciones/{ident}/traza"):
    status, data, *_ = http(lab.port, path, cookie=lab.teacher, timeout=10)
    lab.record("evaluacion.jsonl", {"path": path, "status": status, "body": data})

if len(sys.argv) > 4:
    source = Path(sys.argv[4])
    for row in (json.loads(line) for line in source.read_text().splitlines()):
        if row["actor"] == 0:
            path = f"/api/intentos/{row['attempt']}/trazas-rechazadas"
            status, data, *_ = http(lab.port, path, cookie=lab.teacher, timeout=10)
            lab.record("contexto-rechazos.jsonl", {"path": path, "status": status, "body": data})
