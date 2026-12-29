# T090 · preflight corto de instrumentación

Esta ejecución valida la correlación de las nuevas métricas antes de cualquier repetición de M. El test pasó en 47,60 s con factor temporal 0,05, manteniendo las 75 ofertas en su orden relativo. Confirmó 75/75 operaciones, 72 entrevistas útiles y visibilidad docente en las tres entregas. Los plazos comprimidos no equivalen a las ventanas de cinco minutos y no acreditan capacidad ni rendimiento de la serie completa.

La base se preparó desde la revisión base `de5436e193d1d2aaf1ce0f07b023db7e3408afac`. En esta prueba el árbol contenía modificaciones locales de instrumentación; el SHA base no se presenta como SHA limpio. El manifiesto incluye huellas de los archivos de código medidos. La base SQLite observada tenía `user_version=29` y 78 objetos de esquema. `esquema.json` conserva el esquema ordenado y la huella SHA-256 canónica. La oferta fijada y los tres registros durables de entrega también tienen huellas; `entregas.json` reemplaza los IDs internos por referencias `m-N-entrega` y hashes, y conserva versión de rúbrica y tamaño/hash de cada instantánea.

La primera ejecución del postproceso de saneamiento falló antes de escribir: Python señaló `File "<stdin>", line 17` y `SyntaxError: Generator expression must be parenthesized`. Faltaban paréntesis al pasar el generador a `sorted(..., key=...)`. Se corrigió usando una lista explícita; la segunda ejecución sustituyó el archivo visible antes de publicarlo. La oferta conserva `sha256_oferta_logica=d48855427e47ec88f5b770ab21954bdfef16973e27b46fc6faa1cdeec897e1be` sin texto, respuestas, IDs ni identidades.

## CPU SQLite

En Linux se leyó `CLOCK_THREAD_CPUTIME_ID` antes y después de la operación SQLite síncrona, dentro de una única clausura `spawn_blocking`. La clausura no contiene puntos de suspensión de Tokio. Se registró la CPU consumida en ese hilo y se correlacionó con la muestra HTTP. Las 162 observaciones `sqlite` contenían CPU; las 75 filas del CSV quedaron completas. El rango fue 6.031–41.741 µs y la suma, 1.109.833 µs. La cifra excluye apertura de conexión, runtime, inferencia, cliente e hilos externos; no representa CPU total por operación.

## Ausencias conservadas

- `copias_bytes` permanece `null`. No existe un inventario exhaustivo de copias de memoria. `Arc::clone` solo incrementa referencias; contabilizar un subconjunto de `String`/`Vec::clone` no daría bytes totales. Tamaño serializado de instantánea, proyecciones, HTTP e IPC se informan por separado.
- `sondeos_internos_sqlite` permanece `null`. `busy_timeout` usa el callback nativo de SQLite; `rusqlite::busy_handler` lo reemplaza y no permite delegar al callback predeterminado. Reimplementar sus esperas cambiaría la política medida. Se conservan los intentos `BEGIN IMMEDIATE` y su latencia observada.
- CPU total y coste agregado del servicio no se distribuyen entre operaciones concurrentes.

Este preflight solo valida captura, correlación y contadores en el CSV. No reemplaza la campaña de 940 s ni modifica el expediente original [T090 del 21 dic](../20261221-T090/informe.md). La serie completa deberá registrar su propio SHA limpio, esquema y huellas de oferta/entregas.

## Archivos

- [Manifiesto](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-preflight-saneado/manifiesto.json)
- [CSV](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-preflight-saneado/metricas.csv)
- [Medición JSON](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-preflight-saneado/medicion.json)
- [Oferta fijada](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-preflight-saneado/oferta-fijada.json)
- [Esquema SQLite](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-preflight-saneado/esquema.json)
- [Entregas saneadas](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-preflight-saneado/entregas.json)
- [Observaciones saneadas](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-preflight-saneado/observador.txt)
- [Llamadas del doble](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-preflight-saneado/llamadas-doble.json)
- [Huellas SHA-256](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-preflight-saneado/SHA256SUMS)
