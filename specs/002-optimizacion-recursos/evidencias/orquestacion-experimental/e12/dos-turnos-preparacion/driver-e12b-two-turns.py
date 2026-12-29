import datetime, hashlib, json, os, pathlib, signal, subprocess, sys, time, urllib.error, urllib.request
ROOT=pathlib.Path(os.environ['SIRCLE_R4_EVIDENCE_ROOT'])
PREP=pathlib.Path(os.environ.get('SIRCLE_R4_PREP_DIR',str(ROOT/'r4-prep')))
PROJECT=os.environ['SIRCLE_R4_PROJECT']
PORT=int(os.environ['SIRCLE_R4_HOST_PORT'])
API=os.environ.get('SIRCLE_R4_API',f'http://127.0.0.1:{PORT}/api').rstrip('/')
RUN=pathlib.Path(os.environ['SIRCLE_R4_RUN_DIR'])
FIXTURE=pathlib.Path(os.environ.get('SIRCLE_R4_FIXTURE',str(pathlib.Path(__file__).with_name('one_of_four_two_turns.json'))))
SOURCE=pathlib.Path(os.environ.get('SIRCLE_R4_SOURCE_WORKTREE','/home/joaquin/sircle-exp-e12-omision'))
EXPORT_BIN=os.environ['SIRCLE_R4_EXPORT_TEST_BIN']
ENV_FILE=pathlib.Path(os.environ.get('SIRCLE_R4_COMPOSE_ENV_FILE',str(PREP/'r4-compose.env')))
CALIBRATED_ENV=os.environ['SIRCLE_ENTORNO_CALIBRADO']
EXPECTED_COTA=int(os.environ.get('SIRCLE_R4_EXPECTED_COTA','2587'))
MAX_COTA=int(os.environ.get('SIRCLE_R4_MAX_COTA','2695'))
SUFFIX=os.environ['SIRCLE_R4_RUN_SUFFIX']
if os.environ.get('SIRCLE_R4_ENABLE_PHYSICAL')!='YES': raise SystemExit('set SIRCLE_R4_ENABLE_PHYSICAL=YES only after explicit root authorization')
if RUN.exists(): raise SystemExit('refusing to reuse an evidence directory or DB run')
RUN.mkdir(mode=0o700,parents=True)
PRIVATE=RUN/'private-sessions.json'; OPS=RUN/'operations.jsonl'
STUDENT=None; TEACHER=None

def log(kind, path, status, body, key=None):
    row={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'method':kind,'path':path,'http':status,'body':body,'idempotency_key':key}
    with OPS.open('a') as f: f.write(json.dumps(row,ensure_ascii=False,separators=(',',':'))+'\n')
    os.chmod(OPS,0o600)

def request(method,path,cookie=None,body=None,key=None,revision=None,timeout=20):
    h={'Accept':'application/json','Cache-Control':'no-cache'}
    if cookie: h['Cookie']=cookie
    data=None
    if body is not None: h['Content-Type']='application/json'; data=json.dumps(body,ensure_ascii=False,separators=(',',':')).encode()
    if key: h['Idempotency-Key']=key
    if revision is not None: h['X-Revision-Esperada']=str(revision)
    req=urllib.request.Request(API+path,headers=h,data=data,method=method)
    try:
        with urllib.request.urlopen(req,timeout=timeout) as res:
            raw=res.read(); obj=json.loads(raw) if raw else None; status=res.status
            cookie_out=res.headers.get('Set-Cookie')
    except urllib.error.HTTPError as e:
        raw=e.read(); obj=json.loads(raw) if raw else None; status=e.code; cookie_out=e.headers.get('Set-Cookie')
    log(method,path,status,obj,key)
    return status,obj,cookie_out

def require(status, expected, body, what):
    if status!=expected: raise RuntimeError(f'{what} HTTP {status}: {body}')

def save_private(value):
    PRIVATE.write_text(json.dumps(value,indent=2)+'\n'); PRIVATE.chmod(0o600)

