#!/usr/bin/env python3
"""Banco para instancias Docker sircle-rend26-* con datos sintéticos."""
import argparse
from collections import Counter, namedtuple
from concurrent.futures import ThreadPoolExecutor
from contextlib import closing
import http.client as http_client
import json
from math import ceil
from pathlib import Path
import re
import sqlite3
import subprocess
import tempfile
import threading
import time

MODEL = "qwen3.5:4b"
DIGEST = "d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04"
LEVELS = (1, 2, 3, 5, 10, 15, 20, 30, 50, 75, 100)
DB = "/var/lib/sircle/sircle.sqlite"
ACTORS = [
    ("lr-ensayo", "¿Cuándo comenzó a faltarte el aire?", "lr-inicio", {}),
    ("nannu-ensayo", "¿Te duele el pecho cuando respiras?", "p02-dolor", {"destinatario": "Nannu"}),
    ("dan-ensayo", "¿Cuándo comenzó a faltarle el aire?", "p03-inicio", {"destinatario": "Dan Sparks"}),
]
User = namedtuple("User", "index actor name cookie attempt")
MARK = re.compile(r"PVX[0-9]{4}Z")
SERVICE = ("inferencia", "backend", "frontend", "sqlite-init")


def docker(*args, check=True):
    proc = subprocess.run(["docker", *args], check=check, capture_output=True, text=True, timeout=90)
    return proc.stdout


def http(port, path, data=None, cookie=None, key=None, method=None, timeout=510):
    headers = {"Content-Type": "application/json"}
    if cookie:
        headers["Cookie"] = cookie
    if key:
        headers["Idempotency-Key"] = key
    began = time.monotonic()
    with closing(http_client.HTTPConnection("127.0.0.1", port, timeout=timeout)) as conn:
        try:
            conn.request(method or ("POST" if data is not None else "GET"), path,
                         None if data is None else json.dumps(data), headers)
            resp = conn.getresponse()
            body = resp.read()
            try:
                value = json.loads(body)
            except ValueError:
                value = {"body": body.decode(errors="replace")[:1500]}
            return resp.status, value, resp.getheader("Set-Cookie"), began, time.monotonic()
        except (OSError, http_client.HTTPException) as exc:
            return 0, {"error": str(exc)}, None, began, time.monotonic()


def kv(path):
    try:
        return {k.rstrip(":"): int(v.split()[0]) for k, v in
                (row.split(maxsplit=1) for row in path.read_text().splitlines())
                if v.split()[0].isdigit()}
    except (OSError, ValueError):
        return {}


def rd(path):
    try:
        return path.read_text().strip()
    except OSError:
        return None


def cgroup(pid, cid):
    group = rd(Path(f"/proc/{pid}/cgroup"))
    if group:
        for line in group.splitlines():
            if line.startswith("0::"):
                actual = Path("/sys/fs/cgroup") / line[3:].lstrip("/")
                if (actual / "memory.current").exists():
                    return actual
    candidates = [Path("/sys/fs/cgroup/system.slice") / f"docker-{cid}.scope",
                  Path("/sys/fs/cgroup/docker") / cid]
    return next((path for path in candidates if (path / "memory.current").exists()), None)


def percentile(seq, p):
    return round(sorted(seq)[ceil(p * len(seq)) - 1], 3) if seq else None


