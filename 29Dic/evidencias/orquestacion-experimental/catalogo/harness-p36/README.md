# Harness focal P: 36 referencias exactas

## Estado

Preparación de protocolo y manifiesto únicamente. No se compiló ni se ejecutó producto, no se inició un servicio y no se envió ningún POST. El manifiesto se genera con:

```sh
python3 specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/catalogo/harness-p36/prepare_manifest.py
```

Produce `manifest-p36.json`: 12 apariciones exactas de la consulta por actor y por brazo, 36 intentos aislados por brazo y 108 intentos en A0/A/B. Cada aparición parte de una DB/snapshot independiente con el seed P correspondiente; las repeticiones no heredan respuestas de slots previos. Las consultas, respuestas y hashes provienen de los fixtures y el calendario provisional del expediente. El manifiesto se considera inválido para la serie congelada mientras `calendar_is_frozen` siga en `false`.

El test integrado implementa su doble como un servidor Axum loopback dentro del propio test. Revisa pregunta pública, destinatario, seed exacto y candidatos; responde con el ID oráculo prefijado. No necesita iniciar un proceso de doble separado. Es un validador de cableado y vector, no un modelo.

## Ejecución futura en checkout aislado

El harness de producto debe ejecutarse con un test Rust de integración compartido como artefacto fuente, copiado en tres checkouts aislados fijados a las revisiones del manifiesto. La prueba debe usar el importador de ensayo, un intento nuevo por fila, el antecedente exacto de `estado-inicial-P.json`, y un servidor HTTP loopback como doble de Ollama. Para cada request debe capturar el vector visto por el doble, devolver el `fact_id` permitido y verificar HTTP, turno duradero, hablante, tipo y texto de respuesta. Debe negarse antes del POST si la semilla no coincide byte a byte en caso, versión clínica, fase, hablante, ID lógico, pregunta, respuesta, revisión y hash de fuente.

No reutilizar una DB entre slots. Una forma de preparar cada caso es abrir un snapshot vacío separado y aplicar el seed en su intento después de importación/preparación. El intento se conserva solo para ese slot. Los crudos que incluyan cookies o IDs de sesión quedan en almacenamiento privado; el manifiesto no contiene credenciales.

El test Router está integrado como archivo no rastreado `backend/tests/p36_router.rs` en los tres worktrees existentes. Al ejecutarse, `Servidor::nuevo()` importa y crea una base temporal nueva dentro de cada iteración; por tanto prepara 36 DBs aisladas por brazo sin copiar estado entre slots. Cada DB valida el SHA de la fuente del hecho, crea el intento, fija su seed lógico y envía una sola consulta. La semilla B agrega la referencia de procedencia antes de la consulta. No hay DBs persistentes creadas en esta fase: no se corrió el test ni su importador.

| Checkout aislado | HEAD y árbol comprobados | Adaptación de test | SHA-256 del test |
|---|---|---|---|
| `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_M02_A0_6g_20261224` | `ee733de7a03083c3c1492aba041c21ed16ab37de` / `f32678e424dd6db4214c362efc59dbc6eff1bb55` | Seed legacy, sin `referencias_turno` | `58cbddbdb9d6fe080dae2e6e17718c29b01e0f980bb60b618bc0d02ecf47b9a4` |
| `/home/joaquin/sircle-exp-orquestacion-a` | `e20c4849baab36fd9a84e668872d854b7a6c315c` / `78b4a438f1e4e521818ff4c40ee561d44994a856` | Seed legacy, sin `referencias_turno` | `58cbddbdb9d6fe080dae2e6e17718c29b01e0f980bb60b618bc0d02ecf47b9a4` |
| `/home/joaquin/sircle-exp-qwen/product-e1a233bd` | `e1a233bddfdba77163c3f9fc501b329845bdeb68` / `8778f6dcf9154daac7a7cb7ab1e0b46a083d582c` | Activa catálogo antes de crear intento; doble controlado autoriza vector seed; compila con `--features dobles-m02` | `9b50f9dafe589bb08811f44c855196f963485ef7cdc37c713662ffca8b5ce799` |

El template común está en `p36_router.rs`; B usa la variante `p36_router-b.rs` por requerir el feature de doble controlado y autorización exacta del vector antes de la entrevista.

La suite `backend/tests/recuperacion_e22.rs` muestra el patrón disponible para un doble loopback de `/api/tags`, `/sircle/motor/preparado` y `/api/chat`, permisos de vector autorizados y recorrido de Router. La suite `backend/tests/fixtures/mod.rs` muestra el importador de pruebas. El test integrado vive solo en esos tres checkouts aislados, nunca en la rama activa ni en el checkout físico durante una preparación o ensayo.

## Comparación A0/A/B

