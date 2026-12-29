import json, math, time
from datetime import datetime, timezone
from pathlib import Path

out=Path(__file__).parent
cid='0107313b504c78dc1b7fdf4a0adf87754e72e4e41327e0a48d72b1694e586a0f'
cg=Path('/sys/fs/cgroup/system.slice')/f'docker-{cid}.scope'
paths={'memory.current':cg/'memory.current','memory.max':cg/'memory.max','memory.swap.current':cg/'memory.swap.current','memory.swap.max':cg/'memory.swap.max','memory.events':cg/'memory.events'}

def mem_available():
    for line in Path('/proc/meminfo').read_text().splitlines():
        if line.startswith('MemAvailable:'):
            return int(line.split()[1])*1024
    raise RuntimeError('MemAvailable ausente')
def psi():
    for line in Path('/proc/pressure/memory').read_text().splitlines():
        if line.startswith('full '):
            return float(dict(kv.split('=',1) for kv in line.split()[1:])['avg10'])
    raise RuntimeError('PSI full ausente')
def events():
    return {k:int(v) for k,v in (line.split() for line in paths['memory.events'].read_text().splitlines())}
def sample(i):
    temp=int(Path('/sys/class/hwmon/hwmon5/temp1_input').read_text().strip())
    red=int(Path('/sys/class/power_supply/AC0/online').read_text().strip())
    bat=int(Path('/sys/class/power_supply/BAT0/capacity').read_text().strip())
    return {'i':i,'utc':datetime.now(timezone.utc).isoformat(timespec='milliseconds'),'host_mem_available_bytes':mem_available(),'psi_full_avg10':psi(),'cpu_millic':temp,'ac_online':bool(red),'battery_pct':bat,'cgroup':{k:p.read_text().strip() for k,p in paths.items()},'cgroup_events':events()}

rows=[]
start=time.monotonic()
jsonl=out/'resources-monitor-120s.jsonl'
with jsonl.open('w') as f:
    for i in range(120):
        row=sample(i+1); rows.append(row)
        f.write(json.dumps(row,separators=(',',':'))+'\n'); f.flush()
        time.sleep(max(0.0,start+(i+1)-time.monotonic()))
end=time.monotonic()
current=[int(r['cgroup']['memory.current']) for r in rows]
quota=[int(r['cgroup']['memory.max']) for r in rows]
psi_values=sorted(r['psi_full_avg10'] for r in rows)
def p95(a): return a[math.ceil(.95*len(a))-1]
summary={
 'collection':'read-only host and cgroup sampling; no HTTP or application requests',
 'samples':len(rows),'duration_seconds':round(end-start,3),'interval_seconds':1,
 'quota_bytes':quota[0],'threshold_95_bytes':quota[0]*.95,
 'cgroup_memory_current_bytes':{'first':current[0],'last':current[-1],'min':min(current),'max':max(current),'p95':p95(sorted(current)),'first_pct':round(current[0]/quota[0]*100,3),'last_pct':round(current[-1]/quota[0]*100,3),'max_pct':round(max(current)/quota[0]*100,3)},
 'host_mem_available_bytes':{'min':min(r['host_mem_available_bytes'] for r in rows),'max':max(r['host_mem_available_bytes'] for r in rows)},
 'psi_full_avg10':{'min':min(psi_values),'max':max(psi_values),'p95':p95(psi_values)},
 'temperature_millic':{'min':min(r['cpu_millic'] for r in rows),'max':max(r['cpu_millic'] for r in rows)},
 'ac_online_all':all(r['ac_online'] for r in rows),'battery_pct':{'min':min(r['battery_pct'] for r in rows),'max':max(r['battery_pct'] for r in rows)},
 'swap_current_bytes':{'min':min(int(r['cgroup']['memory.swap.current']) for r in rows),'max':max(int(r['cgroup']['memory.swap.current']) for r in rows)},
 'swap_max_bytes':sorted(set(int(r['cgroup']['memory.swap.max']) for r in rows)),
 'oom_counters_first':rows[0]['cgroup_events'],'oom_counters_last':rows[-1]['cgroup_events'],
 'over_95_samples':sum(v*100>q*95 for v,q in zip(current,quota)),
 'under_95_samples':sum(v*100<=q*95 for v,q in zip(current,quota)),
}
(out/'resources-monitor-summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary,indent=2))
