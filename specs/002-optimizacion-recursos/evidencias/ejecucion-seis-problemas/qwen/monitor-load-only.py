import json
import subprocess
import time
from datetime import datetime, timezone

container = "m02-qwen-experiment-20261227-inferencia-1"
fields = ["memory.current", "memory.max", "memory.swap.current", "memory.swap.max", "memory.events"]

def read(path):
    return subprocess.run(
        ["docker", "exec", container, "cat", f"/sys/fs/cgroup/{path}"],
        check=True, capture_output=True, text=True, timeout=5,
    ).stdout.strip()

for sample in range(20):
    record = {
        "sample": sample + 1,
        "timestamp": datetime.now(timezone.utc).isoformat(timespec="milliseconds"),
        "cgroup": {field: read(field) for field in fields},
    }
    print(json.dumps(record, separators=(",", ":")), flush=True)
    if sample != 19:
        time.sleep(1)