def fresh_resource_check():
    state=request('GET','/estado')[1]
    assert state['base']['disponible'] and state['modelo']['disponible']
    assert state['despacho']=={'disponible':False,'motivo':'calibracion_pendiente'},state['despacho']
    inf=PROJECT+'-inferencia-1'
    q=subprocess.check_output(['docker','exec',inf,'sh','-lc','curl -fsS http://127.0.0.1:11435/api/ps'],text=True)
    ps=json.loads(q); wanted='d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04'
    model=next((m for m in ps['models'] if m['digest']==wanted and m['context_length']==4096 and m['size_vram']==0),None)
    assert model,ps
    runner=subprocess.check_output(['docker','exec',inf,'sh','-lc','ps -efww | grep "ollama/llama-server" | grep -v grep'],text=True).strip()
    assert ' -c 4096 ' in runner and '--context-shift' not in runner and '--keep ' not in runner,runner
    mem={k:int(v.split()[0]) for line in pathlib.Path('/proc/meminfo').read_text().splitlines() if line.startswith(('MemAvailable:','SwapFree:')) for k,v in [line.split(':',1)]}
    psi={line.split()[0]:{a.split('=')[0]:float(a.split('=')[1]) for a in line.split()[1:]} for line in pathlib.Path('/proc/pressure/memory').read_text().splitlines()}
    ac=int(pathlib.Path('/sys/class/power_supply/AC0/online').read_text());bat=int(pathlib.Path('/sys/class/power_supply/BAT0/capacity').read_text());temp=int(pathlib.Path('/sys/class/hwmon/hwmon5/temp1_input').read_text())
    assert mem['MemAvailable']>=8*1024*1024 and psi['full']['avg10']<5 and ac==0 and bat>15 and temp<65000,(mem,psi,ac,bat,temp)
    containers=json.loads(subprocess.check_output(['docker','inspect']+[PROJECT+'-'+n+'-1' for n in ('sqlite-init','backend','frontend','inferencia')],text=True))
    expected={'sqlite-init':134217728,'backend':268435456,'frontend':134217728,'inferencia':5905580032};quotas={}
    for c in containers:
        name=c['Config']['Labels'].get('com.docker.compose.service')
        if name in expected:quotas[name]={'memory':c['HostConfig']['Memory'],'memswap':c['HostConfig']['MemorySwap']}
    assert set(quotas)==set(expected) and all(quotas[n]['memory']==v and quotas[n]['memswap']==v for n,v in expected.items()),quotas
    cgroup={}
    for n in ('backend','frontend','inferencia'):
        cid=next(c['Id'] for c in containers if c['Config']['Labels'].get('com.docker.compose.service')==n)
        cgroup[n]={key:subprocess.check_output(['docker','exec',cid,'cat','/sys/fs/cgroup/'+key],text=True).strip() for key in ('memory.max','memory.swap.max','memory.swap.current','memory.events')}
    infcg=cgroup['inferencia'];events={x.split()[0]:int(x.split()[1]) for x in infcg['memory.events'].splitlines()}
    current=int(subprocess.check_output(['docker','exec',inf,'cat','/sys/fs/cgroup/memory.current'],text=True).strip())
    assert infcg['memory.max']=='5905580032' and infcg['memory.swap.max']=='0' and infcg['memory.swap.current']=='0' and events['oom']==0 and events['oom_kill']==0 and current*100<5905580032*95,cgroup
    window={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'state':state,'model_ps':ps,'runner':runner,'host':{'meminfo_kib':mem,'pressure_memory':psi,'AC0':ac,'battery_percent':bat,'cpu_temp_mC':temp},'cgroups':cgroup,'compose_quotas':quotas}
    return state,ps,window

if not PRIVATE.exists():
    students,body,cookie=request('POST','/sesiones',body={'identidad':'estudiante-lr'},key=None)
    require(students,201,body,'session student'); assert body=={'id':'estudiante-lr','rol':'estudiante'}
    import http.cookies
    jar=http.cookies.SimpleCookie(); jar.load(cookie); student='sircle_sesion='+jar['sircle_sesion'].value
    teachers,body,cookie=request('POST','/sesiones',body={'identidad':'docente-demo'})
    require(teachers,201,body,'session teacher'); assert body=={'id':'docente-demo','rol':'docente'}
    jar=http.cookies.SimpleCookie(); jar.load(cookie); teacher='sircle_sesion='+jar['sircle_sesion'].value
    save_private({'student_cookie':student,'teacher_cookie':teacher,'created_utc':datetime.datetime.now(datetime.timezone.utc).isoformat()})
else:
    private=json.loads(PRIVATE.read_text()); student=private['student_cookie']; teacher=private['teacher_cookie']

