# I5 · Controles T071–T074 sobre `07630839`

## Alcance

Se ejecutaron controles dirigidos con `dobles-m02` en la rama `feature/prototipo`, SHA `0763083943e1607dfe6bb6352ae089577cf6fa9a`. La dependencia T070 está cerrada. Las bases de SQLite y los canales controlados pertenecen a fixtures temporales. El corpus C permaneció sellado y sin acceso.

## Resultado por ID

| ID | Código y ruta ordinaria comprobada | Resultado |
|---|---|---|
| T071 | Planificador de entrevistas/evaluación, FIFO por llegada y secuencia, cola total, coste/plazo, cancelación y recuperación del canal; presupuesto desconocido y calibración vencida. | `backend/tests/planificacion.rs`: 9/9; rechazo de presupuesto/caducidad 1/1. La intercalación SQL tardía se repitió 20/20 sin desplazar una espera admitida. |
| T072 | Coordinador, permiso IPC de un uso y cuatro canales de trabajador. | `backend/tests/trabajadores.rs` y `mensajes.rs`: 13/13. El test de reto repetido y cero POST solapados pasó 20/20. |
| T073 | Precedencia 503 sobre 429 (caso en el artefacto T071), protección, reapertura con muestras y cupo, salud/lecturas, respuesta rápida y operaciones de entrega en router. | `router.rs`: 3/3; `entrevista_indisponible.rs`: 1/1; guarda con activo: 1/1 y 20/20 repeticiones. Dos pruebas heredadas que exigen Ollama real permanecen ignoradas; el doble acredita el alcance funcional actual. |
| T074 | Cancelación pre IPC; barrera después de autorización para entrevista y Evaluador; pérdida de SQLite, renovación perdida, reinicio y resultado tardío. | Cancelación: 1/1; seis escenarios de recuperación: 6/6. El reinicio del Evaluador con petición aún activa pasó 20/20. |

Los comandos exactos, oráculos, dependencias, conteos y salidas brutas están en [resultados](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261219-07630839-T071-T074/pruebas/resultados.json) y los cuatro registros `pruebas/T07*.log`.

## Diferidos

Las dos pruebas marcadas `ignore` en `entrevista_indisponible.rs` dependen de Ollama detenido/recuperado y una sesión real previa. No condicionan esta validación con dobles; el tráfico real y el coste calibrado se retoman en T087 y antes de la aceptación técnica T121. No se afirma medición física ni calidad con Qwen. T075–T089 permanecen abiertas hasta completar su código, integración y puerta; este expediente solo acredita T071–T074.
