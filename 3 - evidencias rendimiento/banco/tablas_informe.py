#!/usr/bin/env python3
"""Redondea cifras de las tablas del informe. Solo lectura."""
from collections import Counter
import csv
import json
from pathlib import Path
import re
from statistics import median, mean

root = Path(__file__).resolve().parents[1]
raw = root / "bruto"
actor_names = ["LR", "Nannu", "Dan Sparks"]


def read(p):
    return [json.loads(line) for line in p.read_text().splitlines() if line] if p.is_file() else []


def output(headers, items):
    print("| " + " | ".join(headers) + " |")
    print("| " + " | ".join("---" for _ in headers) + " |")
    for row in items:
        print("| " + " | ".join(str(x) for x in row) + " |")
    print()


def dec(n, precision=3):
    return f"{n:.{precision}f}".replace(".", ",") if n is not None else "—"


def distribution(rows):
    phases = [row for row in rows if row.get("n")]
    return [sum(row["n"] for row in phases), sum(row["http"].get("201", 0) for row in phases)]


def display_actors(rows):
    items = []
    for row in rows:
        if row["phase"].startswith("E01-"):
            idx = int(row["phase"].split("-")[1])
            items.append([actor_names[idx], row["n"], row["http"].get("201", 0),
                          *map(dec, row["p_s"]), dec(row["goodput_per_min"])])
    output(["Actor", "n", "201", "p50 s", "p95 s", "p99 s", "201/min"], items)


def display_ladder(rows, group):
    groups = {}
    for row in rows:
        match = re.fullmatch(fr"{group}(?:-(\d+))?-n(\d+)-r(\d+)", row["phase"])
        if not match:
            continue
        idx, n, rep = match.groups()
        key = (actor_names[int(idx)] if idx else "Mixto", int(n))
        groups.setdefault(key, []).append(row)
    items = []
    for (actor, n), reps in groups.items():
        total, oks = distribution(reps)
        counts = "/".join(str(row["http"].get("201", 0)) for row in reps)
        measures = ["/".join(dec(row["p_s"][p]) for row in reps) for p in range(3)]
        good = "/".join(dec(row["goodput_per_min"], 2) for row in reps)
        items.append([actor, n, len(reps), oks, total, *measures, good,
                      "Sí" if total == oks and all(row["p_s"][1] <= 40 and not row["crossed"] for row in reps) and len(reps) >= 2 else "No"])
    output(["Caso", "N", "Réplicas", "201", "Total", "p50 s", "p95 s", "p99 s",
            "201/min", "Pase técnico en réplicas"], items)


def show_direct():
    path = root / "motor.csv"
    if path.is_file():
        with path.open(newline="") as f:
            rows = list(csv.DictReader(f))
        output(["Caso", "Símbolos/palabras", "ctx", "Hilos", "HTTP", "Pared s", "TTFT s", "Entrada",
                "Salida", "Carga s", "Prefill s", "Decode t/s"], [
            [r["label"], r["words"], r["requested_ctx"], r["threads"] or "default", r["status"],
             *[dec(float(r[k])/1000) if r[k] else "—" for k in ("latency_ms", "ttft_ms")],
             r["tokens_input"] or "—", r["tokens_output"] or "—",
             *[dec(float(r[k])/1000) if r[k] else "—" for k in ("load_ms", "prefill_ms")],
             dec(float(r["decode_tps"])) if r["decode_tps"] else "—"]
            for r in rows if r["run"] == "contexto"])


def show_resources():
    items = []
    for p in sorted(raw.glob("*/recursos.jsonl")):
        rows = read(p)
        agg = [sum(int(s["memory.current"] or 0) for s in r["services"].values()) / 2**20
               for r in rows if r["services"]]
        host = [r["host"]["available_kib"] / 1024 for r in rows if r["host"]["available_kib"] is not None]
        temp = [t for r in rows for t in r["host"]["temperature_c"].values()]
        services = [s for r in rows for s in r["services"].values()]
        alarms = [alarm for r in rows for alarm in r["alarms"]]
        if agg:
            items.append([p.parent.name, len(rows), dec(mean(agg), 1), dec(max(agg), 1),
                          dec(min(host), 1), dec(max(temp), 0) if temp else "—",
                          max(int(s["memory.swap.current"] or 0) for s in services),
                          max(s["memory.events"].get("oom_kill", 0) for s in services),
                          ", ".join(alarms) or "0"])
    output(["Campaña", "Muestras", "Media total MiB", "Pico total MiB", "Host mín. disponible MiB",
            "Temp. máx. °C", "Pico swap B", "OOM kill", "Alarmas"], items)


def show_endurance():
    folder = raw / "resistencia-3600"
    rows = read(folder / "turnos.jsonl")
    items = []
    for n in (1, 5, 10, 20, 30, 50):
        subset = rows[:n]
        if len(subset) != n:
            continue
        status = Counter(r["status"] for r in subset)
        latencies = [r["end"] - r["start"] for r in subset]
        successes = [r for r in subset if r["status"] == 201]
        exact = sum((r.get("trace") or {}).get("hecho", {}).get("id") == r["expected"] for r in successes)
        items.append([n, status[201], exact, dec(median(latencies)), dec(max(latencies)),
                      dec(subset[-1]["end"] - subset[0]["start"])])
    output(["Corte LR", "201", "Hechos exactos", "Mediana s", "Máx. s", "Pared acumulada s"], items)


if __name__ == "__main__":
    rows = read(raw / "concurrencia-real" / "resumen.jsonl")
    print("E01")
    display_actors(rows)
    for stage in ("E02", "E03"):
        print(stage)
        display_ladder(rows, stage)
    print("E05")
    show_direct()
    print("Recursos")
    show_resources()
    print("E07")
    show_endurance()
