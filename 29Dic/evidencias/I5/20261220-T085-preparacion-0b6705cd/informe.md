# T085 · Preparación de drenaje protegido

Revisión: `0b6705cde293d20e074447b09866fd460a6bf5e0` en `feature/prototipo`. El control dirigido `app::planificacion::pruebas::apagado_suspende_admision_y_drena_hasta_fin_acreditado` pasó **1/1** en Docker Rust 1.100, offline y con `dobles-m02`. El oráculo verifica que el apagado protege el planificador, rechaza una nueva admisión y no termina el drenaje mientras el permiso global está activo; después de `fin_acreditado`, el drenaje concluye.

El comando, el resultado y la salida están en [resultados.json](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261220-T085-preparacion-0b6705cd/pruebas/resultados.json) y [drenaje.log](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261220-T085-preparacion-0b6705cd/pruebas/drenaje.log). T085 permanece abierta porque depende de T084; repetir el control si cambia el coordinador antes del cierre.
