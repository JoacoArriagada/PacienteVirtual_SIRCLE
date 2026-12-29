import json, subprocess, time
from datetime import datetime, timezone
from pathlib import Path
out = Path('/home/joaquin/sircle-exp-qwen/evidence/resources-after-load-passive-120s.jsonl')
container = 'm02-qwen-experiment-20261227-inferencia-1'
cmd = ['docker','exec',container,'sh','-lc', 'for f in memory.current memory.max memory.swap.current memory.swap.max memory.events memory.stat; do printf "@@%s\\n" "$f"; cat "/sys/fs/cgroup/$f"; done']
last_max = None
with out.open('w', encoding='utf-8') as dst:
    for i in range(120):
        raw = subprocess.run(cmd, check=True, capture_output=True, text=True, timeout=5).stdout
        cgroup = {}
        section = None
        for line in raw.splitlines():
            if line.startswith('@@'):
                section = line[2:]
                cgroup[section] = {} if section in ('memory.stat','memory.events') else ''
            elif section == 'memory.stat':
                key, value = line.split()
                cgroup.setdefault('memory.stat', {})[key] = int(value)
            elif section == 'memory.events':
                key, value = line.split()
                cgroup.setdefault('memory.events', {})[key] = int(value)
            elif section:
                cgroup[section] = line
        max_events = cgroup['memory.events'].get('max', 0)
        oom = cgroup['memory.events'].get('oom', 0) + cgroup['memory.events'].get('oom_kill', 0)
        swap = int(cgroup['memory.swap.current'])
        cpu = int(Path('/sys/class/hwmon/hwmon5/temp1_input').read_text().strip())
        battery = int(Path('/sys/class/power_supply/BAT0/capacity').read_text().strip())
        record = {
            'sample': i+1, 'timestamp': datetime.now(timezone.utc).isoformat(timespec='milliseconds'),
            'cgroup': cgroup, 'host_mem_available_kib': next(int(x.split()[1]) for x in Path('/proc/meminfo').read_text().splitlines() if x.startswith('MemAvailable:')),
            'psi_full_avg10': next(float(x.split('avg10=')[1].split()[0]) for x in Path('/proc/pressure/memory').read_text().splitlines() if x.startswith('full ')),
            'cpu_millic': cpu, 'battery_pct': battery,
        }
        dst.write(json.dumps(record, separators=(',',':'))+'\n'); dst.flush()
        if last_max is not None and max_events > last_max:
            break
        last_max = max_events
        if oom or swap or cpu > 65000 or battery <= 15:
            break
        if i < 119:
            time.sleep(1)
print(f'samples={i+1} file={out}')
