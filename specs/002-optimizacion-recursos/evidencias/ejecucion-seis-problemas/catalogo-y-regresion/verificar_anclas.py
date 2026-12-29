#!/usr/bin/env python3
"""Verify only the 61 cited source lines; never opens or searches sealed C."""
import argparse, csv, hashlib, json
from pathlib import Path

p = argparse.ArgumentParser()
p.add_argument('--repo', type=Path, required=True, help='checkout containing the authorized source scripts')
p.add_argument('--input', type=Path, default=Path(__file__).with_name('fuente-candidatos-61.csv'))
p.add_argument('--output', type=Path, default=Path(__file__).with_name('verificacion-anclas.json'))
a = p.parse_args()
rows = list(csv.DictReader(a.input.open(encoding='utf-8')))
results=[]
for row in rows:
    source = a.repo / row['origen_relativo']
    lines = source.read_text(encoding='utf-8').splitlines()
    n=int(row['linea'])
    line=lines[n-1] if 0 < n <= len(lines) else ''
    observed=hashlib.sha256(line.encode('utf-8')).hexdigest()
    results.append({'ref_local':row['ref_local'],'source':row['origen_relativo'],'line':n,
                    'matches':observed==row['linea_sha256'],'expected_sha256':row['linea_sha256'],
                    'observed_sha256':observed})
report={'checked':len(results),'matches':sum(x['matches'] for x in results),'mismatches':[x for x in results if not x['matches']],
        'sealed_C_opened':False,'results':results}
a.output.write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
print(json.dumps({k:v for k,v in report.items() if k!='results'},ensure_ascii=False,indent=2))
if report['mismatches']:
    raise SystemExit(1)
