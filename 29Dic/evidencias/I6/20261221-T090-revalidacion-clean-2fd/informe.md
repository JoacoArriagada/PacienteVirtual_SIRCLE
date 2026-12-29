# T090 · revalidación de M con CPU SQLite atribuible

La serie completa se ejecutó desde el clon limpio del commit `2fd35868ec2e1490220b9ce17950930320db37b9`. `git status --porcelain` estaba vacío antes y después de la prueba. El test pasó en 940,76 s, con el calendario completo de 940.000 ms. Se confirmaron 75/75 operaciones: 72 entrevistas útiles y tres entregas con visibilidad docente observada. Se conservaron 941 muestras de recursos y 81 solicitudes HTTP correlacionadas; el observador registró 810 eventos sin registros inválidos.

La campaña mantiene el doble HTTP local (latencia fija de 150 ms, coste reservado de 2.000 ms). No acredita Qwen real, capacidad física, SC-15 ni equivalencia de hardware. El cgroup observado agrupa backend, doble, trabajadores y observador.

## Referencia reproducible para T103

La prueba midió SQLite `user_version=29`, con 78 objetos de esquema y SHA-256 canónico `07ebecde79bd9493fc39a9386f61277dd26501ccfa1e998dd8c7977fe6593b84`. La oferta tiene SHA-256 lógico `d48855427e47ec88f5b770ab21954bdfef16973e27b46fc6faa1cdeec897e1be`; su representación canónica original tiene SHA-256 `d61a84044c119e6c32359e91c25f7c90668bcc6d07aaca071ffcca65f12d1fc6`. `entregas.json` fija los tres registros con sus referencias saneadas, revisiones, versión y huellas de rúbrica, tamaño y huella de instantánea.

El archivo visible `oferta-fijada.json` conserva conteos y digests canónicos sin prompts, respuestas, IDs de intento, cookies ni identidades. El primer postproceso de saneamiento terminó antes de escribir con `SyntaxError: Generator expression must be parenthesized` (`File "<stdin>", line 17`): se usó un generador sin paréntesis en `sorted(..., key=...)`. Se corrigió usando una lista explícita; la segunda ejecución reemplazó el archivo visible antes de publicarlo. El error no modificó ni invalidó la medición. Las huellas finales incluyen la versión saneada.

## CPU y costes observados

Las 162 observaciones SQLite contienen CPU de hilo y se correlacionan con las 75 filas del CSV. La suma es 1.044.744 µs; el rango, 5.989–45.049 µs. La captura usa `CLOCK_THREAD_CPUTIME_ID` antes y después de la clausura SQLite síncrona ejecutada en `spawn_blocking`. Es CPU atribuible a ese hilo durante la clausura; excluye apertura de conexión, runtime, inferencia y trabajo en hilos externos. No se interpreta como CPU total de extremo a extremo.

Se observaron 81 inicios `BEGIN IMMEDIATE`, 376.180.070 ns de espera total SQLite y 11.978.215 ns de commits. Las tres instantáneas suman 1.275 bytes serializados. La visibilidad desde el acuse HTTP fue 1.028,038 ms, 1.019,338 ms y 1.023,849 ms para las entregas 1–3. Los bytes IPC de solicitud y acuse sumaron 30.284 y 63.201 respectivamente.

## Señales ausentes

- `copias_bytes` queda `null` en las 75 filas. No se instrumentan exhaustivamente asignaciones ni clonaciones; `Arc::clone` no copia bytes y un inventario parcial de `String`/`Vec::clone` no sería un total correcto. Se conservan aparte tamaño de instantánea, proyecciones, HTTP e IPC.
- `sondeos_internos_sqlite` queda `null` en las 75 filas. `busy_timeout` usa el callback nativo de SQLite, cuyo contador no expone rusqlite. `rusqlite::busy_handler` reemplaza ese callback y no permite delegar en él; imitar la espera cambiaría la política. Los 81 intentos `BEGIN IMMEDIATE` y su latencia sí están registrados.
- La CPU total de operación permanece sin atribución: no se suman ciclos concurrentes del runtime, modelo u otros servicios.

El expediente original [T090 del 21 dic](../20261221-T090/informe.md) permanece intacto. Esta revalidación agrega la CPU SQLite y fija la revisión, esquema, oferta y entregas que se reutilizarán al preparar T103.

## Archivos

- [Manifiesto](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-revalidacion-clean-2fd/manifiesto.json)
- [CSV](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-revalidacion-clean-2fd/metricas.csv)
- [Medición JSON](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-revalidacion-clean-2fd/medicion.json)
- [Oferta saneada](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-revalidacion-clean-2fd/oferta-fijada.json)
- [Esquema SQLite](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-revalidacion-clean-2fd/esquema.json)
- [Entregas saneadas](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-revalidacion-clean-2fd/entregas.json)
- [Observaciones](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-revalidacion-clean-2fd/observador.txt)
- [Llamadas del doble](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-revalidacion-clean-2fd/llamadas-doble.json)
- [Huellas SHA-256](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-revalidacion-clean-2fd/SHA256SUMS)
