# I2 · Oráculos de valoración, encuestas y recorrido visual

## Problema y expectativa

EV03, EV06 y EV14. Se fijaron controles de primera lectura de ECG, cita propia, reanudación de pre/post y paridad de la práctica de LR.

## Referencia

Base `869d458c27ca4ecafa588cc4524904729b51ab35` y A0 `ee733de7a03083c3c1492aba041c21ed16ab37de`. El [expediente EV01](../../../../specs/002-optimizacion-recursos/evidencias/I1/20261217T124202Z-I1-1501dea0/pruebas/resultados.json) registró la diferencia de altura del chat antes de I2.

## Cambio

Se añadieron los controles de ECG obsoleto, anotación y referencia ajena, y reapertura de la encuesta con otra sesión. El ejemplo muestra el foco al recorrer por teclado las cuatro acciones. La prueba comparativa captura los resultados clínicos antes de juzgar la discrepancia visual de chat.

## Reproducción

Ejecutar `cargo test --locked --offline --test valoracion --test intentos --test encuestas`. Con la compilación de ejemplo ejecutar `node scripts/dev-ejemplo.mjs` y `node scripts/verificar-brazalete.mjs` en procesos separados. Con compilación pública, SQLite nueva y Chrome integrado sin motor, ejecutar `node --test tests/paridad_semana5.test.ts` con `SIRCLE_PARIDAD_DB`, `SIRCLE_PARIDAD_EVIDENCIA` y `SIRCLE_CHROMIUM`.

## Observaciones

Las tres pruebas de encuestas y las dos de intentos pasaron. El control de valoración reprodujo el fallo esperado de ECG obsoleto. El navegador fijó foco visible de 3 px en cuatro acciones del ejemplo. En el cotejo integrado se recorrieron nueve estados y ocho controles de teclado por versión. La geometría y píxeles de las escenas comparadas de brazo, preparación y colocación pasaron.

## Comparación

A escala 1, la altura del chat histórico mide 180 px y la aplicación actual 294,172 px. La tipografía, la alineación, el fondo y el radio comparados coincidieron. La presión 128/78 mmHg y el pulso 112/min provienen del simulador original. La práctica de LR usa 148/85 mmHg y 102/min según los registros autorizados.

## Soporte

[Manifiesto](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T153058Z-I2-T031-T033/manifiesto.json) · [Resultados por tarea](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T153058Z-I2-T031-T033/pruebas/resultados.json) · [Huellas](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T153058Z-I2-T031-T033/SHA256SUMS)

## Limitaciones y regresiones

La prueba de paridad estricta conserva el fallo de altura observado en A0. El oráculo nuevo permite registrar también los controles positivos y la diferencia clínica. La medición física y la equivalencia final quedan abiertas.

## Dictamen

2026-12-17 UTC. T031–T033 tienen los controles de diseño verificados. El fallo de primera consulta se corrige en T034. La discrepancia visual queda visible para T037 y T039.
