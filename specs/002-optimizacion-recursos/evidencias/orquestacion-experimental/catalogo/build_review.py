#!/usr/bin/env python3
"""Build reproducible technical review, without promoting clinical labels."""
import csv, hashlib, json
from pathlib import Path
ROOT=Path(__file__).resolve().parent
INV=ROOT/'inventario-curado-61.tsv'
SOURCES={
 'datos/medsp1000/mededportal_10181/scenario1/sp_actor/Case A-Asthma.md':ROOT/'sources/Case A-Asthma.md',
 'datos/medsp1000/mep_2374-8265.10924-s001/scenario3/sp_actor/C. Pneumonia with Septic Shock.md':ROOT/'sources/C-Pneumonia-with-Septic-Shock.md',
 'datos/medsp1000/mededportal_3171/scenario1/sp_actor/Pulmonary Embolism Case Description.md':ROOT/'sources/Pulmonary Embolism Case Description.md',
}
fixtures={('P01','inicio-disnea'),('P01','antecedentes-familiares'),('P02','dolor-pleuritico'),('P02','tos-productiva'),('P03','inicio-disnea')}
batch={'C09','C10','C11','C12','C13','C14','C15'}
lock=json.loads((ROOT/'source-lock.json').read_text(encoding='utf-8'))
rows=list(csv.DictReader(INV.open(encoding='utf-8'),delimiter='\t'))
out=[]
for r in rows:
    src=SOURCES[r['origen_relativo']]
    assert hashlib.sha256(src.read_bytes()).hexdigest()==lock['origin_sha256'][r['origen_relativo']]
    lines=src.read_text(encoding='utf-8').splitlines()
    n=int(r['linea']); line=lines[n-1]
    role='speaker_unresolved'
    if r['caso']=='P01' and 7<=n<=17: role='LR_actor-script; direct answer eligibility plausible, exact elicitation not specified per fact'
    elif r['caso']=='P03' and 29<=n<=31: role='Dan patient response section explicitly'
    elif r['caso']=='P03' and n in (33,35,37): role='Dan case narrative; patient response attribution not explicit at this line'
    elif r['caso']=='P02' and r['objetivo_preliminar']=='dolor-pleuritico': role='Nannu patient explicitly'
    elif r['caso']=='P02' and r['objetivo_preliminar']=='tos-productiva': role='family explicitly'
    elif r['caso']=='P02' and n==5: role='family may answer; patient/family share some facts, exact voice unresolved'
    if (r['caso'],r['objetivo_preliminar']) in fixtures:
        disposition='existing_fixture_rule; preserve as comparator calibration, not a new target'
        importer='fixture_exists_in_tests; exact intended use established'
    elif r['ref_local'] in batch:
        disposition='strong_source_candidate; retain preliminary pending clinical adjudication'
        importer='common HechoEnsayo structure supports data-only addition; Spanish response and shared A/B fact import still required'
    elif r['caso']=='P02' and r['objetivo_preliminar']=='inicio-fiebre-y-tos':
        disposition='do_not_promote_compound; split fever, cough, and duration before an intent decision'
        importer='not ready until split and role/time oracle fixed'
    elif r['caso']=='P01' and 20<=n<=22:
        disposition='hold_conditional_or_late_phase; do not merge into initial facts'
        importer='requires separate phase/trigger data; current fixtures are initial-only'
    else:
        disposition='retain preliminary; source match alone does not close voice/phase/polarity/equivalence'
        importer='common HechoEnsayo structure supports data-only addition; response and reviewed semantic rule required'
    independent='distinct preliminary key' if r['objetivo_preliminar'] not in {'inicio-disnea','tos','eficacia-broncodilatador','hipertension','cirugias','farmacos-habituales','alergias-conocidas','antecedentes-familiares','dolor-pleuritico'} else 'same semantic family appears in multiple source rows; do not count row as new target'
    out.append({
       'ref':r['ref_local'],'case':r['caso'],'target':r['objetivo_preliminar'],'source':r['origen_relativo'],'line':n,
       'line_sha256_expected':r['linea_sha256'],'line_sha256_observed':hashlib.sha256(line.encode()).hexdigest(),'anchor_matches':str(hashlib.sha256(line.encode()).hexdigest()==r['linea_sha256']).lower(),
       'source_role':role,'phase':'initial' if r['caso']!='P01' or n<20 else 'conditional_or_late',
       'source_oracle_excerpt':line,'independence':independent,'technical_disposition':disposition,'common_importer':importer,
       'human_gate':'clinical reviewer: approve exact question intent, authorized speaker, phase, time, polarity/unknown, Spanish response, and cross-arm equivalence'
    })
with (ROOT/'tecnica-61.tsv').open('w',encoding='utf-8',newline='') as f:
    w=csv.DictWriter(f,fieldnames=list(out[0]),delimiter='\t');w.writeheader();w.writerows(out)
for pth,key in [(ROOT/'sources/authorized/entrevista-lr.json','datos/adaptaciones/lr/entrevista-lr.json'),(ROOT/'sources/authorized/procedencia-lr.md','datos/adaptaciones/lr/procedencia.md'),(ROOT/'offer-T090.json','specs/002-optimizacion-recursos/evidencias/I6/20261223-T090-cierre/datos/oferta-fijada.json'),(ROOT/'sources/C-Pneumonia-with-Septic-Shock.md','datos/medsp1000/mep_2374-8265.10924-s001/scenario3/sp_actor/C. Pneumonia with Septic Shock.md')]:
    assert hashlib.sha256(pth.read_bytes()).hexdigest()==lock['origin_sha256'][key]
summary={'source_rows':len(out),'anchors_matching':sum(x['anchor_matches']=='true' for x in out),'preliminary_targets':len({x['target'] for x in out}),'strong_batch':[x['ref'] for x in out if x['ref'] in batch],'strong_batch_count':sum(x['ref'] in batch for x in out),'new_targets_added':0,'existing_fixture_rows':sum(x['technical_disposition'].startswith('existing_fixture') for x in out),'sealed_C_opened':False,'a_logic_changed':False,'clinical_adjudication_claimed':False}
assert summary['source_rows']==61 and summary['anchors_matching']==61 and summary['preliminary_targets']==43 and summary['strong_batch_count']==7
(ROOT/'review-summary.json').write_text(json.dumps(summary,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
print(json.dumps(summary,ensure_ascii=False,indent=2))
