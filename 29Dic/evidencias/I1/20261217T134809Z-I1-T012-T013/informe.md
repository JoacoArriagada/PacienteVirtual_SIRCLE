# T012 y T013 · Ejecutor focal y conciliación

Referencia original M01: `ee733de7a03083c3c1492aba041c21ed16ab37de`. Revisión anterior al cambio: `0cebcea6`. El commit que introduce este expediente identifica también el ejecutor probado.

Las 14 pruebas de Node pasaron. Cubren modalidad histórica, operaciones lógicas frente a envíos físicos, percentiles con censura, restauración SQLite, calendario abierto, guiones focales, resultados útiles, pares, reintentos autorizados, incertidumbre y recuperación de solo lectura sin clave. La marca de doble y la huella del corte SQLite se comprueban antes de emitir ofertas desde el CLI.

Reproducir desde la raíz con `node --experimental-test-isolation=none --test pruebas/capacidad/{perfiles,comparar}.test.ts`. Se requiere loopback para el servidor HTTP de ensayo. El TAP conserva los resultados funcionales. Sus tiempos corresponden al proceso de pruebas. Las comparaciones con Ollama y la calibración de coste quedan pendientes.

[Resultados](../../../../specs/002-optimizacion-recursos/evidencias/I1/20261217T134809Z-I1-T012-T013/pruebas/resultados.tap) · [Huellas](../../../../specs/002-optimizacion-recursos/evidencias/I1/20261217T134809Z-I1-T012-T013/SHA256SUMS)
