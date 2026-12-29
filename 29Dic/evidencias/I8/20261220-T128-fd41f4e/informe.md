# T128 · lectura B autenticada en T119

## Resultado

En el mismo candidato `fd41f4e6696ed06884312d950cb4e247775e704f` fijado para T120 se completaron dos ráfagas autenticadas de lectura pura: **200/200 propias**, sin errores ni cruces. Los p95 fueron **402 ms** y **386 ms**, ambos por debajo de 1 s. Se confirmaron **100 historiales propios** y **100 accesos ajenos denegados**.

## Ejecución aislada

Se extrajeron desde T119 `backend/`, `frontend/`, `datos/` y `pruebas/capacidad/`. Node 24.24.0 ejecutó `sesiones_abiertas.ts` contra `127.0.0.1:18088` en un contenedor Docker con `network none`, sin bind mounts. Se preparó SQLite nueva en `/d-data/lectura.sqlite`. El servidor usó el catálogo de ensayo y `OLLAMA_URL=http://127.0.0.1:39997`, sin servicio en ese puerto; el estado público informó `modelo.disponible=false`.

## Oráculos

- Ronda 1: 100/100 propias, cero errores, p95 402 ms; referencia 438 ms, diferencia -36 ms.
- Ronda 2: 100/100 propias, cero errores, p95 386 ms; referencia 384 ms, diferencia +2 ms.
- La muestra contiene 200 acciones `abrir`, todas HTTP 200. Hubo 100 historiales propios y 100 probes ajenos denegados; cruces, duplicados, pérdidas, persistencias sin acuse y esperas SQLite ocupada: cero.
- Telemetría: registro Axum presente, sin truncar ni eventos inválidos; cero recepciones, intervalos de entrevista, intervalos de evaluación o entregas. El log de servidor contiene cero `SIRCLE_INFERENCIA` y cero `SIRCLE_TRABAJADOR_OPERACION`. El pico de inferencia es `null` porque no ocurrió una operación; no se interpreta como una medición física de cero.

## Alcance

Se acredita el control funcional B de solo lectura que T128 permite cerrar después de T120. Las diferencias frente a 438/384 ms son descriptivas y no acreditan una mejora comparativa. R, las diez ráfagas, el perfil físico de B, Qwen real, SC-15 y cupo continúan en la campaña futura posterior a T127.

## Artefactos

- [Resultados](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261220-T128-fd41f4e/pruebas/resultados.json) · [Métricas por ronda](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261220-T128-fd41f4e/datos/metricas.csv) · [SHA256SUMS](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261220-T128-fd41f4e/SHA256SUMS)
- [Lecturas, autorizaciones y telemetría](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261220-T128-fd41f4e/pruebas/lecturas.json)
- [Log del runner](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261220-T128-fd41f4e/pruebas/runner.txt) · [Log del servidor](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261220-T128-fd41f4e/pruebas/server.txt) · [Preparación](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261220-T128-fd41f4e/pruebas/preparar.txt)
- [Manifiesto](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261220-T128-fd41f4e/manifiesto.json)