state,ps,_=fresh_resource_check()
status,attempt,_=request('POST','/intentos',student,{'actividad_id':'lr-ensayo'},'e12-r4-b-'+SUFFIX+'-intento')
require(status,201,attempt,'create B attempt'); aid=attempt['intento_id']
assert attempt['tipo']=='ensayo' and attempt['caso']=='P01' and attempt['rubrica_sha256']=='20ff3e9b8cf0afc3c3ef0d47b8766319eea392b98af4c889c56815d3c6b0728b',attempt
status,pre,_=request('PUT',f'/intentos/{aid}/encuestas/pre',student,{'estado':'omitido'},'e12-r4-b-'+SUFFIX+'-pre')
require(status,200,pre,'omit pre survey')
status,turn,_=request('POST',f'/intentos/{aid}/turnos',student,{'sugerencia_id':'inicio','texto':'¿Desde cuándo comenzó?'},'e12-r4-b-'+SUFFIX+'-turno')
require(status,201,turn,'initial deterministic turn')
assert turn.get('respuesta')=='Empecé a notar que me faltaba el aire hace dos días.',turn
status,evolucion,_=request('POST',f'/intentos/{aid}/turnos',student,
    {'sugerencia_id':'evolucion','texto':'¿Cómo ha cambiado la falta de aire desde que comenzó?'},'e12-r4-b-'+SUFFIX+'-turno-evolucion')
require(status,201,evolucion,'source-backed progression turn')
assert evolucion.get('hablante')=='LR' and evolucion.get('respuesta')=='Hoy siento que me falta más el aire que hace dos días.',evolucion
status,evolucion_trace,_=request('GET',f'/intentos/{aid}/turnos/{evolucion["turno_id"]}/traza',teacher)
require(status,200,evolucion_trace,'progression turn provenance')
hecho=evolucion_trace.get('hecho') or {}
assert hecho.get('id')=='lr-evolucion-disnea' and hecho.get('fase')=='inicial' and hecho.get('hablante')=='LR',evolucion_trace
assert hecho.get('linea')==7 and hecho.get('fuente','').endswith('sp_actor/Case A-Asthma.md'),evolucion_trace
assert 'Now feeling more short of breath.' in hecho.get('pasaje',''),evolucion_trace
status,med,_=request('POST',f'/intentos/{aid}/mediciones',student,{'instrumento':'presion','accion':'toma_completa'},'e12-r4-b-'+SUFFIX+'-presion')
require(status,201,med,'complete pressure')
assert med.get('valor',{}).get('sistolica')==148 and med.get('valor',{}).get('diastolica')==85,med
status,orden,_=request('POST',f'/intentos/{aid}/ordenes',student,{'examen':'ecg-inicial','accion':'confirmar'},'e12-r4-b-'+SUFFIX+'-ecg')
require(status,201,orden,'confirm ECG')
status,orden_det,_=request('GET',f'/intentos/{aid}/ordenes/{orden["orden_id"]}',student)
require(status,200,orden_det,'read ECG report')
assert 'taquicardia sinusal' in json.dumps(orden_det,ensure_ascii=False).lower(),orden_det
status,current,_=request('GET',f'/intentos/{aid}',student)
require(status,200,current,'pre-reasoning state')
fixture=json.loads(FIXTURE.read_text()); refs={'inicio':('turno',turn['turno_id']),'evolucion':('turno',evolucion['turno_id']),
    'ecg':('informe',orden_det['informe_id']),'presion':('medicion',med['medicion_id'])}
hyp=[]
for h in fixture['hipotesis']:
    ev=[]
    for key in h['registros']:
        typ,origin=refs[key];ev.append({'tipo':typ,'origen_id':origin})
    hyp.append({'rol':h['rol'],'titulo':h['titulo'],'explicacion':h['explicacion'],'evidencias':ev})
status,borrador,_=request('PUT',f'/intentos/{aid}/razonamiento',student,{'revision_esperada':current['revision'],'hipotesis':hyp},'e12-r4-b-'+SUFFIX+'-razonamiento')
require(status,200,borrador,'save exact B reasoning')
status,prestate,_=request('GET',f'/intentos/{aid}',student)
require(status,200,prestate,'final prestate')
assert prestate.get('estado')=='atencion' and prestate.get('pre')=='omitido' and prestate.get('rubrica_sha256')=='20ff3e9b8cf0afc3c3ef0d47b8766319eea392b98af4c889c56815d3c6b0728b',prestate
assert prestate.get('entrega') is None or prestate.get('entrega')=={},prestate
pre_file=RUN/'prestate-B-saneado.json';pre_file.write_text(json.dumps(prestate,ensure_ascii=False,indent=2)+'\n');pre_file.chmod(0o600)

