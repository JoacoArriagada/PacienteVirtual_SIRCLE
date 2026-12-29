#!/usr/bin/env python3
"""Opt-in HTTP probe for the three public P contextual queries (no server startup)."""
import argparse, datetime as dt, hashlib, json, time, urllib.error, urllib.request
from pathlib import Path

HERE=Path(__file__).resolve().parent
CONTEXT=json.loads((HERE/'contextuales-P.json').read_text())
SEED={x['actor']:x for x in json.loads((HERE/'estado-inicial-P.json').read_text())['turnos_confirmados_antecedentes']}
CASES={'LR':'P01','Nannu':'P02','Dan Sparks':'P03'}

def request(url,method='GET',cookie=None,key=None,body=None,timeout=240):
    headers={'Accept':'application/json'}
    if cookie: headers['Cookie']=cookie
    if key: headers['Idempotency-Key']=key
    raw=None
    if body is not None:
        raw=json.dumps(body,ensure_ascii=False).encode()
        headers['Content-Type']='application/json'
    req=urllib.request.Request(url,data=raw,headers=headers,method=method)
    try:
        with urllib.request.urlopen(req,timeout=timeout) as r:
            payload=r.read(); return r.status,json.loads(payload) if payload else None
    except urllib.error.HTTPError as e:
        raw=e.read()
        try: payload=json.loads(raw)
        except Exception: payload={'body':raw.decode(errors='replace')}
        return e.code,payload

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('config',type=Path,help='JSON de accesos/attempts preparado por el operador; nunca se copia al resultado')
    ap.add_argument('--send',action='store_true',help='envía las tres preguntas P; por defecto solo valida configuración')
    ap.add_argument('--output',type=Path,default=Path('P-http-control-result.json'))
    args=ap.parse_args()
    config=json.loads(args.config.read_text())
    arms=config.get('arms',{})
    if not arms: raise SystemExit('config necesita arms; usa --help y configura A0/A/B con intentos presembrados')
    for arm,entry in arms.items():
        assert entry.get('base_url','').startswith(('http://','https://'))
        assert set(entry.get('actors',{}))==set(CONTEXT), f'{arm}: se necesitan exactamente los tres actores'
        for actor,a in entry['actors'].items():
            assert a.get('attempt_id') and a.get('cookie'), f'{arm}/{actor}: faltan attempt_id/cookie'
    if not args.send:
        print(json.dumps({'dry_run':True,'arms':list(arms),'actors_per_arm':3,'requests_sent':0,
                          'questions':[x['text'] for x in CONTEXT.values()],
                          'note':'Las cookies solo se consumen en memoria; config debe quedar fuera del paquete de evidencia.'},ensure_ascii=False,indent=2))
        return
    rows=[]; arm_preflight={}; versions={}
    for arm,entry in arms.items():
      base=entry['base_url'].rstrip('/')
      ready_start=time.monotonic_ns()
      state_code,state=request(f'{base}/api/estado')
      model_ready=bool(isinstance(state,dict) and state.get('modelo',{}).get('disponible'))
      arm_preflight[arm]={'http':state_code,'model_ready':model_ready,
                          'ready_check_latency_ms':round((time.monotonic_ns()-ready_start)/1e6,3)}
      for actor,access in entry['actors'].items():
        target=SEED[actor]; context=CONTEXT[actor]; cookie=access['cookie']; intento=access['attempt_id']
        start=time.monotonic_ns(); stamp=dt.datetime.now(dt.timezone.utc).isoformat()
        code,before=request(f'{base}/api/intentos/{intento}',cookie=cookie)
        turns=before.get('turnos',[]) if isinstance(before,dict) else []
        same=[t for t in turns if t.get('pregunta')==target['prompt'] and t.get('respuesta')==target['response']]
        case_ok=isinstance(before,dict) and before.get('caso')==CASES[actor] and before.get('fase')=='inicial'
        speaker_ok=len(same)==1 and same[0].get('hablante')==actor
        version=before.get('version_caso') if isinstance(before,dict) else None
        versions.setdefault(actor,[]).append(version)
        record={'arm':arm,'actor':actor,'preflight_http':code,'seed_matches':len(same),
                'seed_turn_id':same[-1].get('turno_id') if same else None,'question':context['text'],
                'seed_turn_count':len(turns),'case_phase_match':case_ok,'speaker_match':speaker_ok,
                'version_caso':version,
                'oracle_fact_id':context['oracle'],'runtime_sent':False,'started_at_utc':stamp}
        if code!=200 or len(turns)!=1 or len(same)!=1 or not case_ok or not speaker_ok or not model_ready:
            record['status']=('BLOCKED_MODEL_NOT_READY' if not model_ready else 'BLOCKED_SEED_NOT_EXACTLY_ONE')
            record['elapsed_ms']=round((time.monotonic_ns()-start)/1e6,3)
            rows.append(record); continue
        if target['fact_id']!=context['oracle']:
            raise AssertionError((arm,actor,'oracle and seed fact differ'))
        key=hashlib.sha256(f"SC15-P:{arm}:{actor}:{intento}".encode()).hexdigest()[:32]
        record['runtime_sent']=True; offer_start=time.monotonic_ns()
        code,ack=request(f'{base}/api/intentos/{intento}/turnos','POST',cookie,key,{'texto':context['text']})
        record.update({'offer_http':code,'offer_latency_ms':round((time.monotonic_ns()-offer_start)/1e6,3),
                       'ack':ack if isinstance(ack,dict) else {'value':ack}})
        expected_fragment={'LR':'dos días','Nannu':'lado derecho','Dan Sparks':'jardín'}[actor]
        response=(ack.get('respuesta','') if isinstance(ack,dict) else '')
        record['oracle_response_fragment_present']=expected_fragment.lower() in response.lower()
        record['response_type']=ack.get('tipo_respuesta') if isinstance(ack,dict) else None
        record['status']='PASS' if code in (200,201) and record['oracle_response_fragment_present'] else 'FAIL_ORACLE_OR_HTTP'
        record['elapsed_ms']=round((time.monotonic_ns()-start)/1e6,3)
        rows.append(record)
    for actor in CONTEXT:
        observed=[v for v in versions.get(actor,[]) if v is not None]
        if observed and len(set(observed))>1:
            for row in rows:
                if row['actor']==actor:
                    row['status']='FAIL_VERSION_MISMATCH'
    out={'control':'public P contextual runtime probe','arms':list(arms),'arm_preflight':arm_preflight,
         'versions_match_across_arms':all(len(set(v))<=1 for v in versions.values()),'rows':rows,
         'startup_load_separated':True,'startup_and_model_load_measured_here':False,
         'offer_latency_is_http_request_only':True,
         'warnings':['Run only on isolated, pre-seeded attempts after the owner authorizes the runtime window.',
                     'One question mutates each attempt; use fresh identical snapshots for each arm.',
                     'This is a three-query probe, not the 108-offer T005 campaign or SC-15 acceptance.']}
    args.output.write_text(json.dumps(out,ensure_ascii=False,indent=2)+'\n')
    print(json.dumps({'output':str(args.output),'rows':len(rows),'pass':sum(r.get('status')=='PASS' for r in rows),
                      'blocked':sum(str(r.get('status','')).startswith('BLOCKED') for r in rows)},indent=2))
if __name__=='__main__': main()
