#!/usr/bin/env python3
import csv,json,hashlib
from collections import Counter,defaultdict
from pathlib import Path
R=Path(__file__).resolve().parent
rows=list(csv.DictReader((R/'calendario-P-provisional.csv').open(encoding='utf-8'),delimiter='\t'))
cat=json.loads((R/'sources/importer/intenciones.json').read_text(encoding='utf-8'))
strings={v for rule in cat['reglas'] for v in rule.get('variantes',[])}
assert len(rows)==108
cycles=sorted({int(x['ciclo']) for x in rows})
assert cycles==list(range(1,37))
assert all(int(x['t_relativo_ms'])==(int(x['ciclo'])-1)*25000 for x in rows)
assert all(sum(int(x['ciclo'])==c for x in rows)==3 for c in cycles)
actors=defaultdict(Counter)
texts=defaultdict(Counter)
for x in rows:
    actors[x['actor']][x['clase']]+=1
    if x['clase']=='rapida':
        assert x['pregunta_texto'] in strings
        texts[x['actor']][x['pregunta_id']]+=1
    else:
        assert x['pregunta_texto'] and x['antecedente_id'] and x['oraculo_estado'].startswith('SOURCE_AND_RESPONSE')
assert all(actors[a]['rapida']==24 and actors[a]['contextual']==12 for a in ['LR','Nannu','Dan Sparks'])
assert all(len(texts[a])==2 and sorted(texts[a].values())==[12,12] for a in texts)
ctx=json.loads((R/'contextuales-P.json').read_text(encoding='utf-8'))
assert {x['actor']:x['pregunta_texto'] for x in rows if x['clase']=='contextual'}=={a:v['text'] for a,v in ctx.items()}
assert {x['actor']:x['antecedente_id'] for x in rows if x['clase']=='contextual'}=={a:v['antecedent'] for a,v in ctx.items()}
assert {x['actor']:x['oraculo_hecho'] for x in rows if x['clase']=='contextual'}=={a:v['oracle'] for a,v in ctx.items()}
seed=json.loads((R/'estado-inicial-P.json').read_text(encoding='utf-8'))
assert {x['actor']:x['fact_id'] for x in seed['turnos_confirmados_antecedentes']}=={a:v['antecedent'] for a,v in ctx.items()}
assert all(x['source_fixture'] for x in seed['turnos_confirmados_antecedentes'])
m=json.loads((R/'P-manifiesto-provisional.json').read_text(encoding='utf-8'))
assert m['seeds']['AB_order']==['AB','BA','BA','AB','AB','BA']
assert len(m['seeds']['AA'])==5 and len(m['seeds']['AB'])==6
def sha(p): return hashlib.sha256((R/p).read_bytes()).hexdigest()
assert m['artifacts_sha256']['calendar_tsv']==sha('calendario-P-provisional.csv')
assert m['artifacts_sha256']['context_templates_json']==sha('contextuales-P.json')
assert m['artifacts_sha256']['initial_state_json']==sha('estado-inicial-P.json')
assert m['artifacts_sha256']['rapid_catalog_json']==sha('sources/importer/intenciones.json')
assert m['checks']['context_question_texts_authorized_and_oracle_verified'] is True
assert m['checks']['contextual_coreference_route_control_verified'] is False
report={'rows':len(rows),'cycles':len(cycles),'time_grid_ok':True,'offers_per_cycle':3,'per_actor':{a:dict(v) for a,v in actors.items()},'quick_variant_counts':{a:dict(v) for a,v in texts.items()},'seed_shape':'5 AA + 6 AB; order AB,BA,BA,AB,AB,BA','provisional_not_frozen':True,'contextual_questions_with_source_text':36,'reproducible_initial_antecedents':3,'contextual_coreference_controls_pending':36,'C_used':False}
(R/'P-validacion.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
print(json.dumps(report,ensure_ascii=False,indent=2))
