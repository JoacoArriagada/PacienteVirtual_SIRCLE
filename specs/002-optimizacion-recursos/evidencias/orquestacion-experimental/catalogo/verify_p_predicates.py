#!/usr/bin/env python3
"""Lightweight mirror of current classifier/pertinent predicates; no build or product edits."""
import csv,json,hashlib,re
from pathlib import Path
R=Path(__file__).resolve().parent
REPO=Path('/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE')

def normalizar(text):
    text=text.strip().lstrip('¿¡').rstrip('?! .')
    return ' '.join(text.split()).lower()

def classif(text, quick):
    key=normalizar(text)
    if key in quick:return 'Rapida'
    if key in {'','cómo','qué','cuándo','qué pasó'}:return 'Aclarar'
    words=key.split()
    if key in {'y eso','y luego','y lo anterior'}:return 'Alusion'
    if any(ch in key for ch in ',;?') or any(w in {'y','o','pero'} for w in words):return 'Compuesta'
    if any(w in {'no','nunca','tampoco','sin'} for w in words):return 'Polaridad'
    if any(w in {'ayer','antes','después','todavía','peor','mejor'} for w in words):return 'Temporal'
    return 'SinRegla'

def lr_pertinent(id,text):
    text=text.lower().translate(str.maketrans({'á':'a','é':'e','í':'i','ó':'o','ú':'u','ü':'u'}))
    def has(parts):return any(p in text for p in parts)
    if id=='lr-inicio':return has(['cuand','desde','empez','comenz','inicio','tiempo','dia','notar']) and has(['aire','respir','ahog','sofoc','disnea','sintoma'])
    if id=='lr-antecedentes-familiares':return has(['famil','madre','padre','mama','papa','herman','biologic','hered']) and has(['anteced','enferm','problema','asma','respir','historia','salud','padece','sabes','conoces'])
    return False

def nannu_pertinent(id,text):
    words=[w.lower() for w in re.split(r'[^A-Za-zÁÉÍÓÚÜÑáéíóúüñ]+',text) if w]
    roots={'p02-dolor':['dolor','duele','molest'],'p02-tos-productiva':['tos','flema','expector']}.get(id,[])
    return any(w.startswith(root) for w in words for root in roots)

def dan_pertinent(id,text):
    text=text.lower();chrono=['cuándo','cuando','desde','empez','comenz','inicio','cuánto','cuanto','haciendo'];reference=['aire','respir','ahog','disnea','síntom','jardín','jardin','pasó','paso']
    return id=='p03-inicio' and any(t in text for t in chrono) and any(t in text for t in reference)

cat=json.loads((R/'sources/importer/intenciones.json').read_text(encoding='utf-8'))
quick={normalizar(v):(rule['intencion'],rule['hecho']) for rule in cat['reglas'] for v in rule['variantes']}
ctx=json.loads((R/'contextuales-P.json').read_text(encoding='utf-8'))
seed=json.loads((R/'estado-inicial-P.json').read_text(encoding='utf-8'))
pert={'LR':lr_pertinent,'Nannu':nannu_pertinent,'Dan Sparks':dan_pertinent}
rows=[]
for actor,c in ctx.items():
    q=c['text']; out=classif(q,quick); fact=c['oracle']
    allowed=pert[actor]
    check=allowed(fact,q)
    assert out=='SinRegla',(actor,out,q)
    assert check,(actor,fact,q)
    rows.append({'actor':actor,'question':q,'classifier':out,'first_token_is_y':normalizar(q).split()[0]=='y','rapid_exact_match':normalizar(q) in quick,'oracle_fact_id':fact,'pertinent_filter_passes':check,'antecedent_id':c['antecedent']})
# Compare the prior P texts: standalone initial conjunction is the Compuesta trigger.
previous={'LR':'¿Y desde cuándo le pasa eso?','Nannu':'¿Y en qué lado le duele?','Dan Sparks':'¿Y qué estaba haciendo cuando empezó?'}
previous_results={a:{'question':q,'classifier':classif(q,quick),'pertinent':pert[a](ctx[a]['oracle'],q)} for a,q in previous.items()}
assert all(v['classifier']=='Compuesta' for v in previous_results.values())
# Explicitly record the weak wording behavior requested for review.
weak='¿En qué lado le duele?'
weak_p02=nannu_pertinent('p02-dolor',weak)
assert weak_p02 is True
source_paths={
 'classifier':REPO/'backend/src/modules/entrevista/intenciones.rs',
 'LR predicate':REPO/'backend/src/agentes/lr/entrevista.rs',
 'Nannu predicate':REPO/'backend/src/agentes/nannu/entrevista.rs',
 'Dan predicate':REPO/'backend/src/agentes/dan_sparks/entrevista.rs',
 'contextual candidate filter':REPO/'backend/src/modules/entrevista/turnos.rs',
 'A0 history reader':REPO/'backend/src/shared/contexto.rs',
}
report={'checked':len(rows),'results':rows,'previous_y_initial_questions':previous_results,'weak_nannu_question':'¿En qué lado le duele?','weak_nannu_p02_dolor_passes':weak_p02,'interpretation':'Current Nannu pertinence is any-of dolor/duele/molest. P wording contains explicit “dolor”; existing product predicate still permits a question containing only “duele”.', 'source_sha256':{k:hashlib.sha256(p.read_bytes()).hexdigest() for k,p in source_paths.items()},'compiled':False,'product_changed':False,'C_used':False}
(R/'P-predicates.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
print(json.dumps({k:v for k,v in report.items() if k!='source_sha256'},ensure_ascii=False,indent=2))
