# T089 · preparación de la puerta técnica I5

Estado del grafo al corte: 90/129 funcionales marcadas; T088 es la única lista; T089 espera T088. Esto es una verificación cruzada preparada para la revisión del principal. No cambia marcas ni sustituye la integración final de EV09–EV11/EV13 en matriz e índice.

| Requisito de T089 | Evidencia por candidato | Resultado observado |
|---|---|---|
| Controles funcionales de T087 | `../20261220-T081-T087-dirigido-ff970e0a/informe.md`, `pruebas/I5-rerun-ff970e0a-cargo.log`, `pruebas/planificador-unitarios.log` de ese expediente | Suite I5 52/52, planificación 14/14, renovación >30 s, pérdida de toma, recuperación E22 y fin acreditado. |
| Dos guiones adaptados y verificados | Este expediente: `pruebas/T088-navegador.log`, dos JSON y cuatro capturas | Test ignorado 1/1, 8.70 s. Chat: exactamente un despacho LR. Recorrido docente: dos despachos, LR y Evaluador. |
| Máximo 1 turno por intento | `backend/tests/navegador_m02.rs` (SHA en `manifest.json`), comparaciones `llamadas == esperadas` de cada guion, JSON de chat y recorrido | La llamada por guion coincide exactamente con el conjunto esperado; cada intento opera en base temporal independiente. |
| Máximo 2 pendientes totales | Suite `planificacion` 10/10; controles `las_dos_plazas_pendientes_suman_entrevistas_y_evaluacion_durable` y `la_proteccion_precede_a_la_saturacion_con_dos_pendientes` en `backend/tests/planificacion.rs` | Dos plazas compartidas entre entrevista y evaluación; precedencia de protección sobre cola llena. |
| Máximo 1 inferencia global | `backend/tests/planificacion.rs::el_evaluador_usa_el_unico_permiso_sin_perder_la_entrevista_admitida` y `backend/src/app/planificacion.rs::la_proteccion_desaloja_pendientes_y_retiene_la_inferencia_activa`; secuencia `permiso_global_asignado`/`liberacion_permiso` en los logs del navegador | Un permiso global; no se libera ejecución activa al proteger/desalojar pendientes. |
| Permiso → revalidación → contexto → barrera → autorización IPC única → fin acreditado | Expediente T080 y pruebas `revalidacion_fallida_cancela_el_reto_antes_de_autorizar`, `cuatro_identidades_envian_un_post_solo_despues_de_consumir_su_reto`, EOF antes/después de autorización, y recuperación E22 | Pruebas de no envío tras revalidación fallida, reto de un uso, ausencia de fin ante EOF y barrera retenida hasta conciliación. |
| Progreso; cero duplicaciones o liberación anticipada | T088 exact-call assertions; T082/T084/T085/T087 en suite 52/52; test de drenaje 1/1 | Sin doble dispatch en guiones; la barrera no se libera antes de fin acreditado. |
| Ordenación transitoria de T078 | `../20261219-T078/informe.md` | Identificada como orden por llegada/secuencia; no se presenta como la política durable de I6. |

La puerta funcional puede consolidarse cuando el principal integre los artefactos y marque T088 tras cotejar hashes. T089 no se marcó aquí. La aceptación de IA real sigue bajo la calibración de T087/T121; este expediente usa dobles y no afirma medición física.

