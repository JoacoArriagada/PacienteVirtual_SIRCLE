# I2 · Migración, autorización y vigencia de la reserva

## Problema y expectativa

EV02 y EV03. FR-001–FR-004, NFR-001–NFR-002 y SC-01–SC-02. Perder una renovación quita autoridad para confirmar. Mientras se desconoce el fin del trabajo, una nueva solicitud debe quedar excluida.

## Referencia

I2 después de T017–T020 en `ef608dc16a18e724ad6119431abb27ea103db1e4`, A0 `ee733de7a03083c3c1492aba041c21ed16ab37de`. La prueba dirigida demostró que el flujo anterior liberaba la toma antes de que respondiera el motor simulado. También detectó respuestas privadas sin la cabecera de caché y el alta con campo desconocido aceptada como reenvío.

## Cambio

La migración informa de reservas v26 incompatibles antes de modificarlas. El router aplica `no-store` a la API, el cuerpo de sesión y alta se valida de forma estricta y el alcance del docente vuelve a comprobar la actividad. El alta usa la misma autorización de estudiante que las vistas. Una toma que pierde vigencia deja de poder confirmar. Se sigue esperando el fin por el canal. Un error de canal conserva un registro incierto. SQLite solo mantiene escrituras breves para cada transición.

## Reproducción

En Docker 29.9.3, imagen Rust 1.100.1 y red externa desactivada, ejecutar `cargo test --locked --offline --test acceso --test autorizacion --test observabilidad --test restauracion --test turnos_reenvio --test entregas`. Usar fuentes en solo lectura, límites de 3 GiB y 3 CPU, y las bases temporales creadas por las pruebas. La prueba de vencimiento bloquea la primera llamada, vence la toma y espera 11 segundos para atravesar el intervalo de renovación de 10 segundos.

## Observaciones

Pasaron 16 pruebas de Rust. En el caso de vencimiento hubo 1 llamada al doble, 2 rechazos de solicitudes incompatibles, 0 turnos y 0 trazas. Tras recibir el acuse del doble, el identificador original siguió consultable como resuelto. La restauración pasó cinco pruebas, incluido el caso negativo de reservas heredadas.

## Comparación

En el control de vencimiento, la revisión anterior respondía antes de que el doble confirmara el fin. La revisión verificada mantuvo el estado incierto y conservó el identificador hasta la resolución. No se tomó el tiempo del doble como latencia del modelo.

## Soporte

[Manifiesto](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T150456Z-I2-T021-T024/manifiesto.json) · [Resultados por tarea](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T150456Z-I2-T021-T024/pruebas/resultados.json) · [Huellas](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T150456Z-I2-T021-T024/SHA256SUMS)

## Limitaciones y regresiones

La barrera de motor entre clases se implementa en I5. La recuperación expresa cuando se acredita el fin de una ejecución incierta sigue en T027. Las pruebas de este expediente ejercitaron el canal con doble, sin cargar un modelo ni medir la capacidad del anfitrión.

## Dictamen

2026-12-17 UTC. T021–T024 se verificaron con el esquema v27, controles de acceso, pruebas de alcance y una carrera de renovación. T025 en adelante conserva sus criterios y evidencias pendientes.
