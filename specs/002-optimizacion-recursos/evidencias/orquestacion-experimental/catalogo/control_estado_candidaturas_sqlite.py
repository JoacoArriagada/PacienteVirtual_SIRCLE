#!/usr/bin/env python3
"""SQLite-only P context/state control. No product binary, server, model, or DB input."""
import hashlib, json, sqlite3, tempfile
from pathlib import Path

ROOT=Path(__file__).resolve().parent
STATE=json.loads((ROOT/'estado-inicial-P.json').read_text())
CONTEXT=json.loads((ROOT/'contextuales-P.json').read_text())
PRED=json.loads((ROOT/'P-predicates.json').read_text())
SEED={r['actor']:r for r in STATE['turnos_confirmados_antecedentes']}
CASE={'LR':'P01','Nannu':'P02','Dan Sparks':'P03'}
AGENT={'LR':'lr','Nannu':'nannu','Dan Sparks':'dan_sparks'}
OTHER={
 'LR':('lr-antecedentes-familiares','LR','Una historia familiar desconocida.'),
 'Nannu':('p02-tos-productiva','Acompañante','Ha estado tosiendo y ha expulsado flema.'),
 'Dan Sparks':None,
}
LEGACY_SQL='''SELECT t.id,t.hablante,t.pregunta,t.respuesta FROM turnos t
 JOIN intentos i ON i.id=t.intento_id JOIN versiones_clinicas v ON v.id=i.version_caso_id
 WHERE i.id=? AND i.estudiante_id=? AND t.agente=? AND i.escenario_id=? AND v.version=?
 AND i.fase=? AND t.fase=? AND t.hablante=? AND i.estado='atencion' AND i.pre <> 'pendiente'
 ORDER BY t.orden DESC LIMIT 3'''
FACT_SQL='''SELECT h.id,h.escenario_id,v.version,h.fase,h.hablante,h.respuesta,f.ruta
 FROM intentos i JOIN versiones_clinicas v ON v.id=i.version_caso_id
 JOIN hechos h ON h.version_clinica_id=i.version_caso_id AND h.escenario_id=i.escenario_id AND h.fase=i.fase
 JOIN fuentes f ON f.id=h.fuente_id AND f.rol='sp_actor'
 WHERE i.id=? AND i.estudiante_id=? AND i.escenario_id=? AND v.version=?
 AND i.fase=? AND h.hablante=? AND i.estado='atencion' AND i.pre <> 'pendiente'
 ORDER BY h.id'''
B_REF_SQL='''SELECT t.id,t.hablante,t.pregunta,t.respuesta,r.hecho_id,r.version_clinica_id,r.fase_hecho,r.hablante_hecho
 FROM turnos t JOIN referencias_turno r ON r.intento_id=t.intento_id AND r.orden=t.orden
 JOIN intentos i ON i.id=t.intento_id JOIN versiones_clinicas v ON v.id=i.version_caso_id
 WHERE i.id=? AND i.estudiante_id=? AND t.agente=? AND i.escenario_id=? AND v.version=?
 AND i.fase=? AND t.fase=? AND t.hablante=? AND i.estado='atencion' AND i.pre <> 'pendiente'
 AND r.hecho_id=? AND r.version_clinica_id=i.version_caso_id AND r.fase_hecho=i.fase AND r.hablante_hecho=t.hablante
 ORDER BY t.orden DESC LIMIT 3'''

