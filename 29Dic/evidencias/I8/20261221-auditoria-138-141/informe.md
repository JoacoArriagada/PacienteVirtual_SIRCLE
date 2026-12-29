# Auditoría dirigida · T138 y T140–T141

## Candidato y aislamiento

Se extrajo exactamente el commit `2fd35868ec2e1490220b9ce17950930320db37b9` mediante `git archive` a `/tmp`. Los controles se ejecutaron desde esa copia con `--offline --locked`, `dobles-m02` y las SQLite temporales provistas por los tests. Se cotejaron los SHA de fuentes en [fuentes.csv](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261221-auditoria-138-141/datos/fuentes.csv). No se editaron `tasks.md` ni la matriz y no se consultó ni copió C.

## Dictamen de controles

Los cinco comandos seleccionados pasaron: **13/13 tests**. Los resultados resumidos y las expectativas de cada control están en [resultados.json](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261221-auditoria-138-141/resultados.json); la [conciliación](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261221-auditoria-138-141/datos/pares.csv) enlaza cada fase con su control.

- **T138, 5/5:** `rubricas` verifica constancias ligadas a actividad, docente, versión, fecha y SHA; rechaza aprobaciones ajenas o material alterado. `actividad_formal` exige tres constancias coherentes. La actividad secundaria responde por el catálogo fijado, sin Ollama ni trabajadores, y no cambia las versiones ni huellas del catálogo.
- **T140, 7/7:** `catalogo_reversion` fija el estado previo, activa una versión de prueba solo para altas nuevas y revierte a V1. Comprueba que el intento abierto y la entrega anterior conservan respuesta, traza, rúbrica e instantánea; los intentos nacidos con V2 mantienen V2. `catalogo` pasa 6 controles de procedencia, selección, voces, cronologías, límites y cita.
- **T141, 1/1:** la rectificación aceptada lleva motivo, cita del propio intento y autor autorizado; crea revisión 2 con diferencias motivadas y mantiene recuperable el desglose de revisión 1 después de cargar otra rúbrica. Estudiante/docente ajeno, motivo vacío, cita ajena y revisión obsoleta se rechazan. El reenvío idempotente devuelve el mismo resultado. El conjunto observado contiene una decisión aceptada y motivada (1/1); no se generaliza fuera de ese caso.

Las comparaciones antes/activación/reversión quedan verificadas dentro de la prueba de T140. La rectificación se ejercita en otra fixture SQLite, con rúbrica versionada. La tabla los reconcilia por criterio y resultado; las fixtures no son un único expediente físico compartido.

## Gaps y reanudación

Los controles funcionales de T138, T140 y T141 pasan en el candidato; **las tareas siguen abiertas por dependencias**. T102 permanece abierta, así que T138 no puede cerrarse. T139 sigue abierta y no se debe tratar este audit del candidato como una correlación V→traza original; T140 depende de T139. T141 depende de T140. La fila `T139-a-T141` en `pares.csv` conserva este gap.

El test T140 cambia temporalmente una versión de catálogo de prueba al retirar una variante. Verifica la frontera de nuevas altas y el retorno a V1, pero no incorpora el conjunto de ejemplos diagnósticos revisados de T139 ni activa una versión del catálogo del árbol. Para cerrar el alcance de adopción, hace falta un candidato que consuma la revisión diagnóstica resuelta y repetir los controles en esa copia.

El replay nuevo de V01–V17 preparado en el worktree no se atribuye a este commit ni sustituye la correlación histórica. Para reanudar: cerrar T102; completar/aceptar evidencia de T139 sobre el candidato y resolver el alcance del crosswalk; repetir los pares de T140–T141 en una campaña congelada con las dependencias satisfechas. Mantener protegidos los fundamentos de las entregas previas.

## Incidencias de ejecución

Las primeras invocaciones desde `/tmp` fallaron antes de iniciar pruebas porque `ccache` intentó escribir en caché fuera del workspace. `CCACHE_DISABLE=1` permitió compilar offline y todas las suites pasaron. La primera ejecución de rectificación se detuvo al enlazar el mock en `127.0.0.1:0` por restricción loopback del sandbox; tras autorizar la ejecución local ampliada, la misma prueba pasó. Comando, expectativa, resultado, causa y condición de reanudación constan en `resultados.json`.

## Estado posterior · 22 dic 2026

Tras cerrar T102, se recalculó el flujo: T138 se cerró con las cinco pruebas de este informe; T139 se cerró con el replay V01–V17, cuyos IDs nuevos se conservaron enlazados a sus familias y fuentes sin atribuirlos a trazas históricas. T140 y T141 se cerraron con el [suplemento versionado](adicional-T140-20261222/informe.md): variante V2 sintética V03 activada solo para altas nuevas, reversión a V1, regresiones 6/6, conservación de intentos/entrega anteriores y cotejo de rectificación motivada. Los checksums del informe y sus resultados se actualizaron; las fechas y conclusiones históricas se mantienen arriba.
