#!/usr/bin/env python3
"""Verifica y resume conversación retomada, giro de actor y guardas de energía."""
from collections import Counter
from math import ceil
import json
from pathlib import Path
from statistics import mean
import sys

root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("bruto")
run = root / "resistencia-pausada"


def load(path):
    return [json.loads(line) for line in path.read_text().splitlines() if line] if path.is_file() else []


def quantile(values, prob):
    ordered = sorted(values)
    return round(ordered[ceil(prob * len(ordered)) - 1], 3) if ordered else None


def summary(rows):
    correct = [r for r in rows if r["status"] == 201 and
               (((r.get("trace") or {}).get("hecho") or {}).get("id") == r["expected"])]
    return {"n": len(rows), "codes": dict(Counter(r["status"] for r in rows)),
            "expected_fact": len(correct), "wrong_attempt": sum(r["status"] == 201 and
                 r["body"].get("intento_id") != r["attempt"] for r in rows),
            "foreign_markers": sum(bool(r["foreign_markers"]) for r in rows),
            "p_s": [quantile([r["end"] - r["start"] for r in rows], p) for p in (.5,.95,.99)]}


past = [row for row in load(root / "resistencia-ac2" / "turnos.jsonl") if row["status"] == 201]
current = load(run / "turnos.jsonl")
resources = load(run / "recursos.jsonl")
progress = load(run / "progreso.jsonl")
phases = load(run / "resumen.jsonl")
log = {}
books = {}
for actor in (0, 1, 2):
    present = [row for row in current if row["actor"] == actor]
    older = [row for row in past if row["actor"] == actor]
    combined = older + present
    log[str(actor)] = {"new": summary(present), "prior": summary(older),
                       "attempts": sorted({item["attempt"] for item in combined})}
    books[str(actor)] = {
        str(n): {"confirmed": sum(r["status"] == 201 for r in combined[:n]),
                 "new_requests_at_cut": max(0, n-len(older)),
                 "whole_sequence": summary(combined[:n])}
        for n in (1, 5, 10, 20, 30, 50) if len(combined) >= n
    }
site = [r for r in resources if r["services"]]
totals = [sum(int(x["memory.current"]) for x in r["services"].values()) / 2**20 for r in site]
temperatures = [v for r in resources for v in r["host"]["temperature_c"].values()]
batteries = [int(r["host"]["power"]["battery_pct"]) for r in resources if r["host"].get("power", {}).get("battery_pct")]
phases_quality = {}
if current:
    origin = current[0]["start"]
    for time_cut in (900, 1800, 3600):
        if any(f["phase"] == f"E07-pausada-corte-{time_cut}" for f in phases):
            strata = [row for row in current if row["start"] - origin < time_cut]
            phases_quality[str(time_cut)] = summary(strata)
print(json.dumps({"new": summary(current), "actors": log, "cuts_actor": books,
    "cuts_quality": phases_quality,
    "thermal": {"max_c": max(temperatures, default=None),
                "max_dispatch_c": max((r["temperature_dispatch_c"] for r in progress), default=None),
                "longest_cooling_s": max((r["wait_cooling_s"] for r in progress), default=None),
                "battery_first_last": [batteries[0], batteries[-1]] if batteries else [],
                "alarms": [x for r in resources for x in r["alarms"]]},
    "memory": {"n": len(totals), "mean_mib": mean(totals) if totals else None, "peak_mib": max(totals, default=None)},
    "end": load(run / "termino.jsonl"), "cuts": load(run / "cortes-tiempo.jsonl"),
    "integrity": load(run / "integridad.jsonl"), "reposo": load(run / "reposo.jsonl")}, indent=2, ensure_ascii=False))
