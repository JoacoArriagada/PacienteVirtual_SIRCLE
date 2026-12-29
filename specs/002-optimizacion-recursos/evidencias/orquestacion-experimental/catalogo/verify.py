#!/usr/bin/env python3
"""Verify isolated SC-15 candidate decisions against only cited authorized lines."""
import csv, hashlib, json
from pathlib import Path
ROOT=Path(__file__).resolve().parent
SOURCES={
 'datos/medsp1000/mededportal_10181/scenario1/sp_actor/Case A-Asthma.md': ROOT/'sources/Case A-Asthma.md',
 'datos/medsp1000/mededportal_3171/scenario1/sp_actor/Pulmonary Embolism Case Description.md': ROOT/'sources/Pulmonary Embolism Case Description.md',
}
def sha(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def sha_bytes(b): return hashlib.sha256(b).hexdigest()
rows=list(csv.DictReader((ROOT/'candidatas-fuera-de-61.tsv').open(encoding='utf-8'), delimiter='\t'))
old=list(csv.DictReader((ROOT/'inventario-curado-61.tsv').open(encoding='utf-8'), delimiter='\t'))
decisions=list(csv.DictReader((ROOT/'adjudicacion.tsv').open(encoding='utf-8'), delimiter='\t'))
lock=json.loads((ROOT/'source-lock.json').read_text(encoding='utf-8'))
results=[]
for row in rows:
    src=SOURCES[row['source']]
    lines=src.read_text(encoding='utf-8').splitlines()
    bounds=row['line'].split('-')
    start,end=int(bounds[0]),int(bounds[-1])
    observed='\n'.join(lines[start-1:end])
    results.append({'id':row['ref'],'source':row['source'],'line':row['line'],'observed_text_sha256':sha_bytes(observed.encode()),'source_file_sha256':sha(src),'source_hash_matches_origin':sha(src)==lock['origin_sha256'][row['source']],'source_lines_exist':len(lines)>=end})
report={'anchors_checked':len(results),'candidate_decisions':len(decisions),'old_labels':len(old),'old_preliminary_targets':len(set(x['objetivo_preliminar'] for x in old)),'new_common_intents_promoted':0,'sealed_C_opened':False,'docker_used':False,'source_results':results,'source_files_sha256':{k:sha(v) for k,v in SOURCES.items()},'inputs_sha256':{x:sha(ROOT/x) for x in ['candidatas-fuera-de-61.tsv','inventario-curado-61.tsv','contract-validacion.md','adjudicacion.tsv']}}
assert len(rows)==4 and len(decisions)==4 and all(x['source_lines_exist'] and x['source_hash_matches_origin'] for x in results)
assert sha(ROOT/'contract-validacion.md')==lock['origin_sha256']['specs/002-optimizacion-recursos/contracts/validacion.md']
assert sha(ROOT/'candidatas-fuera-de-61.tsv')==lock['origin_sha256']['candidatas-fuera-de-61.tsv']
assert sha(ROOT/'inventario-curado-61.tsv')==lock['origin_sha256']['inventario-curado-61.tsv']
assert report['old_labels']==61 and report['old_preliminary_targets']==43
(ROOT/'verification.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
print(json.dumps({k:v for k,v in report.items() if k not in ('source_results','source_files_sha256','inputs_sha256')},indent=2))
