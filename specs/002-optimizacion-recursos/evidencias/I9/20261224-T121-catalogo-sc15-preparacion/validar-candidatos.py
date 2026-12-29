#!/usr/bin/env python3
"""Verifica anclas del inventario T002 sin exportar pasajes ni usar la partición C."""
import hashlib
import json
from collections import Counter
from pathlib import Path

raw = Path("../archivo-m02/20261217T124202Z-I1-1501dea0/oraculos.json")
data = json.loads(raw.read_text(encoding="utf-8"))
rows = data["candidatos_por_pasaje"]
verified = 0
objectives = set()
case_counts = Counter()
anchors = set()
for row in rows:
    source = Path(row["origen"].replace("datos/medsp1000/", "dataset/medsp1000/"))
    lines = source.read_text(encoding="utf-8").splitlines()
    line = lines[row["linea"] - 1]
    verified += hashlib.sha256(line.encode()).hexdigest() == row["linea_sha256"]
    objectives.add(row["objetivo"])
    case_counts[row["caso"]] += 1
    anchors.add((row["origen"], row["linea"], row["linea_sha256"]))

print(json.dumps({
    "raw_sha256": hashlib.sha256(raw.read_bytes()).hexdigest(),
    "candidate_rows": len(rows),
    "verified_source_lines": verified,
    "distinct_preliminary_objectives": len(objectives),
    "unique_source_anchors": len(anchors),
    "by_case": dict(sorted(case_counts.items())),
}, ensure_ascii=False, indent=2))