# The observer and cgroup sampler are ready before t0; first HTTP poll is scheduled at t0+1 second.
startfile=RUN/'observer-start.json'; ready=RUN/'observer-ready'; stopfile=RUN/'observer-stop'; observerfile=RUN/'observer.jsonl'
for f in (startfile,ready,stopfile,observerfile):
    if f.exists(): raise RuntimeError('observer evidence path already exists; refuse reuse')
cgmap={}
for service in ('backend','frontend','inferencia'):
    cid=subprocess.check_output(['docker','inspect',PROJECT+'-'+service+'-1','-f','{{.State.Pid}}'],text=True).strip()
    lines=pathlib.Path(f'/proc/{cid}/cgroup').read_text().splitlines()
    rel=next(line.split('::',1)[1] for line in lines if line.startswith('0::'))
    cgmap[service]=rel
cgmap_path=RUN/'cgroups-r4.json';cgmap_path.write_text(json.dumps(cgmap,indent=2)+'\n');cgmap_path.chmod(0o600)
sampler_out=RUN/'host-cgroup-samples.jsonl'
sampler=subprocess.Popen([sys.executable,str(PREP/'sample-host-cgroups.py'),'--cgroups-json',str(cgmap_path),'--output',str(sampler_out),'--interval','1'],stdin=subprocess.DEVNULL,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,start_new_session=True)
time.sleep(.2)
if not sampler_out.exists(): raise RuntimeError('host cgroup sampler did not start before t0')
observer_code=r'''import datetime,json,pathlib,sys,time,urllib.request
run=pathlib.Path(sys.argv[1]);private=json.loads(pathlib.Path(sys.argv[2]).read_text());cookie=private['teacher_cookie'];attempt=sys.argv[3];api=sys.argv[4]
ready=run/'observer-ready';start=run/'observer-start.json';stop=run/'observer-stop';out=run/'observer.jsonl';ready.write_text('ready\n');ready.chmod(0o600)
def get(path):
 q=urllib.request.Request(api+path,headers={'Cookie':cookie,'Accept':'application/json','Cache-Control':'no-cache'})
 with urllib.request.urlopen(q,timeout=5) as r:return r.status,json.loads(r.read())
while not start.exists():
 if stop.exists():sys.exit(0)
 time.sleep(.02)
t0=json.loads(start.read_text())['mono'];n=1
with out.open('x') as f:
 out.chmod(0o600)
 while not stop.exists():
  target=t0+n
  if time.monotonic()<target:time.sleep(target-time.monotonic())
  if stop.exists():break
  row={'sample':n,'offset_ms':round((time.monotonic()-t0)*1000,1),'utc':datetime.datetime.now(datetime.timezone.utc).isoformat()}
  try:
   c,items=get('/actividades/lr-ensayo/entregas');row.update(http=c,deliveries=[x for x in items if x.get('intento_id')==attempt])
   for d in row['deliveries']:
    if d.get('evaluacion_id'):
     c,body=get('/evaluaciones/'+d['evaluacion_id']);row['evaluation']={'http':c,'body':body}
     c,trace=get('/evaluaciones/'+d['evaluacion_id']+'/traza');row['trace']={'http':c,'body':trace}
  except Exception as e:row.update(http=None,error=type(e).__name__)
  f.write(json.dumps(row,ensure_ascii=False,separators=(',',':'))+'\n');f.flush();n+=1
'''
obs=subprocess.Popen([sys.executable,'-c',observer_code,str(RUN),str(PRIVATE),aid,API],stdin=subprocess.DEVNULL,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,start_new_session=True)
for _ in range(100):
    if ready.exists():break
    time.sleep(.02)
