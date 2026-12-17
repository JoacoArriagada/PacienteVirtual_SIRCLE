# Puerta técnica I1 · EV01

El ensayo focal reprodujo la misma secuencia en A0, A y B inicial. Cada brazo obtuvo cinco respuestas terminales, tres llamadas al doble, un turno persistido y una traza. Las solicitudes al doble, respuestas normalizadas y efectos coincidieron. El cotejo detectó un orden de llamadas alterado. Se excluyeron únicamente identificadores volátiles de respuesta y se conservaron las relaciones entre identificadores históricos asignándoles etiquetas estables. Los brazos y resultados están registrados en `datos/`.

## Reproducción

Extraer los árboles de las tres revisiones de `datos/revisiones.txt` en directorios distintos con `git archive`. Copiar `pruebas/capacidad/fixtures/equivalencia_focal.rs` a `backend/tests/` de cada copia. En A y B, sustituir el comentario `OBSERVADOR_DE_ENSAYO` por `let estado = estado.con_observador(sircle::shared::trazas::Observador::nuevo(|_| {}));`. Ejecutar `cargo test --offline --test equivalencia_focal -- --nocapture` desde el backend de cada copia y pasar las tres salidas a `cotejar_equivalencia.py` en orden A0, A, B. El ensayo usa SQLite independiente y un motor HTTP de doble en loopback. El fichero de salida contiene huellas de las respuestas y peticiones normalizadas, sin recoger credenciales.

## Dictamen

Equivalencia funcional acreditada en la oferta focal y desenlaces conciliables 5/5 por brazo. La revisión A introduce observación en fronteras HTTP, SQLite, IPC e inferencia, y sanea el registro histórico. Los eventos adicionales de A y B son diagnósticos. Las etapas futuras de M02 permanecen ausentes en este corte.

La reserva C se comprobó por SHA-256 sin abrirla. Su huella coincide con la registrada al fijar la referencia. La validación física T005, el coste del observador, muestras de reposo, variabilidad A/A y métricas comparativas de RAM, CPU y latencia permanecen pendientes de anfitrión apto. Los tiempos de los dobles no se usan para acreditar rendimiento. T121 conserva la comprobación pendiente. La puerta técnica permite avanzar a T016.
