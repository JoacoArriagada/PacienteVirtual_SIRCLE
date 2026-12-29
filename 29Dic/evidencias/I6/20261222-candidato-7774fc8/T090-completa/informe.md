# T090 · repetición completa de M en candidato limpio

## Ejecución y referencia

Se repitió la serie M desde el worktree limpio del candidato `7774fc8fe3e386bf955eb730e66d44507e214cba`, con doble HTTP local y Node 24. El proceso pasó en 940,54 s para un corte calendario de 940.000 ms: 75/75 operaciones confirmadas, 72 entrevistas útiles, 3 entregas y 3 entregas visibles. Se correlacionaron 81 solicitudes HTTP con 810 observaciones de servidor, sin observaciones inválidas, y se guardaron 941 muestras de recursos.

La oferta lógica coincide con la revalidación conservada del 21 dic (`d48855427e47ec88f5b770ab21954bdfef16973e27b46fc6faa1cdeec897e1be`). También coinciden `user_version=29`, 78 objetos y el SHA-256 canónico del esquema `07ebecde79bd9493fc39a9386f61277dd26501ccfa1e998dd8c7977fe6593b84`. La revisión, la oferta y el esquema quedan fijados como referencia para T103. El SHA canónico de los datos de oferta y sus identificadores de ejecución varía entre series; no se confunde con el digest lógico estable.

La serie original del 21 dic permanece intacta en [su expediente](../../20261221-T090-revalidacion-clean-2fd/informe.md): 940,76 s, 75/75, 72 entrevistas útiles y 3 entregas visibles. Esta repetición no la sustituye.

## CPU y señales de escritura

El CSV tiene 75 filas y CPU SQLite atribuible en las 75. Las 162 observaciones SQLite también contienen CPU. La suma fue 1.195.899 µs, con mínimo 4.345 y máximo 48.620 µs. Mide CPU del hilo dentro de las clausuras SQLite síncronas; excluye apertura de conexión, runtime, inferencia y trabajo en otros hilos, así que no se presenta como CPU total de operación.

Se observaron 81 `BEGIN IMMEDIATE`, 1.681.948.295 ns de espera SQLite y 1.518.121.836 ns de commits. Las visibilidades desde el acuse fueron 1.021,433 ms, 1.017,774 ms y 1.021,844 ms; las cotas desde el commit hasta recepción docente fueron 1.032,939 ms, 1.027,741 ms y 1.032,283 ms. Se conservan como observaciones de esta serie, no como garantía universal.

## Ausencias conservadas

- `copias_bytes` está vacío en las 75 filas: no existe un contador exhaustivo de clonaciones y asignaciones. Instantánea serializada, proyecciones, HTTP e IPC son señales distintas.
- `sondeos_internos_sqlite` está vacío en las 75 filas: `busy_timeout` usa el callback nativo que no expone el contador. Los intentos `BEGIN IMMEDIATE` y su espera sí se registran.
- La CPU total por operación no está atribuida. No se reparten ciclos concurrentes del runtime, el modelo u otros servicios.
- Se usó el doble HTTP local. No se ejecutó Qwen real ni se midió capacidad física; no se concluye SC-15.

## Saneamiento y archivos

En `medicion.json` y `observador.txt` se sustituyeron de forma estable 174 referencias opacas únicas por `ref-` y los primeros 16 caracteres de SHA-256 del token. Se conservaron sus enlaces entre artefactos. La oferta visible contiene conteos y huellas, no preguntas, respuestas, cookies, identidades ni IDs operativos. [sanitizacion.json](../../../../../specs/002-optimizacion-recursos/evidencias/I6/20261222-candidato-7774fc8/T090-completa/sanitizacion.json) registra los controles: 75 filas, CPU completa y ambas ausencias intactas.

- [Manifiesto reproducible](../../../../../specs/002-optimizacion-recursos/evidencias/I6/20261222-candidato-7774fc8/T090-completa/manifiesto.json)
- [Métricas CSV saneadas](../../../../../specs/002-optimizacion-recursos/evidencias/I6/20261222-candidato-7774fc8/T090-completa/metricas.csv)
- [Medición](../../../../../specs/002-optimizacion-recursos/evidencias/I6/20261222-candidato-7774fc8/T090-completa/medicion.json) y [observador](../../../../../specs/002-optimizacion-recursos/evidencias/I6/20261222-candidato-7774fc8/T090-completa/observador.txt)
- [Oferta](../../../../../specs/002-optimizacion-recursos/evidencias/I6/20261222-candidato-7774fc8/T090-completa/oferta-fijada.json), [esquema](../../../../../specs/002-optimizacion-recursos/evidencias/I6/20261222-candidato-7774fc8/T090-completa/esquema.json) y [entregas](../../../../../specs/002-optimizacion-recursos/evidencias/I6/20261222-candidato-7774fc8/T090-completa/entregas.json)
- [Llamadas al doble](../../../../../specs/002-optimizacion-recursos/evidencias/I6/20261222-candidato-7774fc8/T090-completa/llamadas-doble.json)
- [Regla de saneamiento](../../../../../specs/002-optimizacion-recursos/evidencias/I6/20261222-candidato-7774fc8/T090-completa/sanear.py) y [resultado](../../../../../specs/002-optimizacion-recursos/evidencias/I6/20261222-candidato-7774fc8/T090-completa/sanitizacion.json)
- [Huellas SHA-256](../../../../../specs/002-optimizacion-recursos/evidencias/I6/20261222-candidato-7774fc8/T090-completa/SHA256SUMS)