assert ready.exists(),'observer did not become ready before t0'
# Recheck model residence and state immediately before the single delivery POST.
state,ps,preflight=fresh_resource_check(); preflight_path=RUN/'pre-t0-validation.json'; preflight_path.write_text(json.dumps(preflight,ensure_ascii=False,indent=2)+'\n'); preflight_path.chmod(0o600); model=next(m for m in ps['models'] if m['digest']=='d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04')
exp=datetime.datetime.fromisoformat(model['expires_at'].replace('Z','+00:00')).timestamp()
assert exp-time.time()>240,('model residence too short',model['expires_at'])
rev=prestate['revision']; t0mono=time.monotonic();t0epoch=int(time.time()*1000);t0utc=datetime.datetime.now(datetime.timezone.utc).isoformat()
startfile.write_text(json.dumps({'mono':t0mono,'epoch_ms':t0epoch,'utc':t0utc})+'\n');startfile.chmod(0o600)
post_error=None;http=None;ack=None
try:
    http,ack,_=request('POST',f'/intentos/{aid}/entrega',student,{'revision_esperada':rev},'e12-r4-b-'+SUFFIX+'-entrega',timeout=45)
except Exception as e:
    post_error=type(e).__name__+': '+str(e)
ackfile=RUN/'ack-B.json'
ackfile.write_text(json.dumps({'t0_epoch_ms':t0epoch,'t0_utc':t0utc,'http':http,'ack':ack,'post_error':post_error,'resend':False},ensure_ascii=False,indent=2)+'\n');ackfile.chmod(0o600)
if post_error: raise RuntimeError('delivery outcome uncertain; POST will not be retried: '+post_error)
require(http,201,ack,'single B delivery POST')
assert ack.get('intento_id')==aid and ack.get('entrega_id'),ack
delivery=ack['entrega_id']
# Export only from a fresh immutable database backup; no build or second delivery request.
export_env=os.environ|{'SIRCLE_E12_PROJECT':PROJECT,'SIRCLE_E12_DELIVERY_ID':delivery,'SIRCLE_E12_EXPORT_TEST_BIN':EXPORT_BIN,'SIRCLE_E12_EVIDENCE_DIR':str(RUN),'SIRCLE_E12_MARGEN':'1'}
subprocess.run([str(PREP/'exportar-b-post-ack.sh')],check=True,env=export_env,timeout=25)
exportpath=RUN/f'e12-b-r4-vector-{delivery}.json';export=json.loads(exportpath.read_text())
assert export['identity']=={'intento_id':aid,'entrega_id':delivery},export['identity']
assert export['budget']['admitted'] and export['budget']['entry_upper_bound']==EXPECTED_COTA and export['budget']['entry_upper_bound']<=MAX_COTA,export['budget']
assert export['source']['database_copy_only'] and export['source']['opened_read_only'] and export['source']['database_sha256_before']==export['source']['database_sha256_after']
# A new descriptor is bound only after this exact acuse/export; validity exceeds the 240 s observation window.
window_path=RUN/'pre-t0-validation.json'; evidence_sha=hashlib.sha256(window_path.read_bytes()).hexdigest()
desc={'digest':'d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04','plantilla_gguf_sha256':'a4aee8afcf2e0711942cf848899be66016f8d14a889ff9ede07bca099c28f715','entorno':CALIBRATED_ENV+':bateria:pausado','presupuesto_mib':6144,'vigente_hasta_ms':t0epoch+260000,'evidencia_sha256':evidence_sha,'control':{'modo':'ensayo','agente':'evaluador','intento_id':aid,'huella_contenido':export['vector_sha256'],'ventana_efectiva':4096,'margen':1,'plazo_ms':180000}}
descpath=RUN/f'descriptor-B-{aid}-{delivery}.json'
with descpath.open('x') as f:json.dump(desc,f,separators=(',',':'));f.write('\n');f.flush();os.fsync(f.fileno())
descpath.chmod(0o400);dsha=hashlib.sha256(descpath.read_bytes()).hexdigest()
envpath=ENV_FILE;envtext=envpath.read_text()
lines=[]
for line in envtext.splitlines():
    if line.startswith('SIRCLE_ARCHIVO_CALIBRACION='):line='SIRCLE_ARCHIVO_CALIBRACION='+str(descpath)
    elif line.startswith('SIRCLE_CALIBRACION_SHA256='):line='SIRCLE_CALIBRACION_SHA256='+dsha
    lines.append(line)