class Lab:
    def __init__(self, project, out):
        if not re.fullmatch(r"sircle-rend26-[a-z0-9-]+", project):
            raise ValueError("Solo proyectos experimentales sircle-rend26-*")
        self.project, self.out = project, out
        self.out.mkdir(parents=True)
        self.lock = threading.Lock()
        self.stop = threading.Event()
        self.safety = threading.Event()
        self.cgroups = {}
        self.phase = "preparacion"
        self.rows, self.probes = [], []
        self.teacher = None
        self.power_guard = False
        self.port = self.port_for("frontend", "8080/tcp")
        self.engine = self.port_for("inferencia", "11434/tcp")

    def name(self, service):
        return f"{self.project}-{service}-1"

    def port_for(self, service, port):
        return int(docker("port", self.name(service), port).strip().rsplit(":", 1)[1])

    def record(self, filename, obj):
        with self.lock, (self.out / filename).open("a") as dest:
            dest.write(json.dumps(obj, ensure_ascii=False) + "\n")

    def inspect(self, label):
        limits = {}
        for service in SERVICE:
            obj, = json.loads(docker("inspect", self.name(service)))
            conf = obj["HostConfig"]
            state = obj["State"]
            path = cgroup(state["Pid"], obj["Id"]) if state["Pid"] else None
            self.cgroups[service] = path
            ctr = {k: conf[k] for k in ("Memory", "MemorySwap", "Privileged", "Devices",
                                        "DeviceRequests", "NanoCpus", "CpusetCpus")}
            ctr.update({"id": obj["Id"], "image": obj["Image"], "created": obj["Created"],
                        "status": state["Status"], "oom_killed": state["OOMKilled"],
                        "restarts": obj["RestartCount"], "pid": state["Pid"], "path": str(path),
                        "mounts": [{k: m.get(k) for k in ("Name", "Destination", "RW")} for m in obj["Mounts"]]})
            if path:
                for key in ("memory.max", "memory.swap.max", "cpu.max", "cpuset.cpus.effective"):
                    ctr[key] = rd(path / key)
            limits[service] = ctr
        self.record("docker.jsonl", {"label": label, "services": limits})
        if "-8g" in self.project and label == "antes":
            assert sum(c["Memory"] for c in limits.values()) == 8 * 1024**3, limits
            for c in limits.values():
                assert c["Memory"] == c["MemorySwap"] > 0, c
                if c["status"] == "running":
                    assert c.get("memory.max") == str(c["Memory"]) and c.get("memory.swap.max") == "0", c

    def wait(self):
        self.port = self.port_for("frontend", "8080/tcp")
        self.engine = self.port_for("inferencia", "11434/tcp")
        until = time.monotonic() + 140
        while time.monotonic() < until:
            status, obj, *_ = http(self.port, "/api/estado", timeout=4)
            if status == 200 and obj.get("modelo", {}).get("disponible"):
                tags = http(self.engine, "/api/tags", timeout=6)[1]
                if not tags.get("models"):
                    time.sleep(2)
                    continue
                assert any(m["digest"] == DIGEST and m["name"] == MODEL for m in tags["models"]), tags
                self.record("inventario.jsonl", {"state": obj, "tags": tags,
                    "version": http(self.engine, "/api/version", timeout=6)[1],
                    "ps": http(self.engine, "/api/ps", timeout=6)[1]})
                return
            time.sleep(2)
        raise RuntimeError("El backend o el motor permaneció indisponible")

    def monitor(self):
        pressure_bad = high = 0
        prev = {}
        last_pss = 0
        while not self.stop.is_set():
            now = time.monotonic()
            sys = kv(Path("/proc/meminfo"))
            vm = kv(Path("/proc/vmstat"))
            pressure = rd(Path("/proc/pressure/memory")) or ""
            full = re.search(r"full avg10=([\d.]+)", pressure)
            pressure_bad = pressure_bad + 1 if full and float(full[1]) >= 5 else 0
            temperatures = {}
            for sensor in Path("/sys/class/thermal").glob("thermal_zone*"):
                kind = rd(sensor / "type")
                val = rd(sensor / "temp")
                if kind and val and val.isdigit() and ("pkg" in kind or "cpu" in kind):
                    temperatures[kind] = max(temperatures.get(kind, 0), int(val) / 1000)
            memory, alarms = {}, []
            power = {}
            if self.power_guard:
                power = {"line": rd(Path("/sys/class/power_supply/AC0/online")),
                         "battery_pct": rd(Path("/sys/class/power_supply/BAT0/capacity")),
                         "battery_status": rd(Path("/sys/class/power_supply/BAT0/status")),
                         "cpu0_max_khz": rd(Path("/sys/devices/system/cpu/cpu0/cpufreq/scaling_max_freq"))}
                percentage = power["battery_pct"]
                if power["line"] == "0" and percentage and percentage.isdigit() and int(percentage) <= 12:
                    alarms.append("bateria_le_12pct")
            if sys.get("MemAvailable", 2**30) < 2 * 1024**2:
                alarms.append("host_mem_lt_2g")
            if pressure_bad >= 2:
                alarms.append("host_psi_full")
            if temperatures and max(temperatures.values()) >= 92:
                alarms.append("thermal_ge_92c")
            for service, path in list(self.cgroups.items()):
                if not path or not path.exists():
                    continue
                data = {}
                for key in ("memory.current", "memory.peak", "memory.swap.current", "memory.max"):
                    data[key] = rd(path / key)
                for key in ("memory.stat", "memory.events", "cpu.stat"):
                    data[key] = kv(path / key)
                data["memory.pressure"] = rd(path / "memory.pressure")
                events = data["memory.events"]
                old = prev.setdefault(str(path), events)
                if any(events.get(k, 0) > old.get(k, 0) for k in ("oom", "oom_kill")):
                    alarms.append(f"oom_{service}")
                if "-8g" in self.project and data["memory.swap.current"] not in ("0", None):
                    alarms.append(f"swap_{service}")
                if service == "inferencia" and str(data["memory.max"]).isdigit():
                    high = high + 1 if int(data["memory.current"] or 0) >= .95 * int(data["memory.max"]) else 0
                    if high >= 2:
                        alarms.append("inferencia_ge_95pct")
                memory[service] = data
            self.record("recursos.jsonl", {"t": now, "phase": self.phase, "host": {
                "available_kib": sys.get("MemAvailable"), "swap_free_kib": sys.get("SwapFree"),
                "pswpin": vm.get("pswpin"), "pswpout": vm.get("pswpout"), "pressure": pressure,
                "temperature_c": temperatures, "power": power}, "services": memory,
                "client": kv(Path("/proc/self/status")).get("VmRSS"), "alarms": alarms})
            if alarms:
                self.safety.set()
                docker("stop", "-t", "3", self.name("inferencia"), check=False)
                return
            if now - last_pss >= 20:
                last_pss = now
                for service in ("inferencia", "backend", "frontend"):
                    raw = docker("exec", self.name(service), "/bin/sh", "-c",
                        'for p in /proc/[0-9]*; do f="$p/smaps_rollup"; if test -r "$f"; then '
                        'printf "%s %s " "${p##*/}" "$(cat "$p/comm" 2>/dev/null)"; '
                        'awk \'/^Pss:|^SwapPss:/ {printf "%s%s ",$1,$2} END {print ""}\' "$f" 2>/dev/null; fi; done',
                        check=False)
                    self.record("pss.jsonl", {"t": now, "phase": self.phase,
                                              "service": service, "proc": raw.splitlines()})
            self.stop.wait(2)

    def seed(self, count):
        container = self.name("backend")
        docker("stop", "-t", "10", container)
        try:
            with tempfile.TemporaryDirectory(prefix="sircle-rend-seed-") as directory:
                p = Path(directory) / "sintetica.db"
                docker("cp", f"{container}:{DB}", str(p))
                with closing(sqlite3.connect(p)) as db, db:
                    db.execute("PRAGMA foreign_keys=ON")
                    db.execute("UPDATE actividades SET habilitada=1 WHERE tipo='ensayo'")
                    for index in range(count):
                        name = f"rend-{index:04}"
                        db.execute("INSERT OR IGNORE INTO identidades VALUES (?,'estudiante')", (name,))
                        for actor, *_ in ACTORS:
                            db.execute("INSERT OR IGNORE INTO asignaciones VALUES (?,?,'docente-demo')", (actor, name))
                docker("cp", str(p), f"{container}:{DB}")
        finally:
            docker("start", container)
        self.wait()

    def user(self, index, actor):
        name = f"rend-{index:04}"
        code, obj, cookie, *_ = http(self.port, "/api/sesiones", {"identidad": name}, timeout=10)
        assert code == 201 and cookie, (code, obj)
        cookie = cookie.split(";")[0]
        code, obj, *_ = http(self.port, "/api/intentos", {"actividad_id": ACTORS[actor][0]},
                             cookie, key="preparacion-" + str(actor), timeout=10)
        assert code == 201 or code == 200, (code, obj)
        attempt = obj["intento_id"]
        docker("exec", self.name("backend"), "sircle", "resolver-pre-ensayo",
               "--db", DB, "--intento", attempt)
        item = User(index, actor, name, cookie, attempt)
        self.record("intentos.jsonl", {k: v for k, v in item._asdict().items() if k != "cookie"})
        return item

    def api(self, user, suffix="", data=None, key=None, method=None, timeout=90):
        return http(self.port, f"/api/intentos/{user.attempt}" + suffix, data, user.cookie, key, method, timeout)

    def turn(self, user, label, index, question=None, expected=None, key=None, target=None):
        if self.safety.is_set():
            return None
        _, text, default, fields = ACTORS[user.actor]
        if target is not None:
            fields = {**fields, "destinatario": target}
        marker = f"PVX{user.index:04}Z"
        question = f"{question or text} {marker}"
        k = key or f"{label}-{index}"
        code, body, _, start, end = self.api(user, "/turnos", {"texto": question, **fields}, k, timeout=165)
        trace = None
        if code in (200, 201) and body.get("turno_id"):
            tc, trace, *_ = http(self.port,
                f"/api/intentos/{user.attempt}/turnos/{body['turno_id']}/traza", cookie=self.teacher, timeout=8)
            if tc != 200:
                trace = {"trace_status": tc}
        trace_markers = MARK.findall(json.dumps(body, ensure_ascii=False) + json.dumps(trace, ensure_ascii=False))
        row = {"phase": label, "student": user.name, "actor": user.actor, "attempt": user.attempt,
               "request_id": k, "expected": expected or default, "question": question, "marker": marker,
               "status": code, "start": start, "end": end, "body": body, "trace": trace,
               "foreign_markers": sorted(set(trace_markers) - {marker})}
        self.rows.append(row)
        self.record("turnos.jsonl", row)
        return row

    def burst(self, users, label, **kwargs):
        self.phase = label
        start = threading.Barrier(len(users))
        def send(item):
            index, user = item
            start.wait(timeout=10)
            return self.turn(user, label, index, **kwargs)
        with ThreadPoolExecutor(max_workers=len(users)) as pool:
            return self.summary(label, list(pool.map(send, enumerate(users))))

    def summary(self, label, rows):
        rows = [row for row in rows if row]
        good = [r for r in rows if r["status"] == 201]
        lat = [r["end"] - r["start"] for r in rows]
        success = [r["end"] - r["start"] for r in good]
        window = max((r["end"] for r in rows), default=0) - min((r["start"] for r in rows), default=0)
        wrong = [r for r in good if r["body"].get("intento_id") != r["attempt"] or
                 r["body"].get("pregunta") != r["question"] or r["foreign_markers"]]
        events = [(r[edge], d) for r in rows for edge, d in (("start", 1), ("end", -1))]
        active = peak = 0
        for _, delta in sorted(events):
            active += delta
            peak = max(peak, active)
        item = {"phase": label, "n": len(rows), "http": dict(Counter(r["status"] for r in rows)),
                "p_s": [percentile(lat, p) for p in (.5, .95, .99)],
                "p_success_s": [percentile(success, p) for p in (.5, .95, .99)],
                "window_s": round(window, 3), "http_peak": peak,
                "goodput_per_min": round(60 * len(good) / window, 3) if window else None,
                "crossed": len(wrong), "thermal_guard": self.safety.is_set()}
        self.record("resumen.jsonl", item)
        print(json.dumps(item), flush=True)
        return item

    def direct(self, label, context=2048, prediction=24, words=0, keep="10m", threads=None, stream=True):
        body = {"model": MODEL, "stream": stream, "think": False, "keep_alive": keep,
                "messages": [{"role": "system", "content": "Responde siempre en castellano."},
                             {"role": "user", "content": (" ".join(f"c{i:04}ru" for i in range(words)) +
                                f" Referencia {label}. Explica en una frase cómo registrar la fecha de una entrevista.")}],
                "options": {"temperature": 0, "num_ctx": context, "num_predict": prediction}}
        if threads is not None:
            body["options"]["num_thread"] = threads
        began = time.monotonic()
        first, message = None, ""
        code, payload = 0, {}
        with closing(http_client.HTTPConnection("127.0.0.1", self.engine, timeout=165)) as conn:
            try:
                conn.request("POST", "/api/chat", json.dumps(body), {"Content-Type": "application/json"})
                resp = conn.getresponse()
                code = resp.status
                if stream and code == 200:
                    for line in resp:
                        payload = json.loads(line)
                        fragment = payload.get("message", {}).get("content", "")
                        if fragment and first is None:
                            first = time.monotonic() - began
                        message += fragment
                else:
                    payload = json.loads(resp.read())
                    message = payload.get("message", {}).get("content", "")
            except (OSError, ValueError, http_client.HTTPException) as exc:
                payload = {"error": str(exc)}
        row = {"phase": self.phase, "label": label, "status": code, "options": body["options"],
               "words": words, "keep": keep, "start": began, "end": time.monotonic(), "ttft_s": first,
               "payload": payload, "text": message}
        self.record("motor.jsonl", row)
        return row

    def verify(self):
        if not self.rows:
            return
        container = self.name("backend")
        confirms = {r["body"]["turno_id"]: r["attempt"] for r in self.rows
                    if r["status"] == 201 and r["body"].get("turno_id")}
        docker("stop", "-t", "10", container)
        with tempfile.TemporaryDirectory(prefix="sircle-rend-check-") as directory:
            db_path = Path(directory) / "sintetica.sqlite"
            docker("cp", f"{container}:{DB}", str(db_path))
            docker("cp", f"{container}:{DB}-wal", str(db_path) + "-wal", check=False)
            with closing(sqlite3.connect(db_path)) as db:
                rows = dict(db.execute("SELECT id,intento_id FROM turnos"))
                self.record("integridad.jsonl", {"expected": len(confirms), "new_201_without_turn_id":
                    sum(r["status"] == 201 and not r["body"].get("turno_id") for r in self.rows),
                    "missing_or_wrong": list(confirms.items() - rows.items()),
                    "integrity": db.execute("PRAGMA integrity_check").fetchall(),
                    "fk": db.execute("PRAGMA foreign_key_check").fetchall(),
                    "evaluation_jobs": db.execute("SELECT estado,COUNT(*) FROM trabajos_evaluacion GROUP BY estado").fetchall(),
                    "db_turns": len(rows)})

    def save_logs(self):
        for service in SERVICE:
            result = subprocess.run(["docker", "logs", "--timestamps", self.name(service)],
                                    capture_output=True, text=True, timeout=30)
            (self.out / f"{service}.log").write_text(result.stdout + result.stderr)

    def teacher_session(self):
        code, obj, cookie, *_ = http(self.port, "/api/sesiones", {"identidad": "docente-demo"}, timeout=10)
        assert code == 201 and cookie, (code, obj)
        self.teacher = cookie.split(";")[0]

    def global_bursts(self, levels, base=3):
        users = []
        for n in levels:
            if self.safety.is_set():
                break
            users.extend(self.user(i + base, i % 3) for i in range(len(users), n))
            results = [self.burst(users, f"E03-n{n}-r{r}") for r in range(2)]
            if all(s["http"].get(201, 0) != n or (s["p_s"][1] or 999) > 40 for s in results):
                break

    def mixed(self, users):
        self.phase = "E04-E08"
        barrier = threading.Barrier(5)
        results = {}
        def role(idx):
            user = users[idx]
            barrier.wait(timeout=10)
            if idx in (0, 2):
                c, item, *_ = self.api(user, "/mediciones",
                    {"instrumento": "presion", "accion": "toma_completa"}, f"e08-med-{idx}")
                results[f"medicion{idx}"] = [c, item]
                if idx == 0 and c == 201:
                    draft = {"revision_esperada": item["revision"], "hipotesis": [{
                        "rol": "principal", "titulo": "Presión registrada en el ensayo",
                        "explicacion": "La lectura instrumental permite describir la toma actual.",
                        "evidencias": [{"tipo": "medicion", "origen_id": item["medicion_id"]}]}]}
                    c, saved, *_ = self.api(user, "/razonamiento", draft, "e08-borrador", "PUT")
                    results["razonamiento"] = [c, saved]
                    if c == 200:
                        delivery = self.api(user, "/entrega", {"revision_esperada": saved["revision"]}, "e08-entrega")
                        results["entrega"] = [delivery[0], delivery[1], delivery[3], delivery[4]]
                    return []
            if idx == 4:
                complex_q = ("Para el registro, explícame los antecedentes de enfermedad que conoces en tu familia biológica. "
                             "Distingue qué recuerdas de lo que no te consta. ")
                return [self.turn(user, "E04-E08", 0, complex_q * 2, "lr-antecedentes-familiares")]
            return [self.turn(user, "E04-E08", i) for i in range(3 if idx == 3 else 1)]
        with ThreadPoolExecutor(max_workers=5) as executor:
            rows = [r for part in executor.map(role, range(5)) for r in part]
        results["access_matrix"] = [
            [owner.index, other.index, http(self.port, f"/api/intentos/{other.attempt}",
                cookie=owner.cookie, timeout=6)[0]]
            for owner in users for other in users if owner != other]
        if results.get("entrega", [None])[0] == 201:
            self.phase = "E04-estado"
            deadline = results["entrega"][3] + 241
            while time.monotonic() < deadline and not self.safety.is_set():
                now = time.monotonic()
                code, state, *_ = self.api(users[0], "/devolucion", timeout=8)
                self.record("evaluacion.jsonl", {"t": now, "status": code, "body": state})
                if state.get("estado") in ("publicada", "disponible") or isinstance(state.get("evaluacion"), dict):
                    break
                # Teacher endpoint exposes an evaluation even if it awaits grading or post.
                code, state, *_ = http(self.port, "/api/actividades/lr-ensayo/entregas",
                                       cookie=self.teacher, timeout=8)
                self.record("evaluacion-docente.jsonl", {"t": now, "status": code, "body": state})
                if isinstance(state, list) and any(x.get("evaluacion_id") for x in state):
                    break
                time.sleep(8)
        self.record("mezcla.jsonl", results)
        self.summary("E04-E08", rows)

    def recovery(self, user):
        self.phase = "E06-duplicada"
        key = "E06-repetir"
        self.burst([user, user], self.phase, key=key)
        replay = self.turn(user, "E06-reenvio", 0, key=key)
        changed = self.turn(user, "E06-cambio", 0, "¿Hay antecedentes en tu familia?", key=key)
        before = self.api(user, "", timeout=10)[:2]
        self.record("recuperacion.jsonl", {"duplicate": [replay["status"], changed["status"]]})
        self.phase = "E09"
        docker("stop", "-t", "4", self.name("inferencia"))
        self.cgroups["inferencia"] = None
        failure = self.turn(user, "E09-caida", 0, key="E09-clave")
        docker("start", self.name("inferencia"))
        self.wait()
        self.inspect("reinicio-motor")
        success = self.turn(user, "E09-reintento", 0, key="E09-clave")
        self.phase = "E09-backend"
        before_restart = self.api(user, "", timeout=10)[:2]
        docker("restart", "-t", "5", self.name("backend"))
        self.wait()
        self.inspect("reinicio-backend")
        after_restart = self.api(user, "", timeout=10)[:2]
        self.record("recuperacion.jsonl", {"engine_down": failure["status"], "retry": success["status"],
            "same_after_backend_restart": before_restart == after_restart,
            "view_status": [before[0], before_restart[0], after_restart[0]]})

    def diagnostics(self, slots):
        self.phase = "E10-motor"
        self.direct("control-secuencial")
        for i in range(2):
            if self.safety.is_set():
                return
            with ThreadPoolExecutor(max_workers=4) as pool:
                rows = list(pool.map(lambda j: self.direct(f"rafaga-4-{i}-{j}"), range(4)))
            self.record("motor-rafaga.jsonl", {"slots": slots, "batch": i,
                "span_s": max(r["end"] for r in rows) - min(r["start"] for r in rows),
                "statuses": [r["status"] for r in rows]})
        if slots == 1 and not self.safety.is_set():
            self.phase = "E10-admision"
            pending_limit, offered = 2, 6
            barrier = threading.Barrier(offered)
            capacity = threading.BoundedSemaphore(1 + pending_limit)
            lane = threading.Semaphore(1)
            def send(index):
                barrier.wait(timeout=8)
                arrived = time.monotonic()
                if not capacity.acquire(blocking=False):
                    self.record("admision.jsonl", {"index": index, "arrived": arrived,
                                                   "outcome": "rechazo_local"})
                    return
                try:
                    with lane:
                        dispatched = time.monotonic()
                        if self.safety.is_set():
                            return
                        result = self.direct(f"admision-6-{index}")
                    self.record("admision.jsonl", {"index": index, "arrived": arrived,
                         "dispatched": dispatched, "end": result["end"], "outcome": result["status"]})
                finally:
                    capacity.release()
            with ThreadPoolExecutor(max_workers=offered) as pool:
                list(pool.map(send, range(offered)))

    def context(self, user):
        self.phase = "E05"
        cases = [("¿Qué te pasa?", "lr-inicio"), ("¿Aquello se parece a lo de antes?", "lr-inicio"),
                 (("Cuándo empezó a faltarte el aire y qué estabas haciendo al inicio. " * 11).strip(), "lr-inicio"),
                 ("¿Cuándo comenzó a faltarte el aire? " + " ".join(f"c{n:04}ru" for n in range(117)), "lr-inicio"),
                 ("¿Cuándo comenzó a faltarte el aire? " + " ".join(f"c{n:04}ru" for n in range(149)), "lr-inicio")]
        rows = [self.turn(user, "E05", i, question, expected) for i, (question, expected) in enumerate(cases)]
        self.summary("E05", rows)
        for i, (context, words, keep, threads) in enumerate([
                (2048, 0, "10m", None), (2048, 760, "10m", None), (4096, 760, "10m", None),
                (2048, 0, "10m", 2), (2048, 0, "10m", 4), (2048, 0, 0, None)]):
            if self.safety.is_set():
                break
            self.direct(f"contexto-{i}", context=context, words=words, keep=keep, threads=threads)

    def endurance(self, user, duration):
        self.phase = f"E07-{duration}"
        began = time.monotonic()
        until = began + duration
        checkpoints = [n for n in (900, 1800, 3600) if n <= duration]
        rows = []
        for i in range(10000):
            if self.safety.is_set() or time.monotonic() >= until:
                break
            question = ACTORS[user.actor][1] if i % 2 == 0 else "¿Qué antecedentes de enfermedad conoces en tu familia?"
            expected = ACTORS[user.actor][2] if i % 2 == 0 else "lr-antecedentes-familiares"
            rows.append(self.turn(user, self.phase, i, question, expected))
            self.record("resistencia-progreso.jsonl", {"phase": self.phase, "n": len(rows), "t": time.monotonic()})
            if len(rows) >= 2 and all(r and r["status"] != 201 for r in rows[-2:]):
                break
            self.stop.wait(min(4, max(0, until - time.monotonic())))
            elapsed = time.monotonic() - began
            while checkpoints and elapsed >= checkpoints[0]:
                target = checkpoints.pop(0)
                self.record("resistencia-cortes.jsonl", {"target_s": target, "elapsed_s": elapsed,
                    "n": len(rows), "ok": sum(row and row["status"] == 201 for row in rows)})
                self.summary(f"{self.phase}-corte-{target}", rows)
        self.summary(self.phase, rows)
        if self.safety.is_set():
            return
        self.phase = "E07-reposo-residente"
        self.stop.wait(30)
        resident, process, *_ = http(self.engine, "/api/ps", timeout=8)
        self.record("reposo.jsonl", {"phase": self.phase, "status": resident, "models": process})
        self.phase = "E07-descarga-explicita"
        code, data, *_ = http(self.engine, "/api/generate",
                               {"model": MODEL, "keep_alive": 0, "stream": False}, timeout=12)
        self.stop.wait(16)
        code_ps, process, *_ = http(self.engine, "/api/ps", timeout=8)
        self.record("reposo.jsonl", {"phase": self.phase, "status": code, "payload": data,
                                   "ps_status": code_ps, "models": process})


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("project")
    parser.add_argument("output", type=Path)
    parser.add_argument("mode", choices=("base", "principal", "perfiles", "resistencia", "contexto", "mezcla", "recuperacion", "global"))
    parser.add_argument("--slots", type=int, choices=(1, 2, 4), default=1)
    parser.add_argument("--study-turns", type=int, default=5)
    parser.add_argument("--duration", type=int, default=900)
    parser.add_argument("--max-level", type=int, choices=LEVELS, default=10)
    parser.add_argument("--max-mixed", type=int, choices=LEVELS, default=5)
    parser.add_argument("--mixed-base", type=int, default=3)
    args = parser.parse_args()
    lab = Lab(args.project, args.output)
    lab.wait()
    if args.mode != "perfiles":
        lab.seed(max(25, args.max_level + 3, args.max_mixed + args.mixed_base))
        lab.teacher_session()
    lab.inspect("antes")
    thread = threading.Thread(target=lab.monitor, daemon=True)
    thread.start()
    try:
        if args.mode == "perfiles":
            lab.diagnostics(args.slots)
            return
        if args.mode in ("base", "principal"):
            for actor in range(3):
                if lab.safety.is_set():
                    break
                user = lab.user(actor + (12 if args.mode == "principal" else 0), actor)
                lab.phase = f"E01-{actor}"
                rows = [lab.turn(user, lab.phase, i) for i in range(args.study_turns)]
                lab.summary(lab.phase, rows)
            if args.mode == "base" or lab.safety.is_set():
                return
            for actor in range(3):
                users = []
                fails = 0
                for n in LEVELS:
                    if n > args.max_level or lab.safety.is_set():
                        break
                    users.extend(lab.user(3 + i, actor) for i in range(len(users), n))
                    for repeat in range(2):
                        summary = lab.burst(users[:n], f"E02-{actor}-n{n}-r{repeat}")
                        fails += summary["http"].get(201, 0) != n or (summary["p_s"][1] or 999) > 40
                        if lab.safety.is_set():
                            break
                    if fails >= 2 or lab.safety.is_set():
                        break
            lab.global_bursts(n for n in LEVELS if 2 <= n <= args.max_mixed)
        elif args.mode == "global":
            lab.global_bursts((n for n in LEVELS if n <= args.max_mixed), args.mixed_base)
        elif args.mode == "contexto":
            lab.context(lab.user(10, 0))
        elif args.mode == "mezcla":
            lab.mixed([lab.user(i, 0) for i in (0, 8, 9, 10, 11)])
        elif args.mode == "recuperacion":
            lab.recovery(lab.user(6, 0))
        else:
            lab.endurance(lab.user(7, 0), args.duration)
    finally:
        lab.stop.set()
        thread.join(timeout=15)
        lab.inspect("despues")
        lab.verify()
        lab.save_logs()
        if lab.safety.is_set():
            raise SystemExit("Guardia del ensayo: motor detenido")


if __name__ == "__main__":
    main()
