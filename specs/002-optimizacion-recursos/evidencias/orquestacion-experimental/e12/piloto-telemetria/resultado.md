# E12 B: identificación de la guarda clínica

Fecha: 2026-12-29. Candidato experimental `ac3bf20d7bb4a3bcfc9144c5177b1c80342c1ed7`, imagen `sha256:6a3a992824cc3b1ef0494ed90087bc3a50f5e71d7135564fcd3ab85f91392f1a`; modelo `d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04`. Pila temporal aislada `sircle-e12-b-r5-telemetry-red2-paused-20261229`, régimen red:pausado. El ensayo utilizó una única entrega ficticia confirmada; la pila se detuvo conservando su volumen.

La salida del motor superó la comprobación de citas y presupuesto; la telemetría del backend registró `omision_decisiones_con_evidencia` al aplicar la rúbrica. La entrega pasó a revisión técnica y no se registró evaluación. La última observación resumida del estado docente corresponde a t0 + 71,118 segundos: no acredita la observación completa de 240 segundos. Se mantiene el rechazo y no se acredita E12 B.

El resumen registra ventana 4096, entrada de cota 2587, HTTP 201 sin reenvío y 74 muestras de recursos: máximo de memoria de inferencia 5.615.890.432 B, cuota 5.905.580.032 B, sin swap, OOM ni eventos de límite; `MemAvailable` mínimo 9.600.864 KiB. La serie informa AC conectado. El sensor contractual montado en los servicios registró temperaturas entre 45 y 93 °C; 20 de 74 muestras superaron 65 °C y dos alcanzaron al menos 92 °C. La API registró `espera_termica` a t0 + 6,818 s, después de asignarse el permiso a t0 + 5,84 s. La guarda impidió nuevas admisiones, pero no canceló la inferencia en curso. No se observó una lectura posterior de la API que demuestre la categoría `temperatura`; este ensayo es diagnóstico y no acredita una réplica de aceptación térmicamente estable.

El expediente físico completo, con trazas y configuración de la prueba, se conserva en `~/sircle-exp-qwen/evidence/e12-http-fisico-20261228/attempt-E12B-telemetry-red4-20261229/`. Los resúmenes reproducidos aquí tienen estas huellas SHA-256:

- `result-summary.json`: `9d978be5e446ca484f4f3a7bb10f1b6829128fabff0c162d1b5c9c997a1a10b0`.
- `terminal-result.json`: `0d9bd03cc11b22f2fa6b0021e5d3a8181bda5221282e9fbdc3117d79cc9bff02`.

La corrección experimental siguiente debe limitar las opciones ofrecidas al modelo solo cuando aplique la misma condición de la rúbrica, mantener la validación del backend y repetirse con una nueva entrega y preflight vigente.
