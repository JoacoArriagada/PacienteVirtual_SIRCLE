# Control independiente de preparación P y T005/A0 — 2026-12-29

## Alcance

Se reejecutó el paquete de preparación ubicado en `~/sircle-sc15-adjudicacion-20261228` desde su raíz. No se usó Docker, no se enviaron ofertas HTTP, no se ejecutó Qwen y no se accedió a C. Los controles de fixtures y candidaturas usan estados sintéticos; no constituyen validación del Router ni una campaña de rendimiento.

## Resultados reproducidos

| Control | Resultado observado |
|---|---|
| `verify.py` | 61 etiquetas antiguas, 43 objetivos preliminares, 0 intenciones nuevas promovidas; C continúa sellado. |
| `build_review.py` | 61/61 anclas coinciden; lote fuerte de 7 candidatos pertenece a objetivos existentes; adjudicación clínica no reclamada. |
| `validate_p.py` | 108 slots, 36 ciclos de 25 s; cada actor tiene 24 rápidas y 12 contextuales; calendario provisional, no congelado. |
| `verify_all.py`, `verify_roles.py` | 28 fuentes y 11 documentos de rol pasan SHA-256. |
| `verify_p_predicates.py` | 3/3 preguntas contextuales actuales clasifican `SinRegla` y pasan el filtro de pertinencia. No se compiló producto. |
| `control_estado_P.py` | `PASS_FIXTURE_AND_SOURCE_SHAPE`, 3 actores; fixture y hash de fuente consistentes. |
| `control_estado_candidaturas_sqlite.py` | `PASS_SQLITE_FIXTURE_SCOPE`, 3 actores y 9 estados A0/A/B; hecho-oráculo candidato en todos los brazos; B filtra la lista. |
| Conductor HTTP, dry-run | 3 brazos × 3 actores preparados; 0 peticiones enviadas. |
| `sha256sum -c SHA256SUMS` | Todos los artefactos y fuentes bloqueadas del paquete pasan. |

## T005/A0 y dependencias

El expediente fuente conserva la dependencia de imagen resuelta mediante build dedicado: checkout A0 `ee733de7a03083c3c1492aba041c21ed16ab37de`, árbol limpio declarado e imagen `sha256:13140f72483952faf3ed00782610394507bc77ce81fab414c31f54042f0e7195`; el registro indica `services_started: false`. Este control no inspeccionó el daemon ni reconstruyó la imagen, respetando la restricción de no usar Docker. Por ello se confirma la consistencia documental y de hashes del paquete, no la presencia actual de esa imagen.

## Bloqueos que siguen abiertos

- El calendario de 108 ofertas y sus oráculos siguen provisionales; no son una oferta clínica congelada para T005.
- Quedan 36 controles de coreferencia contextual pendientes en producto. SQLite valida alcance/proyección de SQL sintético, no la resolución desde Router.
- Para cada réplica A0/A/B hace falta verificar en runtime la semilla exacta y el oráculo de respuesta; para B también la referencia/proyección real.
- Sin autorización de ventana física no se ejecuta T005. Este control no mide latencia, prefijos ni SC-15 y no reemplaza T121/T115.
- El catálogo mantiene 43 objetivos preliminares y una brecha de al menos 7 intenciones independientes para llegar a 50; resolverla requiere evidencia/adjudicación, no duplicar el lote ya hallado.

## Reproducción

Desde `~/sircle-sc15-adjudicacion-20261228`, ejecutar los nueve controles enumerados arriba en el mismo orden y `sha256sum -c SHA256SUMS`. La ejecución registrada terminó sin errores el 2026-12-29.

## Intento de control de coreferencia en producto

Se inspeccionaron los tests del subsistema y se ejecutaron dos controles Rust existentes, con SQLite temporal y sin Docker ni Qwen:

```sh
cargo test --manifest-path backend/Cargo.toml --lib shared::contexto::tests::proyecta_referencias_lejanas_tras_concesion_y_alcance_vigentes -- --nocapture
cargo test --manifest-path backend/Cargo.toml --test contexto oraculo_l_separa_referencias_distantes_por_intento_y_voz -- --nocapture
```

Ambos pasaron. El primero ejercita 12 casos sintéticos (LR, Nannu paciente, Nannu acompañante y Dan, con historiales de 30/50/100 turnos), incluida la ruta de proyección B, selección de candidatos y persistencia de referencias. El segundo pasó otros 12 casos de separación de oráculos por actor/voz e historial (LR, Nannu paciente y acompañante, Dan, cada uno con 30/50/100 turnos). Sus salidas `PARES_L` y `ORACULO_L` son evidencia del subsistema de contexto, no mediciones de latencia válidas.

No existe un test Rust que lea `contextuales-P.json` o las 36 filas contextuales del calendario y las envíe al Router. Las pruebas halladas usan preguntas distintas o no ejercitan clasificación y respuesta observable. Por eso, el resultado de producto para los 36 controles P sigue siendo **0/36**; no se extrapolan los 24 casos existentes a la redacción P.

### Control que queda preparado

Las 36 filas contextuales se distribuyen como 12 repeticiones por actor de `CTX-LR-01` → `lr-inicio`, `CTX-NANNU-01` → `p02-dolor` y `CTX-DAN-01` → `p03-inicio`. Para verificar equivalencia sin estado arrastrado, cada slot debe partir de un intento temporal nuevo, presembrado con el turno lógico exacto de `estado-inicial-P.json`; registrar clasificación, candidato enviado, turno devuelto y coincidencia con hablante/tipo/respuesta de oráculo. Repetir el mismo vector por brazo A0/A/B y comprobar en B la referencia a la misma fuente, versión, fase, voz y hecho. La plantilla vigente no congela esa configuración ni prepara los intentos.

El impedimento para ejecutar ahora esos POST en producto es que el checkout no ofrece un harness que semille los tres actores P y conduzca esas formulaciones exactas con un motor de prueba autorizado. Los tests existentes demuestran que se puede usar un servidor HTTP loopback como doble en tests, pero no cubren el fixture P ni sus 36 slots. Preparar ese harness requiere una prueba nueva en checkout aislado y un fixture/importador común de P; queda pendiente y no se modificaron archivos de otros agentes. El harness no debe tratar una respuesta del doble como éxito del modelo: su alcance sería clasificación, proyección/selección, persistencia y oráculo determinista del protocolo.
