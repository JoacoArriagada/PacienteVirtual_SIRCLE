# T146 · preparación de la puerta funcional

Estado: **preparada; falta el dictamen de Joaquín**. No se marcó T146.

## Candidato limpio

- Producto: `b87a49e278c0a10577399dcbfc98f487ed6cc5f2`.
- Árbol Git: `bba53bc9fa67215d083e2ce855b8afa8a4345fef`.
- Se creó y verificó un worktree detached limpio en `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_M02_T146_clean_b87`; `git status --short --branch` no mostró cambios.
- El SHA de coordinación del checkout principal es `2903c13fe2b00e09bac37c3e9711b9ca56cc2597`; sus cambios locales contienen producto y evidencias de trabajo y no alteran el worktree limpio b87. `estado-resumen.json` conserva el resultado resumido del tablero al preparar el dictamen; `evidence-shas.txt` fija las huellas de los artefactos de soporte.

## Lectura de las puertas

| Puerta | Evidencia revisada | Resultado y límite |
|---|---|---|
| clon/configuración | worktree detached y limpio; perfil 6+2; 6144 MiB declarados y límites de memoria/intercambio iguales | T116 funcional/configuracional revalidada; no equivale a estabilidad de Qwen bajo carga |
| restauración y lectura | T128, dos rondas de 100 | 200/200 lecturas; 100 propias y 100 ajenas denegadas; cero inferencias, p95 descriptivo 626/422 ms |
| diagnóstico y catálogo | T139 tiene 17 referencias opacas reproducidas desde trazas de entrevista y un ejemplo independiente desde la traza del Evaluador; T140/T141 1/1 focales | sin identidad ni correlación retrospectiva de IDs; controles focales de T140/T141 se ejecutaron en d88 y se verificó continuidad de sus fuentes relevantes hacia b87 |
| recorrido y aislamiento | T142 en b87: E22 23/23, suites complementarias 17/17, Chromium 1/1, teclado 4/4; T143 CHK090 1/1 y escaneo de 96 archivos sin hallazgos | funcional con dobles y fixtures; no es aceptación con Qwen |
| auditoría y comunicación | T144 concilió 94 filas (23 A, 24 E, 15 R4, 32 responsabilidades); T145 preparó el informe para Andrés Santos | las ausencias individuales están enumeradas; los resultados de `7774fc8` no se transfieren |
| recursos y motor real | T005 preliminar; T115 parcial; Qwen de 4.2B, Q4_K_M y digest contractual preparado | no hay calibración ordinaria vigente ni aceptación contextual entrevista/evaluación en este registro |
| campaña comparativa | inventario: 43 objetivos preliminares, C sellado | SC-05/SC-15 y mejoras de RAM, latencia, inferencias y capacidad no acreditadas |

El estado de `flujo_m02.py` al preparar este expediente fue 128/129 tareas funcionales marcadas, ninguna lista y T146 bloqueada solo por el dictamen. Esa salida describe la elegibilidad del tablero: no elimina los límites concretos de atribución que figuran arriba. La decisión de T146 debe considerar el alcance de cada evidencia y no interpretar 128 marcas como 128 replays nuevos sobre b87.

## Alcance listo para dictamen funcional

T116 y T128 se revalidaron en b87. T139–T141 se cotejan con controles focales del ancestro funcional y continuidad de fuentes, con sus límites identificados. T142/T143 se repitieron en b87. T144 audita 94 filas y verifica R4; T145 integra el estado funcional para Andrés Santos. El detalle, comandos, códigos de salida y hashes están enlazados desde `tasks.md`, `evidencias/matriz.csv` y `evidencias/README.md`.

La decisión propuesta es únicamente sobre la entrega funcional de b87. La aceptación con Qwen real/calibración y SC-15 siguen como dictámenes separados. T005 queda preliminar y T115 parcial; no se atribuyen mejoras de RAM, latencia, inferencias ni capacidad. C permanece sellado con 43 objetivos preliminares y la campaña comparativa no está acreditada.

## Antecedente de decisión

El registro del 22 dic documenta una aprobación funcional sobre el producto `7774fc8fe3e386bf955eb730e66d44507e214cba` y snapshot limpio `4f53776338ae112b41a41275a708e50cec4e13c2`. Es una decisión histórica sobre otro SHA; **no aprueba b87** ni se transfiere a este dictamen.

## Campo reservado para Joaquín

El JSON `dictamen-pendiente.json` conserva `decision: null`. Para cerrar T146, Joaquín debe decidir sobre el SHA y huella de evidencia de este registro, indicando aprobar la entrega funcional o solicitar correcciones concretas. La respuesta debe conservar por separado el estado de Qwen real y SC-15.

