# T090 · alcance de medición y reanudación

La CPU existente se expresa en microsegundos de CPU del hilo dentro de las clausuras SQLite síncronas. La correlación se realiza mediante el identificador de operación; no incluye CPU de otros hilos, apertura de conexión ni inferencia. Las 75 filas de la serie de 940,54 s conservan esa señal y las dos series anteriores permanecen en sus expedientes.

`copias_bytes` requiere definir y contar los bytes efectivamente copiados en las fronteras de cada operación, con cobertura explícita de propietarios y ruta. El tamaño serializado y los bytes IPC son observaciones separadas. `sondeos_internos_sqlite` requiere contar las invocaciones del mecanismo de espera del escritor por operación. `BEGIN IMMEDIATE` cuenta intentos externos, no llamadas internas del mecanismo. Las dos magnitudes permanecen sin dato hasta contar con instrumentación y controles de cobertura verificables.

SQLite configura `busy_timeout` de cinco segundos en `backend/src/sqlite.rs`. Cambiarlo por un callback propio sin acreditar su equivalencia puede alterar la espera y el orden del escritor. La condición para reanudar es implementar el contador y demostrar, con una prueba breve de contención y recuentos conocidos, equivalencia de espera, éxito, agotamiento y correlación por operación. Completar además el contador de copias con control positivo y negativo. Solo después repetir las tres ventanas y publicar manifiesto, CSV saneado y huellas.

La repetición M de T103 compara oferta lógica y esquema 29 equivalentes. Ese resultado describe el flujo con doble; no mide el cambio de orden legado a durable. El control de migración y el orden histórico se tratan en T091 y T094.

## Incidencia de verificación

El comando `python3 -m unittest tools/test_flujo_m02.py` esperaba cargar la suite, pero falló con `ModuleNotFoundError` porque el módulo se importa desde `tools`. La ejecución `python3 tools/test_flujo_m02.py` encontró una aserción antigua que suponía T068 abierta. Se ajustó al estado de la tarea y la repetición pasó 7/7. La evidencia de las dos mediciones ausentes continúa pendiente.
