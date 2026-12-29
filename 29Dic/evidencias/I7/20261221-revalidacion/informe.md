# Revalidación de preparación I7 e I8 · 21 dic 2026

Revisión observada: de5436e193d1d2aaf1ce0f07b023db7e3408afac. Estos comandos se ejecutaron en el worktree compartido sobre el candidato actual y usan dobles o configuración estática. El resultado sirve para reanudar los expedientes T106–T108 y T138. No cierra tareas porque sus dependencias están abiertas.

| Tarea | Control actual | Resultado |
|---|---|---:|
| T106 | Node 24, recursos y preflight de 8 GiB | 2/2 |
| T107 | backend/tests/preparacion.rs, ejecutado aislado después de liberar Cargo | 3/3 |
| T107 | backend/tests/router.rs | 3/3 |
| T108 | Compose con perfiles de 8, 10, 12, 14, 16, 18 y 20 GiB | 7/7 configuraciones |
| T138 | backend/tests/rubricas.rs y backend/tests/actividad_formal.rs | 5/5 |

La primera invocación conjunta de preparacion y router tuvo un fallo en una_preparacion_invalida_conserva_el_catalogo_anterior: al iniciar el ejecutable auxiliar, su ruta todavía no existía durante una compilación concurrente. router pasó 3/3. Al repetir preparacion por separado después de liberar Cargo, pasó 3/3. El registro conserva ambos resultados y la condición de reanudación.

Compose aceptó los siete archivos sin levantar servicios. No se realizó validación de cuota aplicada, sensores físicos, arranque real ni comportamiento de Qwen. T105 espera T104 y fija la revisión/protocolo. T106–T107 consumen T105 y T108 consume ambas. T138 espera la integración de publicación T102. Mantener estas ejecuciones como revalidación preparatoria hasta repetirlas en el cierre correspondiente.

Resultados estructurados: [resultados.json](../../../../specs/002-optimizacion-recursos/evidencias/I7/20261221-revalidacion/pruebas/resultados.json).