| Brazo | Referencia fijada | Lectura contextual esperada | Seed común | Diferencia que debe comprobarse |
|---|---|---|---|---|
| A0 | `ee733de7a03083c3c1492aba041c21ed16ab37de` | Historial legacy: turno propio reciente de misma actividad/caso, versión, fase y hablante. | Una fila de turno con bytes exactos; sin vínculo B adicional. | A0 es la referencia histórica sin la ruta de procedencia `referencias_turno`. La imagen dedicada está registrada, pero este harness no la inspecciona ni ejecuta. |
| A | `e20c4849baab36fd9a84e668872d854b7a6c315c` | Lectura legacy de turno propio reciente, con catálogo/ruta de ensayo del brazo A. | Misma identidad lógica y campos del seed; no añadir la relación B al vector A. | Mantiene candidatos disponibles bajo el predicado del actor; validar contra el árbol e importador exactos de A. |
| B | `e1a233bddfdba77163c3f9fc501b329845bdeb68` | Proyección por `referencias_turno` y filtros de hecho/version/fase/hablante. | Misma fila y contenido más vínculo de procedencia al mismo hecho, fuente, versión, fase y hablante. | Comprobar que el vector conserva la pregunta y antecedente esperados y que la lista de candidatos se acota al pertinente. |

No se afirma que el prompt interno completo sea idéntico entre brazos: la lista de candidatos y la representación de procedencia son parte de las rutas que se comparan. Sí debe coincidir la semilla lógica y el texto literal. A0 y A comparten históricamente el tag local de backend en Compose; para una medición física se deben separar IDs de imagen y volúmenes como exige T005. Este harness no usa Compose ni imágenes.

## Qué acredita el doble

Un loopback que devuelve una selección prefijada acredita la clasificación/ruta observada, la proyección que llega al worker, la validación de candidatos, el guardado del turno y la cita de procedencia que B persiste. No prueba que el modelo Qwen encuentre por sí mismo el antecedente, produzca una respuesta correcta, tenga la latencia requerida o alcance los objetivos SC-15. El resultado debe etiquetarse `doble_local` y no mezclarse con validación de modelo real.

## Puerta antes de ejecución

El manifiesto actual se deriva de un calendario provisional. Para una serie acreditable falta congelar/hashear oferta y oráculos, confirmar ramas y árboles limpios y ejecutar bajo la coordinación térmica. Los resultados del doble local abajo son mecánica sintética, no aceptación clínica ni de rendimiento. No ejecutar la compilación junto a un build de imagen, durante una ventana física o con el host priorizando E12.

## Bitácora de ejecución del doble local

Resultados registrados el 2026-12-29, sin Docker ni llamadas a Qwen. Todos los builds fueron en scopes `systemd` con `CPUQuota=50%` y `cpu.max=50000 100000`; Cargo usó `-j 1`. A reutilizó el target Cargo de A0. El vigilante tomó temperaturas de `acpitz`, `x86_pkg_temp`, `TCPU` y `TCPU_PCI`, deteniendo el scope al detectar una muestra de 92 °C.

| Brazo/intento | Resultado | Pico observado | Detalle |
|---|---:|---:|---|
| A0 / 1 | compilación del test falla | 90 °C | `E0382`: el harness movía `arm` al closure Axum y luego lo leía. Código de producto intacto. |
| A0 / 2 | PASS, 36/36 | 83 °C | HTTP 201, selección prefijada del doble, respuesta durable y SHA fuente esperado. |
| A / 1 | PASS, 36/36 | 63 °C | Mismos checks y fixture aislado por slot. |
| B / 1 | FAIL, 0 POST válidos | 85 °C | El intento se creó antes de habilitar catálogo; se recorrió historial legacy y el vector contenía `lr-antecedentes-familiares` + `lr-inicio`. |
| B / 2 | FAIL, 0 POST al doble | 73 °C | Tras mover catálogo antes del alta, falló `planificador_no_habilitado` por calibración ausente. |
| B / 3 | INTERROMPIDO | 92 °C | El guard térmico detuvo el scope durante compilación con `dobles-m02`, antes de iniciar el test. |

A0 y A acreditan recorrido Router con un doble que selecciona un ID prefijado. No acreditan semántica de Qwen. Los intentos B 1–2 sirvieron para corregir la integración; B 3 quedó interrumpido por la guarda. El umbral sostenido bajo 50 °C fue una precaución operativa local, no un requisito contractual. Tras terminar las otras pruebas, B se repitió con cuota de 20 % y vigilancia al mismo corte de 92 °C.

## Reintento B con cuota reducida

El intento B / 4 corrió el 2026-12-29 13:56:19–13:59:45 UTC en scope `systemd`, con `CPUQuota=20%`, `cpu.max=20000 100000` verificado, `CARGO_BUILD_JOBS=1` y `cargo -j 1`. El monitor tomó 254 muestras; máximo observado 72 °C, sin disparar el corte de 92 °C. Resultado `ok`, 1 test Rust, con 36/36 ofertas sintéticas aceptadas y persistidas, incluyendo la lista de candidatos acotada al hecho pertinente y la referencia/fuente esperada. El servicio Ollama/Qwen no fue usado: `/api/chat` apuntó al doble Axum loopback que responde con el hecho prefijado.

Evidencia reproducible: `run-B-attempt4-monitor.json` y `run-B-attempt4.log`; el hash SHA-256 del log es `3f19bb374222748f39a58025d2367addf649913d410148556f3b2a27507a8`, del monitor `b7d20a5e7471d24cd36444b6923d4222184057790c74e34f4a08bec99cae277f`, y del test B `9b50f9dafe589bb08811f44c855196f963485ef7cdc37c713662ffca8b5ce799`. Sigue siendo evidencia de enrutamiento/proyección/persistencia con doble local; no acredita que Qwen encuentre el antecedente ni valida calidad semántica o rendimiento clínico.