def new_db(path, actor, arm):
    db=sqlite3.connect(path)
    db.executescript('''PRAGMA foreign_keys=ON;
    CREATE TABLE versiones_clinicas(id INTEGER PRIMARY KEY,escenario_id TEXT,version TEXT,estado TEXT);
    CREATE TABLE intentos(id TEXT PRIMARY KEY,actividad_id TEXT,estudiante_id TEXT,escenario_id TEXT,
      version_caso_id INTEGER,pre TEXT,estado TEXT,fase TEXT,revision INTEGER);
    CREATE TABLE fuentes(id INTEGER PRIMARY KEY,escenario_id TEXT,rol TEXT,ruta TEXT);
    CREATE TABLE hechos(id TEXT,escenario_id TEXT,version_clinica_id INTEGER,fase TEXT,hablante TEXT,respuesta TEXT,fuente_id INTEGER);
    CREATE TABLE turnos(id TEXT PRIMARY KEY,intento_id TEXT,orden INTEGER,agente TEXT,hablante TEXT,
      pregunta TEXT,respuesta TEXT,tipo_respuesta TEXT,operacion_id TEXT,revision INTEGER,fase TEXT);
    CREATE TABLE referencias_turno(intento_id TEXT,orden INTEGER,posicion INTEGER,version_clinica_id INTEGER,
      fase_hecho TEXT,hablante_hecho TEXT,hecho_id TEXT,orden_antecedente INTEGER);
    ''')
    seed=SEED[actor]; context=CONTEXT[actor]; case=CASE[actor]; versionid=10+list(CASE).index(actor)
    version='ensayo-fixture-'+seed['source_sha256'][:16]; attempt=f'{arm}-{actor.lower().replace(" ","-")}'
    agent=AGENT[actor]; speaker=seed['speaker']
    db.execute('INSERT INTO versiones_clinicas VALUES (?,?,?,?)',(versionid,case,version,'ensayo'))
    db.execute('INSERT INTO intentos VALUES (?,?,?,?,?,?,?,?,?)',(attempt,'p-ensayo',f'estudiante-{actor}',case,versionid,'omitido','atencion','inicial',1))
    db.execute('INSERT INTO fuentes VALUES (1,?,?,?)',(case,'sp_actor',f'{case}/sp_actor.fixture'))
    facts=json.loads((ROOT/f'sources/importer/{"lr" if actor=="LR" else "nannu" if actor=="Nannu" else "dan"}-hechos_iniciales.json').read_text())
    for fact in facts:
        db.execute('INSERT INTO hechos VALUES (?,?,?,?,?,?,?)',(fact['id'],case,versionid,'inicial',fact.get('hablante',speaker),fact['respuesta'],1))
    db.execute('INSERT INTO turnos VALUES (?,?,?,?,?,?,?,?,?,?,?)',
       (f'{actor}-seed',attempt,1,agent,speaker,seed['prompt'],seed['response'],'hecho',f'{actor}-seed-op',1,'inicial'))
    # Same harmless decoys exist in all arms; correct A0/B scoping must exclude them.
    db.execute('INSERT INTO turnos VALUES (?,?,?,?,?,?,?,?,?,?,?)',
       (f'{actor}-wrong-phase',attempt,2,agent,speaker,'decoy-phase','not an antecedent','hecho',f'{actor}-op-2',1,'posterior'))
    db.execute('INSERT INTO turnos VALUES (?,?,?,?,?,?,?,?,?,?,?)',
       (f'{actor}-wrong-agent',attempt,3,'evaluador',speaker,'decoy-agent','not an antecedent','hecho',f'{actor}-op-3',1,'inicial'))
    if arm=='B':
        db.execute('INSERT INTO referencias_turno VALUES (?,?,?,?,?,?,?,?)',
          (attempt,1,0,versionid,'inicial',speaker,seed['fact_id'],None))
        # Deliberately poison references: projection must reject wrong phase/speaker provenance.
        db.execute('INSERT INTO referencias_turno VALUES (?,?,?,?,?,?,?,?)',
          (attempt,2,0,versionid,'posterior',speaker,seed['fact_id'],None))
        db.execute('INSERT INTO referencias_turno VALUES (?,?,?,?,?,?,?,?)',
          (attempt,3,0,versionid,'inicial','otra voz',seed['fact_id'],None))
    db.commit()
    return db, (attempt,version,versionid,agent,speaker)

