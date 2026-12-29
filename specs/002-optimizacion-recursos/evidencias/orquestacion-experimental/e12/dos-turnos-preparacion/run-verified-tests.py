import datetime
import json
import os
import pathlib
import signal
import subprocess
import time


ROOT = pathlib.Path("/home/joaquin/sircle-exp-qwen/evidence/e12-http-fisico-20261228/e12-b-two-turns-prep-20261229")
SOURCE = pathlib.Path("/home/joaquin/sircle-exp-e12-omision")
CARGO_HOME = pathlib.Path("/home/joaquin/.cargo")
TARGET = pathlib.Path("/home/joaquin/sircle-exp-qwen/build/e12-omision-a235df05")
TEMP = pathlib.Path("/sys/class/hwmon/hwmon5/temp1_input")
RUN = ROOT / f"verified-test-run-{os.environ.get('SIRCLE_TEST_RUN_ID', '20261229-04')}"
EXPORT = RUN / "cota-export"
IMAGE = "rust:1.100-bookworm"
CPU_MAX_EXPECTED = "20000 100000"
MAX_TEMP_MILLI_C = 92000

if RUN.exists():
    raise SystemExit(f"refusing to reuse evidence run: {RUN}")
if not TEMP.exists():
    raise SystemExit(f"temperature sensor unavailable: {TEMP}")

RUN.mkdir(mode=0o700)
EXPORT.mkdir(mode=0o700)

def temperature():
    return int(TEMP.read_text().strip())


def base_docker():
    return [
        "docker", "run", "--rm", "--network", "none", "--cpus=0.2",
        "--user", "1000:1000",
        "-v", f"{SOURCE}:/src:ro",
        "-v", f"{CARGO_HOME}:/cargo:rw",
        "-v", f"{TARGET}:/target:rw",
        "-v", f"{EXPORT}:/run/e12:rw",
        "-e", "CARGO_HOME=/cargo",
        "-e", "CARGO_TARGET_DIR=/target",
        "-e", "CARGO_BUILD_JOBS=1",
        "-e", "CARGO_INCREMENTAL=1",
        "-e", "SIRCLE_E12_FIXTURE_EXPORT_DIR=/run/e12",
        "-w", "/src/backend", IMAGE,
    ]


preflight = base_docker() + [
    "sh", "-c", "cat /sys/fs/cgroup/cpu.max; rustc --version; cargo --version"
]
probe = subprocess.run(preflight, capture_output=True, text=True, timeout=20)
(RUN / "toolchain-quota-preflight.txt").write_text(probe.stdout + probe.stderr)
if probe.returncode or not probe.stdout.splitlines() or probe.stdout.splitlines()[0].strip() != CPU_MAX_EXPECTED:
    raise SystemExit("container CPU quota/toolchain preflight failed; see toolchain-quota-preflight.txt")

tests = [
    ("hechos-lr.log", ["test", "--locked", "--offline", "--test", "hechos_lr", "--", "--nocapture"]),
    ("turno-evolucion-lr.log", ["test", "--locked", "--offline", "--test", "agente_lr",
        "obtiene_empeoramiento_en_turno_separado_y_preserva_el_turno_de_inicio", "--", "--exact", "--nocapture"]),
    ("lib-default.log", ["test", "--locked", "--offline", "--lib"]),
    ("lib-e12-tabular.log", ["test", "--locked", "--offline", "--lib", "--features", "e12-tabular-experimental"]),
    ("cota-e12-a-b.log", ["test", "--locked", "--offline", "--features", "dobles-m02 e12-tabular-experimental",
        "--test", "agente_evaluador", "exporta_cotas_de_fixtures_e12_a_y_b_sin_inferencia", "--", "--exact", "--nocapture"]),
    ("oracle-e12-a-b.log", ["test", "--locked", "--offline", "--features", "dobles-m02",
        "--test", "agente_evaluador", "coteja_e12_a_y_b_con_doble_sin_activar_qwen", "--", "--exact", "--nocapture"]),
]
only = os.environ.get("SIRCLE_TEST_ONLY")
if only:
    tests = [test for test in tests if test[0] == only]
    if not tests:
        raise SystemExit(f"unknown SIRCLE_TEST_ONLY log: {only}")

monitor_path = RUN / "thermal-monitor.jsonl"
summary = {
    "started_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
    "source_worktree": str(SOURCE),
    "source_head": subprocess.check_output(["git", "-C", str(SOURCE), "rev-parse", "HEAD"], text=True).strip(),
    "source_dirty": bool(subprocess.check_output(["git", "-C", str(SOURCE), "status", "--porcelain"], text=True).strip()),
    "cpu_max_expected": CPU_MAX_EXPECTED,
    "temperature_stop_milli_c": MAX_TEMP_MILLI_C,
    "tests": [],
}

with monitor_path.open("x") as monitor:
    os.chmod(monitor_path, 0o600)
    for log_name, cargo_args in tests:
        start_temp = temperature()
        if start_temp >= MAX_TEMP_MILLI_C:
            summary["stopped"] = "temperature_at_or_above_92c_before_test"
            break
        log_path = RUN / log_name
        command = base_docker() + ["cargo"] + cargo_args
        with log_path.open("wb") as log:
            process = subprocess.Popen(command, stdout=log, stderr=subprocess.STDOUT)
            stopped = False
            while process.poll() is None:
                sample = temperature()
                monitor.write(json.dumps({
                    "utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
                    "test": log_name,
                    "temp_milli_c": sample,
                    "pid": process.pid,
                }) + "\n")
                monitor.flush()
                if sample >= MAX_TEMP_MILLI_C:
                    process.send_signal(signal.SIGTERM)
                    try:
                        process.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        process.kill()
                        process.wait()
                    stopped = True
                    break
                time.sleep(1)
        result = process.returncode
        summary["tests"].append({
            "log": log_name,
            "returncode": result,
            "thermal_stop": stopped,
            "start_temp_milli_c": start_temp,
            "end_temp_milli_c": temperature(),
        })
        if stopped:
            summary["stopped"] = "thermal_limit_92c"
            break
        if result != 0:
            summary["stopped"] = "test_failed"
            break

summary["finished_utc"] = datetime.datetime.now(datetime.timezone.utc).isoformat()
(RUN / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
os.chmod(RUN / "summary.json", 0o600)
print(json.dumps(summary, indent=2))
