#!/usr/bin/env python3
"""Exporta CSV y tablas a partir de registros de laboratorio, sin reproducir inferencias."""
import csv
from collections import Counter
from datetime import datetime
import json
from pathlib import Path
import re
import statistics
import sys

root = Path(sys.argv[1] if len(sys.argv) > 1 else "bruto")
out = root.parent
MIB = 1024**2
timeline, by_run = [], {}
brief, engine, stages, resources, runner_intervals, admissions = [], [], [], [], [], []


def read(path):
    if path.is_file():
        return [json.loads(line) for line in path.read_text().splitlines() if line.strip()]
    return []


def average(seq):
    return statistics.mean(seq) if seq else None


def iso_ms(line):
    try:
        return round(datetime.fromisoformat(line.split()[0].replace("Z", "+00:00")).timestamp() * 1000)
    except (ValueError, IndexError):
        return None


def model_log(path):
    slots, tasks, model_records = set(), {}, []
    if not path.is_file():
        return model_records, slots
    rx = re.compile(r"id\s+(\d+)\s+\|\s+task\s+(\d+)\s+\|")
    tok = re.compile(r"(prompt eval time|eval time)\s*=\s*([\d.]+)\s*ms\s*/\s*(\d+)\s*tokens")
    for line in path.read_text().splitlines():
        if "initializing, n_slots" in line:
            match = re.search(r"n_slots = (\d+), n_ctx_slot = (\d+)", line)
            if match:
                slots.add(tuple(map(int, match.groups())))
        ident = rx.search(line)
        if not ident:
            continue
        key = tuple(map(int, ident.groups()))
        t = iso_ms(line)
        if "new prompt" in line:
            length = re.search(r"task.n_tokens = (\d+)", line)
            context = re.search(r"n_ctx_slot = (\d+)", line)
            tasks[key] = {"slot": key[0], "task": key[1], "slot_start_ms": t,
                          "input_tokens_log": int(length[1]) if length else None,
                          "context_log": int(context[1]) if context else None}
        elif "print_timing" in line and key in tasks:
            times = tok.search(line)
            if times:
                prefix = "prefill" if times[1] == "prompt eval time" else "decode"
                tasks[key][prefix + "_ms_log"] = float(times[2])
                tasks[key][prefix + "_tokens_log"] = int(times[3])
        elif "stop processing" in line and key in tasks:
            item = tasks.pop(key)
            item["slot_end_ms"] = t
            model_records.append(item)
    return model_records, slots


def write(name, rows):
    if not rows:
        return
    fields = list(dict.fromkeys(k for row in rows for k in row))
    with (out / name).open("w", newline="") as file:
        csv_writer = csv.DictWriter(file, fieldnames=fields)
        csv_writer.writeheader()
        csv_writer.writerows(rows)


