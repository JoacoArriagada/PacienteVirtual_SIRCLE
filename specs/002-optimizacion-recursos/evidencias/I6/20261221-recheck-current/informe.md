# I6 · recheck dirigido sobre la revisión actual

## Identificación

- Revisión: `de5436e193d1d2aaf1ce0f07b023db7e3408afac`
- Fecha: 2026-12-21
- Comando: `CCACHE_DISABLE=1 cargo test --offline --locked --manifest-path backend/Cargo.toml --features dobles-m02 --test recuperacion_e22 --test agente_evaluador --test version_rubrica --test visibilidad -- --quiet`
- Resultado: código 0

## Resultados

| Suite | Resultado |
|---|---|
| `recuperacion_e22` | 22 aprobadas. Incluye migración 28→29 con copia original en versión 28, repetición idempotente, secuencias FIFO, reinicio, toma, reintento seguro y evaluación tardía. |
| `agente_evaluador` | 18 aprobadas y 2 ignoradas porque requieren Ollama/Qwen real. La suite valida instantánea de entrega, citas y rúbrica, exclusión de encuestas, publicación tras post y reactivación con doble. |
| `version_rubrica` | 1 aprobada. |
| `visibilidad` | 1 aprobada. |

La repetición en sandbox falló en ocho pruebas de `agente_evaluador` porque el sistema denegó abrir listeners locales (EPERM). Se repitió la misma suite con permiso para loopback y terminó con código 0. No se interpretó el primer intento como fallo funcional.

## Alcance por tarea

Este recheck da evidencia actual de preparación para T091 y controles de las ramas T092/T094–T101. No cierra por sí solo esas filas: T091–T093 dependen de T090 y requieren enlazar oráculos específicos con la oferta fijada. La suite `visibilidad` es una prueba backend y no reemplaza el recorrido del guion docente indicado en T093. El recorrido Compose existente fue sobre `c68fa1768dcefddbd309e5c18034e1e06c346670`. Desde esa revisión cambiaron `entregas.rs`, `trabajos.rs` y `verificar-revision-docente.mjs`, por lo que debe repetirse para afirmar T093 en este candidato.

T102 necesita el recorrido actual de publicación, rectificación y post. T103 sigue pendiente de repetición integrada. La evidencia de T090 usa doble local y aporta tres cotas de visibilidad, pero no acredita visibilidad con Qwen ni el plazo SC-10 en aceptación. Tampoco demuestra la tabla E12 exigida por T103: A con tres aciertos y una brecha, B con un acierto y tres brechas, con prioridad a la contradicción del ECG. No completar esos valores por inferencia.

La medición M del doble deja sin valores CPU por operación, bytes copiados y sondeos internos. Esa falta pertenece a T090 y no cambia el resultado de esta suite. Los dos controles Qwen ignorados mantienen pendiente el control con motor real en el alcance que le asignan las tareas.

## Reanudación

Tras resolver los observables de T090, cotejar T091–T093 con la oferta y repetir el recorrido navegador sobre el commit fijado. Luego cerrar T094–T102 mediante dependencias y evidencias de migración, recuperación, créditos, rectificación y publicación. Para T103 registrar pares E12 y E22 en el candidato integrado. Para T104 enlazar el dictamen, los checksums y el resultado por entrega en el índice y la matriz.
