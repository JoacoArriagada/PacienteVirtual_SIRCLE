#!/usr/bin/env python3
"""Replace generated 128-bit operation/sample identifiers with stable opaque refs."""

from __future__ import annotations

import hashlib
import csv
import json
import re
from pathlib import Path


ROOT = Path(__file__).resolve().parent
TOKEN = re.compile(r"(?<![0-9a-fA-F])[0-9a-fA-F]{32}(?![0-9a-fA-F])")
mapping: dict[str, str] = {}
counts: dict[str, int] = {}


def opaque(match: re.Match[str]) -> str:
    value = match.group(0).lower()
    if value not in mapping:
        digest = hashlib.sha256(value.encode("ascii")).hexdigest()[:16]
        mapping[value] = f"ref-{digest}"
    return mapping[value]


for name in ("medicion.json", "observador.txt"):
    path = ROOT / name
    content = path.read_text(encoding="utf-8")
    sanitized, count = TOKEN.subn(opaque, content)
    path.write_text(sanitized, encoding="utf-8")
    counts[name] = count

with (ROOT / "metricas.csv").open(encoding="utf-8", newline="") as handle:
    metricas = list(csv.DictReader(handle))

if len(metricas) != 75:
    raise SystemExit(f"CSV: se esperaban 75 filas, se encontraron {len(metricas)}")
if not all(row["cpu_sqlite_atribuible_usec"].isdigit() for row in metricas):
    raise SystemExit("CSV: CPU SQLite no atribuida en alguna fila")
if not all(row["copias_bytes"] == "" and row["sondeos_internos_sqlite"] == "" for row in metricas):
    raise SystemExit("CSV: las ausencias de copias o sondeos cambiaron")

for name in ("medicion.json", "observador.txt"):
    if TOKEN.search((ROOT / name).read_text(encoding="utf-8")):
        raise SystemExit(f"{name}: quedó un identificador hexadecimal sin sanear")

informe = {
    "archivos_saneados": counts,
    "referencias_reemplazadas_unicas": len(mapping),
    "regla": "cada token hexadecimal de 32 caracteres se sustituye por ref- + SHA-256(token)[0:16]; la sustitución es estable entre archivos",
    "csv": {
        "filas": len(metricas),
        "cpu_sqlite_atribuible_completa": True,
        "copias_bytes_ausente_en_todas": True,
        "sondeos_internos_sqlite_ausente_en_todas": True,
    },
}
(ROOT / "sanitizacion.json").write_text(
    json.dumps(informe, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
)
print(json.dumps(informe, ensure_ascii=False, sort_keys=True))

