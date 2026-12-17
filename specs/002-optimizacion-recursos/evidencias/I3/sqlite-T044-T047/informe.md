# Migración contextual, conexiones y procedencia

Se probó el paso de SQLite 27 a 28 y su repetición. La copia 27 conservó sus tres acuses, turnos y trazas. La migración recuperó la única referencia respaldada por una traza íntegra. Una discrepancia de línea y la ausencia de procedencia conservaron el turno original sin asociarlo a un hecho. El plan de consulta utilizó el índice por intento e intención y los controles rechazaron autorreferencia, referencias fuera de intento y edición posterior. [Resultados](pruebas/resultados.json)

La aplicación limita el trabajo SQLite a siete conexiones ordinarias y una reservada para renovaciones y cierres. Adquirir el cupo antes de lanzar el trabajo bloqueante y conservarlo hasta que se cierre la conexión mantuvo la exclusión al cancelar el consumidor. Cuando se agotó el carril ordinario, el reservado siguió disponible. Se verificó la limpieza de un lote de 128 sesiones caducadas y la recuperación del acuse con otra sesión.

La ficha verifica los pasajes al preparar la revisión y conserva su huella. La lectura usa este registro para evitar volver a examinar el documento. La misma consulta pasó de 48 a 46 pasos de la máquina virtual sobre la fixture, con una fila en ambas variantes y una escritura de comprobante por revisión. Los pasos SQL no se interpretan como una medición de latencia. La observabilidad conservó los acuses y la invocación con un doble local. [Plan y recuentos](datos/plan-ficha.json)

Reproducir con las pruebas `preparacion`, `restauracion`, `fuentes`, `acceso`, `observabilidad`, `valoracion` y la prueba unitaria `la_cancelacion_retiene_el_carril_y_la_reserva_sigue_disponible`. La prueba de observabilidad usa un puerto loopback.