def main():
    report={'status':'PASS_SQLITE_FIXTURE_SCOPE','control':'isolated sqlite rows, same public seed and actor fixtures',
            'arms':{},'no_router_or_model':True,'no_offer_sent':True}
    with tempfile.TemporaryDirectory(prefix='sircle-p-sqlite-') as td:
      for actor in CASE:
        result={'question':CONTEXT[actor]['text'],'oracle_fact_id':CONTEXT[actor]['oracle']}
        assert SEED[actor]['fact_id']==CONTEXT[actor]['oracle']
        arm_rows={}
        for arm in ['A0','A','B']:
          db,meta=new_db(Path(td)/f'{actor}-{arm}.sqlite',actor,arm)
          attempt,version,versionid,agent,speaker=meta
          common=(attempt,f'estudiante-{actor}',agent,CASE[actor],version,'inicial','inicial',speaker)
          legacy=db.execute(LEGACY_SQL,common).fetchall()
          facts=db.execute(FACT_SQL,(attempt,f'estudiante-{actor}',CASE[actor],version,'inicial',speaker)).fetchall()
          target=[r for r in facts if r[0]==CONTEXT[actor]['oracle']]
          if arm=='B':
            refs=db.execute(B_REF_SQL,(*common,CONTEXT[actor]['oracle'])).fetchall()
            b_ids=[r[4] for r in refs]
          else:
            refs=[]; b_ids=[]
          assert [r[0] for r in legacy]==[f'{actor}-seed'],(actor,arm,'legacy scope leaked a decoy',legacy)
          assert len(target)==1 and target[0][1]==CASE[actor] and target[0][2]==version and target[0][3]=='inicial' and target[0][4]==speaker
          if arm=='B': assert [r[0] for r in refs]==[f'{actor}-seed'] and b_ids==[CONTEXT[actor]['oracle']],(actor,refs)
          assert legacy[0][2:4]==(SEED[actor]['prompt'],SEED[actor]['response'])
          arm_rows[arm]={'version':version,'source_sha256':SEED[actor]['source_sha256'],
                         'logical_seed_id':SEED[actor]['logical_turn_id'],
                         'fact_id':SEED[actor]['fact_id'],'case':CASE[actor],'phase':'inicial','speaker':speaker,
                         'seed_turn':legacy[0][0],'seed_prompt':legacy[0][2],
                         'seed_response':legacy[0][3],'legacy_candidates':[r[0] for r in facts],
                         'b_context_refs':b_ids,'oracle_candidate_present':True,
                         'wrong_phase_or_agent_decoys_excluded':True}
          # Check candidate authorization rejection against source-specific fact/speaker scope.
          if actor=='Nannu':
            assert not any(r[0]=='p02-tos-productiva' for r in facts)
          if actor=='Dan Sparks': assert [r[0] for r in facts]==['p03-inicio']
          db.close()
        assert len({arm_rows[a]['seed_prompt'] for a in arm_rows})==1
        assert len({arm_rows[a]['seed_response'] for a in arm_rows})==1
        assert len({arm_rows[a]['version'] for a in arm_rows})==1
        assert len({arm_rows[a]['source_sha256'] for a in arm_rows})==1
        assert len({arm_rows[a]['logical_seed_id'] for a in arm_rows})==1
        result['by_arm']=arm_rows
        result['candidate_note']='Legacy A0/A expose full same-speaker pool; B reference filter returns only the matching oracle fact. The accepted oracle candidate is identical.'
        report['arms'][actor]=result
    report['invariants']=['same actor/case/version/phase/speaker/source hash/fact/prompt/response across A0/A/B',
                          'A0/A legacy context excludes wrong-phase and wrong-agent turns',
                          'B reference projection excludes wrong-phase and wrong-speaker refs',
                          'P02 companion fact is excluded from patient-speaker candidates']
    out=ROOT/'control-sqlite-P.json'
    out.write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
    print(json.dumps({'status':report['status'],'actors':len(report['arms']),'arm_states':9,'offers_sent':False,
                      'candidate_semantics':'same oracle candidate; B pool is filtered'},indent=2))

if __name__=='__main__': main()
