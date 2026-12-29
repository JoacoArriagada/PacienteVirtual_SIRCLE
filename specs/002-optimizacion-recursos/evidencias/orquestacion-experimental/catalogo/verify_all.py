#!/usr/bin/env python3
import hashlib,json
from pathlib import Path
R=Path(__file__).resolve().parent
lock=json.loads((R/'source-lock.json').read_text(encoding='utf-8'))['origin_sha256']
M={
'candidatas-fuera-de-61.tsv':R/'candidatas-fuera-de-61.tsv',
'inventario-curado-61.tsv':R/'inventario-curado-61.tsv',
'specs/002-optimizacion-recursos/contracts/validacion.md':R/'contract-validacion.md',
'datos/medsp1000/mededportal_10181/scenario1/sp_actor/Case A-Asthma.md':R/'sources/Case A-Asthma.md',
'datos/medsp1000/mep_2374-8265.10924-s001/scenario3/sp_actor/C. Pneumonia with Septic Shock.md':R/'sources/C-Pneumonia-with-Septic-Shock.md',
'datos/medsp1000/mededportal_3171/scenario1/sp_actor/Pulmonary Embolism Case Description.md':R/'sources/Pulmonary Embolism Case Description.md',
'datos/adaptaciones/lr/entrevista-lr.json':R/'sources/authorized/entrevista-lr.json',
'datos/adaptaciones/lr/procedencia.md':R/'sources/authorized/procedencia-lr.md',
'specs/002-optimizacion-recursos/evidencias/I6/20261223-T090-cierre/datos/oferta-fijada.json':R/'offer-T090.json',
'backend/src/modules/entrevista/catalogo/intenciones.json':R/'sources/importer/intenciones.json',
'backend/src/modules/entrevista/hechos.rs':R/'sources/importer/hechos.rs',
'backend/tests/fixtures/lr/hechos_iniciales.json':R/'sources/importer/lr-hechos_iniciales.json',
'backend/tests/fixtures/nannu/hechos_iniciales.json':R/'sources/importer/nannu-hechos_iniciales.json',
'backend/tests/fixtures/dan_sparks/hechos_iniciales.json':R/'sources/importer/dan-hechos_iniciales.json',
'specs/001-simulacion-clinica/evidencias/h3/T065/p02-p03.json':R/'sources/public-tests/T065-p02-p03.json',
'specs/001-simulacion-clinica/evidencias/h3/T065/lr-e17.json':R/'sources/public-tests/T065-lr-e17.json',
'specs/001-simulacion-clinica/evidencias/h3/T042/contextos.json':R/'sources/public-tests/T042-contextos.json',
'datos/medsp1000/mededportal_10181/scenario1/environment_controller/Case A-Asthma.md':R/'sources/original-roles/mededportal_10181/scenario1/environment_controller/Case A-Asthma.md',
'datos/medsp1000/mededportal_10181/scenario1/evaluator/Case A-Asthma.md':R/'sources/original-roles/mededportal_10181/scenario1/evaluator/Case A-Asthma.md',
'datos/medsp1000/mededportal_10181/scenario1/examinee/Case A-Asthma.md':R/'sources/original-roles/mededportal_10181/scenario1/examinee/Case A-Asthma.md',
'datos/medsp1000/mep_2374-8265.10924-s001/scenario3/environment_controller/C. Pneumonia with Septic Shock.md':R/'sources/original-roles/mep_2374-8265.10924-s001/scenario3/environment_controller/C. Pneumonia with Septic Shock.md',
'datos/medsp1000/mep_2374-8265.10924-s001/scenario3/evaluator/C. Pneumonia with Septic Shock.md':R/'sources/original-roles/mep_2374-8265.10924-s001/scenario3/evaluator/C. Pneumonia with Septic Shock.md',
'datos/medsp1000/mep_2374-8265.10924-s001/scenario3/examinee/C. Pneumonia with Septic Shock.md':R/'sources/original-roles/mep_2374-8265.10924-s001/scenario3/examinee/C. Pneumonia with Septic Shock.md',
'datos/medsp1000/mededportal_3171/scenario1/environment_controller/Pulmonary Embolism Case Description.md':R/'sources/original-roles/mededportal_3171/scenario1/environment_controller/Pulmonary Embolism Case Description.md',
'datos/medsp1000/mededportal_3171/scenario1/environment_controller/Pulmonary Embolism EKG.md':R/'sources/original-roles/mededportal_3171/scenario1/environment_controller/Pulmonary Embolism EKG.md',
'datos/medsp1000/mededportal_3171/scenario1/evaluator/Pulmonary Embolism Case Description.md':R/'sources/original-roles/mededportal_3171/scenario1/evaluator/Pulmonary Embolism Case Description.md',
'datos/medsp1000/mededportal_3171/scenario1/evaluator/Pulmonary Embolism EKG.md':R/'sources/original-roles/mededportal_3171/scenario1/evaluator/Pulmonary Embolism EKG.md',
'datos/medsp1000/mededportal_3171/scenario1/examinee/Pulmonary Embolism Case Description.md':R/'sources/original-roles/mededportal_3171/scenario1/examinee/Pulmonary Embolism Case Description.md',
}
for k,p in M.items():
 got=hashlib.sha256(p.read_bytes()).hexdigest(); assert got==lock[k],(k,got,lock[k])
assert len(M)==len(lock)
print(json.dumps({'locked_sources_checked':len(M),'all_sha256_match':True,'C_used':False},indent=2))