assert any(x.startswith('SIRCLE_ARCHIVO_CALIBRACION='+str(descpath)) for x in lines)
tmp=envpath.with_suffix('.env.tmp');tmp.write_text('\n'.join(lines)+'\n');tmp.chmod(0o600);os.replace(tmp,envpath)
compose=['docker','compose','-p',PROJECT,'--env-file',str(envpath),'-f',str(SOURCE/'compose.yaml'),'-f',str(SOURCE/'compose.sensores.yaml'),'-f',str(PREP/'compose-r4-calibration.override.yaml')]
cfg=subprocess.check_output(compose+['config','--format','json'],text=True)
cfgpath=RUN/'compose-after-descriptor.json';cfgpath.write_text(cfg);cfgpath.chmod(0o600)
cfgobj=json.loads(cfg);be=cfgobj['services']['backend']
assert be['environment']['SIRCLE_CALIBRACION_SHA256']==dsha
assert any(v.get('source')==str(descpath) and v.get('target')=='/run/sircle/recursos/calibracion.json' and v.get('read_only') for v in be['volumes'])
up=subprocess.run(compose+['up','-d','--no-build','--pull','never','--no-deps','--force-recreate','backend'],capture_output=True,text=True,timeout=45)
(RUN/'backend-recreate.log').write_text(up.stdout+'\n'+up.stderr);(RUN/'backend-recreate.log').chmod(0o600)
if up.returncode: raise RuntimeError('backend recreate failed; no delivery retry')
activated=None; activated_delivery=None; activation_states=[]
for _ in range(45):
    try:
        activated=request('GET','/estado')[1]; _,items,_=request('GET','/actividades/lr-ensayo/entregas',teacher)
        activated_delivery=next((x for x in items if x.get('entrega_id')==delivery),None)
        activation_states.append({'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'dispatch':activated.get('despacho'),'delivery':activated_delivery})
        if activated_delivery and activated_delivery.get('estado_logico') in ('en_curso','manual'):break
    except Exception: pass
    time.sleep(1)
assert activated_delivery and activated_delivery.get('estado_logico') in ('en_curso','manual'),activation_states
activation={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'attempt_id':aid,'delivery_id':delivery,'t0_epoch_ms':t0epoch,'vector_sha256':export['vector_sha256'],'entry_upper_bound':export['budget']['entry_upper_bound'],'descriptor_sha256':dsha,'descriptor':desc,'state':activated,'delivery_state':activated_delivery,'activation_states':activation_states,'resend':False}
(RUN/'descriptor-activation.json').write_text(json.dumps(activation,ensure_ascii=False,indent=2)+'\n');(RUN/'descriptor-activation.json').chmod(0o600)
print(json.dumps({'stage':'descriptor-active','attempt_id':aid,'delivery_id':delivery,'t0_utc':t0utc,'cota':export['budget']['entry_upper_bound'],'vector_sha256':export['vector_sha256'],'descriptor_sha256':dsha,'dispatch':activated.get('despacho')},ensure_ascii=False),flush=True)
# Keep observing until a terminal teacher evaluation result, with the original t0 retained.
terminal=None; deadline=time.monotonic()+300
while time.monotonic()<deadline:
    code,items,_=request('GET','/actividades/lr-ensayo/entregas',teacher)
    row=next((d for d in items if d.get('intento_id')==aid),None)
    if row and row.get('evaluacion_id'):
        _,evaluation,_=request('GET','/evaluaciones/'+row['evaluacion_id'],teacher)
        _,trace,_=request('GET','/evaluaciones/'+row['evaluacion_id']+'/traza',teacher)
        if evaluation and evaluation.get('estado') not in ('pendiente','en_curso'):
            terminal={'delivery':row,'evaluation':evaluation,'trace':trace};break
    if row and row.get('estado_logico')=='manual':
        terminal={'delivery':row,'evaluation':None};break
    time.sleep(1)
stopfile.write_text('stop\n');stopfile.chmod(0o600)
try: obs.wait(timeout=6)
except subprocess.TimeoutExpired: obs.terminate();obs.wait(timeout=3)
for proc in (sampler,):
    proc.send_signal(signal.SIGINT)
    try:proc.wait(timeout=5)
    except subprocess.TimeoutExpired:proc.terminate();proc.wait(timeout=2)
if terminal is None:
    terminal={'status':'not_terminal_before_300s_after_t0','delivery_list':request('GET','/actividades/lr-ensayo/entregas',teacher)[1]}
(RUN/'terminal-result.json').write_text(json.dumps(terminal,ensure_ascii=False,indent=2)+'\n');(RUN/'terminal-result.json').chmod(0o600)
print(json.dumps({'stage':'terminal-observation','terminal':terminal,'observer_file':str(observerfile),'sampler_file':str(RUN/'host-cgroup-samples.jsonl')},ensure_ascii=False),flush=True)
