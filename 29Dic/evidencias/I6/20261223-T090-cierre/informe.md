# T090 · Serie M observada y expediente de cierre

**Dictamen del 24 de diciembre de 2026.** T090 cumple su alcance funcional EV06 y EV11. La referencia M se ejecutó en **940,6 s**, con tres ventanas y corte de calendario de **940.000 ms**. Confirmaron **75/75 operaciones**, incluidas **72 entrevistas útiles** y **tres entregas visibles**. El perfil fue local con doble HTTP y SQLite v29. Los criterios de plazo, optimización y capacidad con motor real mantienen sus controles propios.

## Referencia e instrumentación

El candidato limpio b1ea50f686295b125718547f0e5f825601408bab incorpora las mediciones sobre 7774fc8fe3e386bf955eb730e66d44507e214cba. M01 original sigue identificado por ee733de7a03083c3c1492aba041c21ed16ab37de. Se fijaron antes del ensayo la oferta de M, las tres entregas de guion, el corte, el esquema y la variante de SQLite. La oferta lógica y el esquema canónico coinciden con el expediente de referencia de T103. Cada instancia produce IDs y tiempos nuevos. La igualdad se valida con las huellas lógicas, los oráculos y la estructura del esquema. [Manifiesto](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261223-T090-cierre/manifiesto.json) · [Oferta](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261223-T090-cierre/datos/oferta-fijada.json)

El cambio observa sondeos en la entrada del callback nativo y copias en las fronteras de aplicación documentadas, incluyendo el copiado transitorio de texto y búfer de SQLite. La CPU de cada operación suma los hilos de backend y el proceso del trabajador cuando hubo IPC. La espera se registra con el reloj monotónico. La CPU de aplicación atribuible se conserva separada del uso agregado del cgroup. [Reproducción y alcance](reproduccion.md) · [Resultados de prueba](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261223-T090-cierre/pruebas/resultados.json)

## Observado en la serie integral

Se correlacionaron **81/81 solicitudes HTTP**, con 1206 observaciones de servidor y 0 inválidas. Las 21 recepciones de preparación quedan fuera de la oferta. El oráculo identifica **60 rápidas con cero intercambios IPC**, **12 contextuales con dos intercambios IPC cada una** y **tres evaluaciones con dos intercambios cada una**. El doble recibió seis entrevistas LR, seis Dan y tres evaluaciones. Las consultas docentes correlacionadas forman parte del costo de su propia entrega.

| Métrica | Filas con dato | Suma | Mínimo | Máximo |
|---|---:|---:|---:|---:|
| Bytes copiados en fronteras declaradas | 75/75 | 654 400 | 5 323 | 39 304 |
| Bytes copiados por SQLite TRANSIENT | 75/75 | 559 735 | 5 131 | 26 261 |
| Bytes copiados por la aplicación | 75/75 | 94 665 | 192 | 13 043 |
| Sondeos nativos SQLite | 75/75 | 123 | 0 | 4 |
| CPU SQLite de clausuras, µs | 75/75 | 1 091 692 | 7 611 | 45 066 |
| CPU del backend correlacionada, ns | 75/75 | 1 238 824 226 | 8 292 294 | 54 566 080 |
| CPU del trabajador durante IPC, ns | 75/75 | 116 971 411 | 0 | 9 624 848 |
| CPU de aplicación por operación, ns | 75/75 | 1 355 795 637 | 8 292 294 | 63 083 980 |

| Clase | Operaciones | Bytes copiados | Sondeos | CPU media de aplicación, ms |
|---|---:|---:|---:|---:|
| rapida | 60 | 327 516 | 105 | 10.908 |
| contextual | 12 | 208 972 | 18 | 43.380 |
| entrega | 3 | 117 912 | 0 | 60.256 |

| Entrega | Detección desde acuse, ms | Cota desde commit, ms | Cota desde primera llegada, ms |
|---|---:|---:|---:|
| m-1-entrega | 1022.812 | 1033.977 | 1036.599 |
| m-2-entrega | 1020.082 | 1031.643 | 1030.556 |
| m-3-entrega | 1021.120 | 1031.615 | 1034.652 |

La última cota toma el intervalo desde la emisión del primer POST hasta la recepción del GET positivo en el reloj del cliente. Los bytes HTTP, tramas IPC, esperas y commits de cada fila están en el CSV. Los ceros de callback corresponden a observaciones del contador nativo. La búsqueda periódica de trabajos antes de conocer la entrega queda como actividad general. [CSV de métricas](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261223-T090-cierre/datos/metricas.csv)

## Contraste del observador

El control pareado comprimido produjo 75 confirmaciones de 75 en ambos binarios, con los mismos agentes, rutas útiles y número de llamadas. En ordinario, copias combinadas y callback nativo conservan el valor ausente. En instrumentado, ambos están presentes en las 75 filas. Los casos de SQLite conservaron los resultados previstos de adquisición sin sondeos, éxito tras liberación y SQLITE_BUSY al agotar el plazo. El test de copias verificó siete bytes en una entrada UTF-8 y BLOB de tamaño conocido y cero con una lectura preparada de un entero sin copias transitorias.

| Métrica | Mediana ordinaria | Mediana instrumentada |
|---|---:|---:|
| latencia_cliente_ms | 19.432 | 15.477 |
| sqlite_espera_ns | 3197793.000 | 143173.000 |
| sqlite_commit_ns | 123779.000 | 88044.000 |
| cpu_backend_ns | 9517129.000 | 8118703.000 |
| cpu_trabajador_ns | 5366642.000 | 5267043.000 |
| cpu_atribuible_operacion_ns | 9517129.000 | 8118703.000 |

La mediana de CPU del trabajador usa solo las 15 operaciones con IPC. Un par comprimido verifica equivalencia funcional del guion y cuantifica diferencias descriptivas de la instrumentación. El cgroup se compartió con procesos locales y el par no estima una banda de ruido de campaña. La métrica de copias se limita a las fronteras documentadas. El costo real de inferencia requiere motor y perfil físico. [Contraste del observador](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261223-T090-cierre/pruebas/contraste-observador.json)

## Custodia y reanudación

El expediente publica el CSV por referencia de guion, agregados, oráculos y huellas. Los brutos con IDs de correlación se retienen en el destino privado de ensayo. El exportador verificó las 75 filas y rechazó una muestra de control con el dato de sondeos ausente. El informe de resultados lista las huellas de archivos brutos para cotejar su custodia.

T091, T092 y T093 pueden consumir esta referencia. T103 debe preservar la oferta lógica y el esquema e identificar la instrumentación de cada brazo. La puerta I6 y los hitos de despliegue y comparación física conservan sus condiciones. [Huellas del expediente](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261223-T090-cierre/SHA256SUMS)
