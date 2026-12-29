import datetime, hashlib, json, os, pathlib, subprocess, time, urllib.request, urllib.error
R=pathlib.Path('/home/joaquin/sircle-exp-qwen/evidence/e12-http-fisico-20261228')
API='http://127.0.0.1:18082/api'; P='sircle-e12-b-tabular-20261228-r3'; B=P+'-backend-1'; I=P+'-inferencia-1'
A='a8a0e2df8812c18bee568a1297e87462'
E=os.environ.copy()
E.update({'SIRCLE_SENSOR_TEMPERATURA':'/sys/class/hwmon/hwmon5/temp1_input','SIRCLE_SENSOR_ALIMENTACION':'/sys/class/power_supply/AC0/online','SIRCLE_SENSOR_BATERIA':'/sys/class/power_supply/BAT0/capacity','SIRCLE_ALIMENTACION':'bateria','SIRCLE_REGIMEN':'pausado','SIRCLE_INFERENCIA_MIB':'5632','SIRCLE_SERVICIOS_MIB':'6144','SIRCLE_BACKEND_MIB':'256','SIRCLE_FRONTEND_MIB':'128','SIRCLE_SQLITE_INIT_MIB':'128','SIRCLE_E12_PESOS_VOLUME':'m02-qwen-experiment-20261227_sircle-pesos'})
priv=json.loads((R/'pilot-b-r3-session-private.json').read_text()); student=priv['student_cookie']; teacher=priv['teacher_cookie']
def sh(args,timeout=15): return subprocess.run(args,check=True,capture_output=True,text=True,timeout=timeout,env=E)
def get(path,cookie=None):
 h={'Accept':'application/json','Cache-Control':'no-cache'}
 if cookie:h['Cookie']=cookie
 with urllib.request.urlopen(urllib.request.Request(API+path,headers=h),timeout=5) as r:return r.status,json.loads(r.read())
def post(path,cookie,body,key):
 data=json.dumps(body).encode();h={'Cookie':cookie,'Content-Type':'application/json','Idempotency-Key':key}
 with urllib.request.urlopen(urllib.request.Request(API+path,data=data,headers=h,method='POST'),timeout=45) as r:return r.status,json.loads(r.read())
