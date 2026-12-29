#!/usr/bin/env python3
"""Static fixture/state control for P. It makes no HTTP requests and builds nothing."""
from __future__ import annotations
import hashlib, json, subprocess
from pathlib import Path

ROOT=Path(__file__).resolve().parent
REPO=Path('/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE')
STATE=json.loads((ROOT/'estado-inicial-P.json').read_text())
CONTEXT=json.loads((ROOT/'contextuales-P.json').read_text())
PRED=json.loads((ROOT/'P-predicates.json').read_text())
SOURCES={
 'LR':(ROOT/'sources/importer/lr-hechos_iniciales.json','datos/medsp1000/mededportal_10181/scenario1/sp_actor/Case A-Asthma.md'),
 'Nannu':(ROOT/'sources/importer/nannu-hechos_iniciales.json','datos/medsp1000/mep_2374-8265.10924-s001/scenario3/sp_actor/C. Pneumonia with Septic Shock.md'),
 'Dan Sparks':(ROOT/'sources/importer/dan-hechos_iniciales.json','datos/medsp1000/mededportal_3171/scenario1/sp_actor/Pulmonary Embolism Case Description.md'),
}
LOCK=json.loads((ROOT/'source-lock.json').read_text())['origin_sha256']
SEED={x['actor']:x for x in STATE['turnos_confirmados_antecedentes']}
assert set(SEED)==set(CONTEXT)==set(SOURCES)
result=[]
for actor,(path,origin_key) in SOURCES.items():
    row=SEED[actor]; facts=json.loads(path.read_text())
    fact=next((x for x in facts if x['id']==row['fact_id']),None)
    assert fact is not None, (actor,row['fact_id'])
    assert fact['respuesta']==row['response'], (actor,'fixture response mismatch')
    fixture_digest=hashlib.sha256(path.read_bytes()).hexdigest()
    origin_digest=LOCK[origin_key]
    assert origin_digest==row['source_sha256'], (actor,'origin source hash mismatch')
    q=CONTEXT[actor]
    assert q['oracle']==row['fact_id'] and q['antecedent']==row['fact_id']
    assert actor in PRED['results'].__repr__() # report presence; detailed row below
    pred=next(x for x in PRED['results'] if x['actor']==actor)
    assert pred['question']==q['text'] and pred['oracle_fact_id']==row['fact_id']
    assert pred['classifier']=='SinRegla' and pred['pertinent_filter_passes'] is True
    assert 'Y ' not in q['text'] and not q['text'].startswith('¿Y')
    result.append({'actor':actor,'antecedent_id':row['fact_id'],'question':q['text'],
                   'oracle_response':row['response'],'origin_sha256':origin_digest,'fixture_sha256':fixture_digest,
                   'classifier':pred['classifier'],'pertinent':True})

# A0 baseline and current/B are checked statically for matching turn scope and B provenance.
a0=subprocess.run(['git','show','ee733de7a03083c3c1492aba041c21ed16ab37de:backend/src/shared/contexto.rs'],
                  cwd=REPO,check=True,capture_output=True,text=True).stdout
current=(REPO/'backend/src/shared/contexto.rs').read_text()
for label,source in [('A0',a0),('current',current)]:
    for token in ['t.agente=?3','i.escenario_id=?4','v.version=?5','i.fase=?6','t.fase=?6','t.hablante=?7']:
        assert token in source, (label,token)
assert 'referencias_turno' not in a0
assert 'referencias_turno' in current and 'pub fn proyectar' in current

report={
 'control':'P seed and public contextual prompts; static/read-only',
 'result':'PASS_FIXTURE_AND_SOURCE_SHAPE',
 'arms':{
  'A0':'legacy recent own-turn query scoped by attempt, actor, case, version, phase, speaker; no references_turno provenance query',
  'A':'same legacy seed row required; runtime artifact must identify exact A revision and preserve same row/text',
  'B':'same logical turn bytes plus references_turno link to same case-version/phase/speaker/fact; runtime control must verify projection',
 },
 'same_seed_fields':['case','source sha256','fact id','speaker','phase','logical turn id','prompt','response'],
 'questions':result,
 'limits':['No DB was created or mutated.','No product binary or HTTP server was run.','This validates fixture/oracle and static source shape, not runtime import, model answer, or A/B latency.'],
 'equivalencia_focal_rs':{
  'path':'pruebas/capacidad/fixtures/equivalencia_focal.rs',
  'use':'reference only: it is an in-process mock HTTP equivalence test for LR, with an unrelated question; it does not cover the three P actors or preseeded context.',
  'executed':False,
 }
}
(ROOT/'control-estado-P.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
print(json.dumps({'result':report['result'],'actors':len(result),'A0_scoped_seed':True,'B_provenance_required':True,'runtime_executed':False},indent=2))
