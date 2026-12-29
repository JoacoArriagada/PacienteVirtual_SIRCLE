# I2 · Controles de acceso, carreras, navegador y restauración

## Problema y expectativa

EV02, EV03 y EV14. Las pruebas T017–T020 cubren P03, FR-001–FR-005, NFR-002 y SC-01–SC-02. Un rechazo previo por revisión debe permitir recuperar la vista propia sin otro envío. Si se desconoce el resultado, el chat tiene que conservar la operación para consulta.

## Referencia

La base es `543e146f1cb30c6abb8d71a5d9f04a1d7c92196a`. Se reutilizó la [referencia de T016](../referencia-T016/informe.md) y A0 `ee733de7a03083c3c1492aba041c21ed16ab37de`. En la base pasaron 10 controles dirigidos de Rust. El nuevo control de Chrome reprodujo el bloqueo y el control HTTP confirmó que faltaba un código estable para distinguir ese rechazo.

## Cambio

Se añadieron los cinco titulares, su matriz de acceso a operaciones propias y la prueba de toma vencida con motor bloqueado. Se ejercitó una proyección de laboratorio sobre una copia tras nuevas escrituras. El backend devuelve `revision_obsoleta` en el rechazo previo. Solo tras ese rechazo acreditado y un 404 por la misma clave, el chat limpia el pendiente y consulta la revisión autorizada. El siguiente envío requiere acción del usuario.

## Reproducción

En Rust 1.100.1, montar `backend/` y `datos/` en solo lectura con directorio de compilación independiente. Ejecutar `cargo test --locked --offline --test acceso --test autorizacion --test entregas --test restauracion --test turnos_reenvio`. Repetir las suites `turnos_reenvio` y `entregas` veinte veces. En `frontend/`, usar Node 24.18.0 y Chrome indicado por `SIRCLE_CHROMIUM`, ejecutar `node scripts/build.mjs --ejemplo` y `node --test tests/flujo_pendiente.test.mjs`.

## Observaciones

Pasaron 12 pruebas de Rust, 12 pruebas en Chrome y 20 de 20 repeticiones de las cuatro pruebas de carreras. Los cinco titulares consultaron su acuse y se denegaron las 20 consultas dirigidas. El docente ajeno quedó fuera de las trazas. La toma vencida no dejó turno ni traza. La copia conservó dos confirmaciones y los vínculos de sus trazas después de proyectar a v26 y migrar hasta v27.

## Comparación

El control negativo de navegador detectó que la versión base consultaba únicamente la operación. Con el cambio también se consulta la vista y el siguiente envío deliberado usa la revisión vigente. Los tiempos del doble son datos de prueba funcional y la serie carece de comparación física.

## Soporte

[Manifiesto](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T145827Z-I2-T017-T020/manifiesto.json) · [Resultados por tarea](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T145827Z-I2-T017-T020/pruebas/resultados.json) · [Huellas](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T145827Z-I2-T017-T020/SHA256SUMS)

## Limitaciones y regresiones

La reversión se comprobó en una copia que admite la proyección a v26. El ensayo rechazó una reserva con metadatos que v26 perdería. La prueba de migración no autoriza un descenso sobre una base en servicio. Este expediente no acredita los resultados de la puerta de I2 ni los criterios completos de aceptación. La consulta previa de T005 encontró 4.152.565.760 bytes asignados a Docker frente al perfil requerido de 8 GiB y 2.715.456 KiB libres en Windows frente al mínimo de 10 GiB disponibles para la prueba. No se cargó el modelo.

## Dictamen

2026-12-17 UTC. Los controles de diseño de prueba de T017–T020 están verificados. La comprobación final de I2 sigue en T030 y T039. La medición T005 queda abierta para un anfitrión que pueda sostener el perfil.
