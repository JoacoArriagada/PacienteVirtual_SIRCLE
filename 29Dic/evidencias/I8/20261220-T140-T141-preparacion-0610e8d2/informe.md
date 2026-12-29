# T140/T141 · Preparación de reversión y rectificación aislada

Revisión ejecutada: `0610e8d2c8ac348d8db059a82ccda05ad4434a4f` en `feature/prototipo`. Los tres controles corrieron en Docker Rust 1.100, offline, con `dobles-m02`; sus SQLite se crearon como bases temporales de prueba. No se activó una versión sobre B, no se alteró el catálogo de ensayo del árbol ni se tocó el corpus C.

## Resultados

| ID | Control | Resultado | Oráculo |
|---|---|---:|---|
| T140 | `catalogo_reversion` | 1/1 | Activación/reversión solo cambia selección de altas nuevas; conserva entrega, intento abierto, traza, rúbrica y respuesta anterior |
| T140 | `catalogo` | 6/6 | Rechaza versión con huella/procedencia inválida y conserva regresiones de voces, cronologías, límites y citas clínicas |
| T141 | Rectificación aislada | 1/1 | Exige motivo y titularidad, rechaza cita ajena y revisión obsoleta, conserva desglose V1 tras V2 |

El [crosswalk](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261220-T140-T141-preparacion-0610e8d2/datos/pares.csv) une los oráculos sin copiar conversación. Los comandos, revisiones y resultados están en [resultados.json](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261220-T140-T141-preparacion-0610e8d2/pruebas/resultados.json). Cada test usa fixture/SQLite temporal; esta preparación no equivale a la campaña completa de T141.

## Dependencias y reanudación

T140 depende de T139 y T069; T141 depende de T140. T139 sigue abierta porque la hoja de T068 no permite correlacionar directamente las 17 referencias opacas con IDs de operación persistidos en `trazas_turno`/`trazas_evaluacion`. Al capturar esa correlación, repetir T140 con controles inéditos en copia y completar el par antes/activación/reversión junto con la rectificación aislada. Mantener las filas abiertas hasta acreditar dependencias y EV08/SC-16.

No se activó Qwen real, SC-15 ni una campaña física.
