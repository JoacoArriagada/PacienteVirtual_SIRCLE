#!/usr/bin/env python3
"""Resume cortes de una ejecución cerrada de LR y cuantifica tendencias."""
from collections import Counter
import json
from pathlib import Path
from statistics import mean
import sys
from campana import percentile

folder = Path(sys.argv[1])
def records(name):
    path = folder / name
    return [json.loads(line) for line in path.read_text().splitlines() if line] if path.is_file() else []

turns = records("turnos.jsonl")
resources = records("recursos.jsonl")
start = turns[0]["start"]
elapsed = resources[-1]["t"] - start
result = {"elapsed_s": elapsed, "checkpoints": [], "windows": [], "idle": []}


def aggregate(group, label):
    statuses = Counter(r["status"] for r in group)
    selections = Counter()
    for r in group:
        trace = r.get("trace") or {}
        obs = (trace.get("hecho") or {}).get("id")
        if r["status"] == 201:
            selections["correct" if obs == r["expected"] else "other"] += 1
    took = [r["end"] - r["start"] for r in group]
    minutes = (max(r["end"] for r in group) - min(r["start"] for r in group)) / 60
    return {"label": label, "n": len(group), "statuses": dict(statuses), "selected": dict(selections),
            "p_s": [percentile(took, p) for p in (.5, .95, .99)],
            "window_min": minutes, "goodput_per_min": statuses[201] / minutes,
            "crossed": sum(bool(r["foreign_markers"]) for r in group)}


def memory(snapshots):
    samples = []
    for snap in snapshots:
        services = snap["services"]
        infer = services.get("inferencia")
        if infer is None:
            continue
        samples.append((sum(int(mem["memory.current"]) for mem in services.values()) / 2**20,
            int(infer["memory.current"]) / 2**20, infer["memory.stat"].get("anon", 0) / 2**20,
            infer["memory.stat"].get("file", 0) / 2**20))
    return {"samples": len(samples), "columns": ["project_mib", "engine_mib", "engine_anon_mib", "engine_file_mib"],
            "mean": list(map(mean, zip(*samples))), "peak": list(map(max, zip(*samples)))}


for a,b in ((0,900),(900,1800),(1800,2700),(2700,3600)):
    seconds = min(elapsed, b)
    segment = [r for r in turns if a <= r["start"] - start < seconds]
    snapshots = [r for r in resources if a <= r["t"] - start < seconds]
    if segment:
        result["windows"].append({**aggregate(segment, [a, b]), "coverage_s": seconds-a,
                                  "memory": memory(snapshots)})
for seconds in (900, 1800, 3600):
    if elapsed >= seconds:
        selected = [r for r in turns if r["start"] - start < seconds]
        resources_to_cut = [r for r in resources if 0 <= r["t"] - start < seconds]
        if selected:
            result["checkpoints"].append({**aggregate(selected, seconds), "memory": memory(resources_to_cut)})
for label in ("E07-reposo-residente", "E07-descarga-explicita"):
    phase = [snap for snap in resources if snap["phase"] == label]
    if phase:
        result["idle"].append({"phase": label, **memory(phase)})
print(json.dumps(result, ensure_ascii=False, indent=2))
