#!/usr/bin/env python3
"""Synthetic loopback checks for the P HTTP conductor; never contacts product services."""
import http.server
import json
import pathlib
import subprocess
import tempfile
import threading

ROOT = pathlib.Path(__file__).resolve().parent
SEEDS = json.loads((ROOT / "estado-inicial-P.json").read_text())["turnos_confirmados_antecedentes"]
ACTORS = {row["actor"]: row for row in SEEDS}
CASES = {"LR": "P01", "Nannu": "P02", "Dan Sparks": "P03"}
FRAGMENTS = {"LR": "dos días", "Nannu": "lado derecho", "Dan Sparks": "jardín"}
STATE = {"bad_attempts": set(), "posts": 0}


def actor_for(attempt):
    return next(actor for actor in ACTORS if attempt.endswith(actor.lower().replace(" ", "-")))


class Handler(http.server.BaseHTTPRequestHandler):
    def log_message(self, *_args):
        pass

    def reply(self, code, value):
        raw = json.dumps(value, ensure_ascii=False).encode()
        self.send_response(code)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(raw)))
        self.end_headers()
        self.wfile.write(raw)

    def do_GET(self):
        if self.path == "/api/estado":
            return self.reply(200, {"modelo": {"disponible": True}})
        attempt = self.path.rsplit("/", 1)[-1]
        actor = actor_for(attempt)
        seed = ACTORS[actor]
        turns = [] if attempt in STATE["bad_attempts"] else [{
            "turno_id": seed["logical_turn_id"], "pregunta": seed["prompt"],
            "respuesta": seed["response"], "hablante": actor,
        }]
        return self.reply(200, {"caso": CASES[actor], "fase": "inicial",
                                "version_caso": "synthetic-loopback-v1", "turnos": turns})

    def do_POST(self):
        STATE["posts"] += 1
        attempt = self.path.split("/")[-2]
        actor = actor_for(attempt)
        return self.reply(200, {"respuesta": "Respuesta sintética: " + FRAGMENTS[actor],
                                "tipo_respuesta": "hecho"})


def run_case(base, label, corrupt_seed=False):
    arms = {"A0": {"base_url": base, "actors": {}}}
    for actor in ACTORS:
        attempt = "synthetic-" + actor.lower().replace(" ", "-")
        arms["A0"]["actors"][actor] = {"attempt_id": attempt, "cookie": "synthetic-only"}
    if corrupt_seed:
        STATE["bad_attempts"].add("synthetic-nannu")
    posts_before = STATE["posts"]
    with tempfile.TemporaryDirectory(prefix="p-loopback-conductor-") as directory:
        config = pathlib.Path(directory) / "config.json"
        output = pathlib.Path(directory) / "result.json"
        config.write_text(json.dumps({"arms": arms}, ensure_ascii=False))
        proc = subprocess.run([
            "python3", str(ROOT / "conductor_http_P.py"), str(config), "--send",
            "--output", str(output),
        ], check=True, capture_output=True, text=True)
        result = json.loads(output.read_text())
        statuses = {row["actor"]: row["status"] for row in result["rows"]}
        return {"case": label, "statuses": statuses,
                "posts_sent_to_synthetic_server": STATE["posts"] - posts_before,
                "conductor_summary": json.loads(proc.stdout)}


def main():
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    try:
        base = f"http://127.0.0.1:{server.server_port}"
        results = [run_case(base, "positive"), run_case(base, "negative_seed", True)]
    finally:
        server.shutdown()
        server.server_close()
    positive, negative = results
    assert set(positive["statuses"].values()) == {"PASS"}
    assert positive["posts_sent_to_synthetic_server"] == 3
    assert negative["statuses"]["Nannu"] == "BLOCKED_SEED_NOT_EXACTLY_ONE"
    assert negative["posts_sent_to_synthetic_server"] == 2
    report = {
        "control": "synthetic loopback test of conductor_http_P.py",
        "product_service_contacted": False,
        "model_used": False,
        "positive": positive,
        "negative": negative,
        "limits": [
            "Proves conductor HTTP gating and oracle-fragment handling against synthetic responses only.",
            "Does not prove product runtime, SQLite import, clinical response, timing, T005, or SC-15.",
        ],
    }
    path = ROOT / "control-loopback-P.json"
    path.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps({"result": "PASS_SYNTHETIC_LOOPBACK_GATES", "positive_pass": 3,
                      "negative_blocked_seed": 1, "posts_positive": 3, "posts_negative": 2,
                      "product_contacted": False, "evidence": path.name}, indent=2))


if __name__ == "__main__":
    main()
