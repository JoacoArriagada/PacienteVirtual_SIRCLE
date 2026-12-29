# T138 · Preparación de autorización formal y actividad secundaria

Se añadieron controles en `backend/tests/rubricas.rs` y `backend/tests/actividad_formal.rs`. En una segunda actividad de ensayo, el docente asignado a la actividad original no puede aprobar la rúbrica; al asignar el docente responsable de la segunda actividad, la aprobación procede. La prueba de actividad formal conserva el rechazo de hashes incompatibles y exige las tres constancias autorizadas.

La actividad secundaria de Nannu se ejercitó por HTTP ordinario con catálogo de ensayo. El router se creó sin Ollama ni trabajadores; el turno respondió desde la regla versionada, la traza no contiene invocación y las versiones y huellas del catálogo permanecen iguales. C no se modificó ni se copió.

**Control dirigido sobre `fcdd1eb58cf2e3a304f4cc33d70d0884c26fc653`:** `rubricas` 3/3, `actividad_formal` 2/2. Véanse el [log](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261219-T138-preparacion/pruebas/rubricas-y-formal.log) y los [resultados](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261219-T138-preparacion/pruebas/resultados.json).

T138 permanece abierta porque `tasks.md` establece dependencia con T102 y el flujo de evaluación durable sigue en integración. No se reetiqueta el control parcial como puerta cerrada.
