# T144 · Auditoría funcional y delta de revisión b87a49e2

Fecha: 2026-12-24. Producto auditado: `b87a49e278c0a10577399dcbfc98f487ed6cc5f2`; árbol `bba53bc9fa67215d083e2ce855b8afa8a4345fef`.

## Alcance y regla de atribución

La auditoría conserva el crosswalk de `7774fc8fe3e386bf955eb730e66d44507e214cba` en `historico-crosswalk-7774fc8.csv` y su dictamen histórico en `historico-auditoria-7774fc8.md`. Los resultados de ese candidato permanecen históricos. `delta-b87.csv` registra 94 filas nuevas de auditoría: 23 A, 24 E, 15 R4 y 32 responsabilidades. Cada fila contiene el oráculo, la observación en b87, estado, SHA de producto y árbol, huellas de pruebas disponibles, huellas de artefactos y reanudación.

Una prueba agregada, el nombre de una suite o una fuente con el mismo contenido no se acreditan automáticamente contra una responsabilidad individual. Si una fila no tiene replay identificable en b87, se registra esa ausencia. Las 32 filas de responsabilidad conservan el resultado de 7774 como antecedente; ninguna se declara aprobada en A/B por la suite agregada.

## R4 verificada

Se verificó la fuente local `../Semana 17/4 - Informe consolidado con figuras y evidencias/4 - Informe consolidado y propuesta arquitectonica.md`, versión 1 del 2026-12-16. SHA-256 completo: `bb8671516c8259dd3486d150a5ab775013882dff57539c62a5ca26ff3441cee3`. Se cotejaron §9.2, líneas 1316–1330, T01–T15. `R4-T01-T15-source.csv` conserva cada línea exacta con número y huella completa. Así se reemplaza el estado histórico «fuente ausente/no comparable» por una auditoría normativa con texto disponible; la evidencia de ejecución en b87 se mantiene separada.

## Evidencia actual de b87

- **T116/perfil 6+2:** el perfil declara 6144 MiB repartidos en frontend 256, inicializador 256, backend 512 e inferencia 5120; cada `mem_limit` coincide con `memswap_limit`. Backend e inferencia fijan alimentación y régimen pausado. La configuración Compose estática terminó con salida 0. Las pruebas de preparación dieron 47/47 unitarias y 3/3; router 4/4 y `t114_retorno` 1/1. Esta evidencia cubre guards, configuración y degradación funcional con dobles. No se atribuye a T116 la aceptación de Qwen ni estabilidad bajo carga clínica.
- **T128:** dos rondas de 100 lecturas: 200/200 completas, 100 historiales propios, 100 accesos ajenos denegados, cero cruces, duplicados, pérdidas, recuperaciones, persistencias sin acuse o eventos SQLite ocupada. p95 descriptivos: 626 ms y 422 ms. Sin inferencias. Es lectura aislada, no comparación de capacidad ni una afirmación de mejora.
- **T142:** E22 23/23; entregas, reenvíos, restauración y autorización 17/17 (5 + 2 + 5 + 5); frontend 9 aprobadas, 0 fallidas y 16 omitidas por requerir navegador en el comando genérico; build de ejemplo e integrado pasan. E2E Chromium 156 con doble pasó 1/1 y usó bases ficticias independientes. Teclado 4/4, foco visible 3 px, viewport 1280×900, escala 1, un registro y cero llamadas API. Capturas y JSON crudos del browser permanecen privados; el expediente contiene resumen saneado y huellas.
- **T143:** CHK090 1/1 con ocho testigos sintéticos y cero filtraciones no autorizadas. `frontend/dist` tuvo 96 archivos, cero coincidencias y cero archivos de datos prohibidos. `public-scan.json` conserva el resultado saneado.
- **T005/A0 y T115/B:** el expediente físico posterior registra un probe frío no clínico y 10 sondas residentes por condición en A0; la oferta clínica y el calendario no quedaron fijados, así que T005 sigue abierta y esas sondas son preliminares. Para B, T115 observó cuotas de 5120/512/256 MiB, `memory.swap.max=0`, cero OOM, digest contractual y carga `load-only` sin tokens. El sondeo de 12 s en reposo tuvo ~0.507 s CPU de servicios sin sampler y ~0.505 s con sampler; el propio sampler usó 0.103 s CPU y hasta 94.6 MB RSS. T115 sigue parcial: sin actividad inferencial ni comparación de carga equivalente, no es evidencia de latencia/capacidad clínica ni ahorro.
- **T139–T141:** el expediente funcional referencia las trazas, activación/reversión y rectificación focales probadas sobre el ancestro `3579dbc59ef5e989c942e7eafa405d7a1b3970e6`. No se reatribuyen al SHA b87 como ejecuciones repetidas. T142 sí confirma el recorrido de evaluación/publicación en b87, con el alcance de su doble.

Las huellas y ubicaciones de las evidencias soporte están en `evidence-index.csv`. El resumen T142/T143 y el informe de integración T116/T128 se conservan como referencias de alcance, junto a sus SHA.

## Dictamen de auditoría

La fuente R4 ya es auditable y el delta tiene cobertura documental de 94 controles/responsabilidades. En b87 constan controles funcionales transversales T142/T143, T128 de lectura pura, revalidación funcional/configuracional T116 y observaciones físicas parciales de T005/T115. A01–A23, E01–E24 y responsabilidades mantienen ausencias individuales donde no existe mapeo explícito. R4 T03, T09, T10, T13, T14 y T15 tienen cobertura parcial en controles concretos; las demás condiciones R4 no están observadas en esta revisión. No se marcan tareas ni se emite aceptación humana.

## Reanudación

Repetir los oráculos individuales de A/E y las responsabilidades que correspondan al candidato de aceptación; efectuar las condiciones físicas y reales de R4 donde proceda; enlazar cada salida y SHA al control. Mantener separados los resultados de `7774fc8`, el ancestro `3579dbc5` y b87. Las decisiones futuras deben usar el SHA de producto exacto, no solo un SHA del expediente.