# Ensure resource window is currently open, with all four quotas/guards and the exact resident runner.
mem={k:int(v.split()[0]) for line in open('/proc/meminfo') if line.startswith(('MemAvailable:','SwapFree:')) for k,v in [line.split(':',1)]}
psi={line.split()[0]:line.split()[1:] for line in open('/proc/pressure/memory')}
bat=int(open('/sys/class/power_supply/BAT0/capacity').read()); ac=int(open('/sys/class/power_supply/AC0/online').read()); temp=int(open('/sys/class/hwmon/hwmon5/temp1_input').read())
ps=json.loads(sh(['docker','exec',I,'sh','-lc','curl -fsS http://127.0.0.1:11435/api/ps']).stdout)
runner=sh(['docker','exec',I,'sh','-lc','ps -efww | grep "ollama/llama-server" | grep -v grep']).stdout.strip()
state=get('/estado')[1]
assert mem['MemAvailable']>=8*1024*1024 and float(psi['full'][0].split('=')[1])<5 and bat>15 and temp<65000
assert state['base']['disponible'] and state['modelo']['disponible'] and state['despacho']=={'disponible':False,'motivo':'calibracion_pendiente'}
assert any(m['digest']=='d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04' and m['context_length']==4096 and m['size_vram']==0 for m in ps['models'])
assert ' -c 4096 ' in runner and '--context-shift' not in runner and '--keep ' not in runner
events=sh(['docker','exec',I,'cat','/sys/fs/cgroup/memory.events']).stdout
assert all(int(x.split()[1])==0 for x in events.splitlines() if x.split()[0] in ('oom','oom_kill','oom_group_kill'))
cg={'current':int(sh(['docker','exec',I,'cat','/sys/fs/cgroup/memory.current']).stdout),'max':int(sh(['docker','exec',I,'cat','/sys/fs/cgroup/memory.max']).stdout),'swap':int(sh(['docker','exec',I,'cat','/sys/fs/cgroup/memory.swap.current']).stdout),'events':events}
assert cg['max']==5905580032 and cg['swap']==0
names=[P+'-sqlite-init-1',P+'-backend-1',P+'-frontend-1',I]
inspect=sh(['docker','inspect']+names).stdout
containers=json.loads(inspect)
quotas={c['Name'].split('/')[-1]:(c['HostConfig']['Memory'],c['HostConfig']['MemorySwap']) for c in containers}
expected={names[0]:(134217728,134217728),names[1]:(268435456,268435456),names[2]:(134217728,134217728),names[3]:(5905580032,5905580032)}
assert quotas==expected,quotas
window={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'state':state,'ps':ps,'runner':runner,'host':{'MemAvailable_kB':mem['MemAvailable'],'SwapFree_kB':mem['SwapFree'],'psi':psi,'battery':bat,'ac':ac,'temp_mC':temp},'cgroup_inference':cg}
wp=R/'pilot-b-r3-window-final.json';wp.write_text(json.dumps(window,indent=2)+'\n');os.chmod(wp,0o600);windowsha=hashlib.sha256(wp.read_bytes()).hexdigest()
# Observer process starts before t0 and waits for the start file; first sample is t0+1 s.
startfile=R/'pilot-b-r3-observer-start.json';stopfile=R/'pilot-b-r3-observer-stop';observer=R/'pilot-b-r3-observer.jsonl'
code="""import json,time,pathlib,datetime,urllib.request,os
R=pathlib.Path('/home/joaquin/sircle-exp-qwen/evidence/e12-http-fisico-20261228');A='a8a0e2df8812c18bee568a1297e87462';API='http://127.0.0.1:18082/api';priv=json.loads((R/'pilot-b-r3-session-private.json').read_text());cookie=priv['teacher_cookie']
def req(path):
 q=urllib.request.Request(API+path,headers={'Cookie':cookie,'Accept':'application/json','Cache-Control':'no-cache'})
 with urllib.request.urlopen(q,timeout=5) as r:return r.status,json.loads(r.read())
while not (R/'pilot-b-r3-observer-start.json').exists(): time.sleep(.02)
t0=json.loads((R/'pilot-b-r3-observer-start.json').read_text())['mono'];n=0
with (R/'pilot-b-r3-observer.jsonl').open('x') as f:
 os.chmod(f.name,0o600)
 while not (R/'pilot-b-r3-observer-stop').exists():
  target=t0+n+1
  if time.monotonic()<target: time.sleep(target-time.monotonic())
  if (R/'pilot-b-r3-observer-stop').exists():break
  row={'sample':n,'offset_ms':round((time.monotonic()-t0)*1000,1),'utc':datetime.datetime.now(datetime.timezone.utc).isoformat()}
  try:
   c,items=req('/actividades/lr-ensayo/entregas'); row.update(http=c,deliveries=[x for x in items if x.get('intento_id')==A])
   for x in row['deliveries']:
    if x.get('evaluacion_id'):
     c,d=req('/evaluaciones/'+x['evaluacion_id']);row['detail']={'http':c,'body':d}
     c,tr=req('/evaluaciones/'+x['evaluacion_id']+'/traza');row['trace']={'http':c,'body':tr}
  except Exception as e:row.update(http=None,error=str(e))
  f.write(json.dumps(row,ensure_ascii=False)+'\\n');f.flush();n+=1
"""
obsproc=subprocess.Popen(['python3','-c',code],stdin=subprocess.DEVNULL,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,start_new_session=True)
# t0 immediately precedes the unique POST.
t0=time.monotonic();wall=time.time();startfile.write_text(json.dumps({'mono':t0,'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'epoch_ms':int(wall*1000)})+'\n');os.chmod(startfile,0o600)
try: http,ack=post('/intentos/'+A+'/entrega',student,{'revision_esperada':6},'e12-b-entrega-20261228-01')
except Exception as e:
 (R/'pilot-b-r3-post-uncertain.json').write_text(json.dumps({'t0_epoch_ms':int(wall*1000),'error':str(e),'resend':False})+'\n');raise
ackfile=R/'pilot-b-r3-ack.json';ackfile.write_text(json.dumps({'t0_epoch_ms':int(wall*1000),'t0_utc':datetime.datetime.fromtimestamp(wall,datetime.timezone.utc).isoformat(),'http':http,'ack':ack},indent=2)+'\n');os.chmod(ackfile,0o600)
assert http==201 and ack.get('intento_id')==A and ack.get('revision')==6 and ack.get('entrega_id'),ack
print(json.dumps({'stage':'201','t0_epoch_ms':int(wall*1000),'ack':ack,'window_sha256':windowsha}),flush=True)
copy='/tmp/e12-b-'+ack['entrega_id']+'.sqlite';hostcopy=R/('pilot-b-r3-db-'+ack['entrega_id']+'.sqlite')
assert not hostcopy.exists()
sh(['docker','exec',B,'sircle','respaldar','--db','/var/lib/sircle/sircle.sqlite','--destino',copy],20)
sh(['docker','cp',B+':'+copy,str(hostcopy)],20);os.chmod(hostcopy,0o400)
exportpath=R/('pilot-b-r3-vector-'+ack['entrega_id']+'.json')
env=E|{'SIRCLE_E12_DB_COPY':str(hostcopy),'SIRCLE_E12_DELIVERY_ID':ack['entrega_id'],'SIRCLE_E12_MARGEN':'1','SIRCLE_E12_EXPORT_FILE':str(exportpath)}
binary='/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/backend/target/debug/build/sircle/1f65bb96062c079e/out/e12_vector_export-1f65bb96062c079e'
subprocess.run([binary,'--ignored','--nocapture','exporta_vector_durable_de_copia_db_sin_modificarla','--exact'],check=True,capture_output=True,text=True,timeout=10,env=env)
x=json.loads(exportpath.read_text())
assert x['identity']=={'intento_id':A,'entrega_id':ack['entrega_id']} and x['budget']['admitted'] and x['budget']['entry_upper_bound']<=2695
assert x['source']['database_sha256_before']==x['source']['database_sha256_after'] and x['source']['opened_read_only'] and x['source']['database_copy_only']
desc={'digest':'d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04','plantilla_gguf_sha256':'a4aee8afcf2e0711942cf848899be66016f8d14a889ff9ede07bca099c28f715','entorno':'sircle-e12-b-r3-20261228:bateria:pausado','presupuesto_mib':6144,'vigente_hasta_ms':int(time.time()*1000)+220000,'evidencia_sha256':windowsha,'control':{'modo':'ensayo','agente':'evaluador','intento_id':A,'huella_contenido':x['vector_sha256'],'ventana_efectiva':4096,'margen':1,'plazo_ms':180000}}
dp=R/'e12-b-r3-descriptor.json'
with dp.open('w') as f:json.dump(desc,f,separators=(',',':'));f.write('\n');f.flush();os.fsync(f.fileno())
os.chmod(dp,0o400);dsha=hashlib.sha256(dp.read_bytes()).hexdigest()
ov=R/'compose-e12-b-r3-calibration-slot.yaml'
ov.write_text('services:\n  backend:\n    environment:\n      SIRCLE_ARCHIVO_CALIBRACION: "'+str(dp)+'"\n      SIRCLE_CALIBRACION_SHA256: "'+dsha+'"\n      SIRCLE_ENTORNO_CALIBRADO: "sircle-e12-b-r3-20261228"\n      SIRCLE_OBSERVACION_ENSAYO: "1"\n    volumes:\n      - type: bind\n        source: "'+str(dp)+'"\n        target: /run/sircle/recursos/calibracion.json\n        read_only: true\n        bind:\n          create_host_path: false\n');os.chmod(ov,0o600)
files=['/tmp/sircle-exp-e12/compose.yaml','/tmp/sircle-exp-e12/compose.sensores.yaml','/tmp/sircle-exp-e12/pruebas/capacidad/compose-6g.yaml','/tmp/sircle-exp-e12/pruebas/capacidad/compose-e12-4096-solo-carga.override.yaml','/tmp/sircle-exp-e12/pruebas/capacidad/compose-e12-tabular-experimental.override.yaml',str(R/'compose-e12-b-piloto.override.yaml'),str(ov)]
cmd=['docker','compose','-p',P,'--env-file','/tmp/sircle-exp-e12/perfiles/6g.env']
for f in files:cmd+=['-f',f]
cfg=json.loads(sh(cmd+['config','--format','json'],10).stdout)
be=cfg['services']['backend'];assert be['environment']['SIRCLE_CALIBRACION_SHA256']==dsha
assert be['environment']['SIRCLE_ENTORNO_CALIBRADO']=='sircle-e12-b-r3-20261228'
assert [be['environment'][x] for x in ('SIRCLE_INFERENCIA_MIB','SIRCLE_SERVICIOS_MIB','SIRCLE_BACKEND_MIB','SIRCLE_FRONTEND_MIB','SIRCLE_SQLITE_INIT_MIB')]==['5632','6144','256','128','128']
assert any(v.get('source')==str(dp) and v.get('target')=='/run/sircle/recursos/calibracion.json' and v.get('read_only') for v in be['volumes'])
sh(cmd+['up','-d','--no-build','--pull','never','--no-deps','--force-recreate','backend'],35)
states=[]
for _ in range(12):
 try:
  s=get('/estado')[1];states.append(s)
  if s.get('despacho',{}).get('motivo') in ('ensayo_restringido','calibracion_pendiente'):break
 except Exception:pass
 time.sleep(1)
activation={'t0_epoch_ms':int(wall*1000),'ack':ack,'window_evidence_sha256':windowsha,'vector_sha256':x['vector_sha256'],'entry_upper_bound':x['budget']['entry_upper_bound'],'source':x['source'],'descriptor_sha256':dsha,'descriptor':desc,'activation_states':states,'observer_pid':obsproc.pid,'delivery_resend':False}
af=R/'pilot-b-r3-descriptor-activation.json';af.write_text(json.dumps(activation,indent=2)+'\n');os.chmod(af,0o600)
print(json.dumps({'stage':'descriptor-ready','delivery_id':ack['entrega_id'],'entry_upper_bound':x['budget']['entry_upper_bound'],'vector_sha256':x['vector_sha256'],'descriptor_sha256':dsha,'activation':states[-1] if states else None,'observer_pid':obsproc.pid}),flush=True)