for directory in sorted(p for p in root.iterdir() if p.is_dir()):
    run = directory.name
    logs, slots = model_log(directory / "inferencia.log")
    event_points = [(r[edge], delta) for r in logs
                    for edge, delta in (("slot_start_ms", 1), ("slot_end_ms", -1)) if r[edge] is not None]
    active = peak = 0
    for _, delta in sorted(event_points):
        active += delta
        peak = max(peak, active)
    runner_intervals.extend({"run": run, **log} for log in logs)
    by_run[run] = {"runner_slots_contexts": sorted(slots), "runner_task_overlap_peak": peak, "rows": 0}
    admissions.extend({"run": run, **row} for row in read(directory / "admisiones.jsonl"))
    for stage in read(directory / "resumen.jsonl"):
        status = stage.get("http") or {}
        complete = sum(n for k, n in status.items() if k != "0")
        through = round(60 * complete / stage["window_s"], 3) if stage.get("window_s") else None
        stages.append({"run": run, **stage, "throughput_http_per_min": through})
    for row in read(directory / "turnos.jsonl"):
        trace = row.get("trace") or {}
        inv = trace.get("invocacion") or {}
        begin, end = inv.get("inicio_unix_ms"), inv.get("fin_unix_ms")
        log = {}
        if begin and end:
            matches = [task for task in logs if begin - 20 <= task["slot_start_ms"] <= end and
                       abs(end - task["slot_end_ms"]) < 140]
            if len(matches) == 1:
                log = matches[0]
        observed = (trace.get("hecho") or {}).get("id") or (inv.get("seleccion") or {}).get("hecho_id")
        brief.append({"run": run, "phase": row["phase"], "actor": row["actor"], "student": row["student"],
                      "attempt": row["attempt"], "key": row["request_id"], "operation": trace.get("operacion_id"),
                      "http": row["status"], "latency_ms": round(1000 * (row["end"] - row["start"]), 3),
                      "origin": trace.get("origen"), "expected": row["expected"], "observed": observed,
                      "crossed": bool(row["foreign_markers"]),
                      "motor_ms": inv.get("duracion_motor_ns", 0) / 10**6 if inv else None,
                      "load_ms": inv.get("carga_modelo_ns", 0) / 10**6 if inv.get("carga_modelo_ns") is not None else None,
                      "output_tokens": inv.get("tokens_respuesta"),
                      "chat_wall_ms": end - begin if begin and end else None,
                      "request_to_slot_ms": log["slot_start_ms"] - begin if log and begin else None,
                      "slot_end_to_return_ms": end - log["slot_end_ms"] if log and end else None,
                      "decode_tps_log": round(1000 * log["decode_tokens_log"] / log["decode_ms_log"], 3)
                          if log.get("decode_ms_log") else None, **log})
        by_run[run]["rows"] += 1
    for row in read(directory / "motor.jsonl"):
        p = row["payload"]
        def ms(key):
            return p[key] / 10**6 if isinstance(p.get(key), (int, float)) else None
        engine.append({"run": run, "phase": row["phase"], "label": row["label"], "status": row["status"],
                       "requested_ctx": row["options"]["num_ctx"], "threads": row["options"].get("num_thread"),
                       "keep": row["keep"], "words": row["words"], "latency_ms": 1000 * (row["end"] - row["start"]),
                       "ttft_ms": 1000 * row["ttft_s"] if row["ttft_s"] is not None else None,
                       "tokens_input": p.get("prompt_eval_count"), "tokens_output": p.get("eval_count"),
                       "load_ms": ms("load_duration"), "prefill_ms": ms("prompt_eval_duration"),
                       "decode_ms": ms("eval_duration"), "done_reason": p.get("done_reason"),
                       "decode_tps": p["eval_count"] * 10**9 / p["eval_duration"]
                           if p.get("eval_count") and p.get("eval_duration") else None})
    series = read(directory / "recursos.jsonl")
    grouped = {}
    for snap in series:
        sizes = {name: int(data["memory.current"]) for name, data in snap["services"].items()
                 if data["memory.current"] is not None}
        if sizes:
            timeline.append({"run": run, "phase": snap["phase"], "t": snap["t"],
                             "project_mib": round(sum(sizes.values()) / MIB, 3),
                             "host_available_mib": (snap["host"]["available_kib"] or 0) / 1024,
                             "host_temperature": max(snap["host"]["temperature_c"].values(), default=None),
                             "client_rss_mib": (snap.get("client") or 0) / 1024})
        for name, size in sizes.items():
            data = snap["services"][name]
            grouped.setdefault(name, []).append((snap["t"], size, data))
    for name, samples in grouped.items():
        _, _, last = samples[-1]
        _, _, first = samples[0]
        delta = samples[-1][0] - samples[0][0]
        use = last["cpu.stat"].get("usage_usec", 0) - first["cpu.stat"].get("usage_usec", 0)
        pss = [sum(int(x) for x in re.findall(r"\bPss:(\d+)", " ".join(r["proc"]))) / 1024
               for r in read(directory / "pss.jsonl") if r["service"] == name]
        resources.append({"run": run, "service": name, "samples": len(samples),
            "memory_mean_mib": round(average([size for _, size, _ in samples]) / MIB, 3),
            "memory_peak_mib": round(max(size for _, size, _ in samples) / MIB, 3),
            "anon_peak_mib": round(max(d["memory.stat"].get("anon", 0) for _, _, d in samples)/MIB, 3),
            "file_peak_mib": round(max(d["memory.stat"].get("file", 0) for _, _, d in samples)/MIB, 3),
            "pss_peak_mib": round(max(pss), 3) if pss else None,
            "swap_peak_bytes": max(int(d["memory.swap.current"] or 0) for _, _, d in samples),
            "oom_peak_events": max(d["memory.events"].get("oom", 0) for _, _, d in samples),
            "oom_kills": max(d["memory.events"].get("oom_kill", 0) for _, _, d in samples),
            "cpu_cores_mean": round(use / 10**6 / delta, 3) if delta and use >= 0 else None})
    results = [b for b in brief if b["run"] == run]
    by_run[run].update(http=dict(Counter(r["http"] for r in results)),
                       cross=sum(r["crossed"] for r in results),
                       exact=sum(r["http"] == 201 and r["observed"] == r["expected"] for r in results),
                       linked_to_runner=sum(bool(r.get("slot_start_ms")) for r in results),
                       integridad=read(directory / "integridad.jsonl"))
for name, rows in (("turnos.csv", brief), ("motor.csv", engine), ("fases.csv", stages),
                   ("memoria.csv", resources), ("serie-ram.csv", timeline), ("runner-intervalos.csv", runner_intervals),
                   ("admisiones.csv", admissions)):
    write(name, rows)
(out / "indice-campanas.json").write_text(json.dumps(by_run, ensure_ascii=False, indent=2) + "\n")
