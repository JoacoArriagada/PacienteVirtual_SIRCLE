# I2 · Confirmación, entrega y conciliación por API

## Problema y expectativa

EV02, EV03 y EV14. FR-002–FR-005 y FR-018. Al confirmar un turno, su acuse y su desenlace durable deben coincidir. Una entrega competidora puede congelar una atención parcial, y los reintentos deben respetar tanto el historial autorizado como el fin de la toma anterior.

## Referencia

Candidato previo `393c6c50f48d050739b560856875a0a818604c4a`, A0 `ee733de7a03083c3c1492aba041c21ed16ab37de`. Los nuevos casos detectaron tres defectos en la base probada. El turno carecía de desenlace durable, la entrega no marcaba la invalidez de la toma en su transacción y, al perder la respuesta HTTP de entrega, la interfaz no consultaba por el acuse.

## Cambio

El registro de ejecución se crea con la reserva. La confirmación revalida titular, fase, revisión y huella, y guarda el resultado, la traza y el acuse en una transacción. La entrega congela el corte e invalida la ejecución activa sin declarar terminado el trabajo físico. La recuperación consulta primero el estado autorizado. Tras un fin comprobado que siguió a incertidumbre, solo la clave y el permiso de la última ejecución, junto con la revisión y la huella originales, pueden abrir otra toma.

## Reproducción

Ejecutar `cargo test --locked --offline` con Rust 1.100.1, los directorios `backend/`, `datos/` y `frontend/tests/fixtures/` en solo lectura y compilación en volumen aislado. En `frontend/`, ejecutar `node scripts/build.mjs --ejemplo` y `node --test tests/flujo_pendiente.test.mjs` con un Chrome local en `SIRCLE_CHROMIUM`.

## Observaciones

Pasaron 82 pruebas Rust, con 8 omitidas por configuración, y 13 pruebas Chrome. El control de entrega recuperó el corte original por GET con un único POST. Un error de commit durante una entrevista activa no invalidó su toma. Tras la entrega confirmada, la toma perdió autoridad para confirmar aunque el doble aún no había respondido. Una recuperación autorizada abrió una segunda toma y solo un turno llegó a persistirse.

## Comparación

Los controles dirigidos pasaron de detectar ausencia de desenlace, ausencia de invalidación y falta de conciliación a verificar los tres efectos. Las pruebas no miden tiempo de inferencia ni ahorro de memoria.

## Soporte

[Manifiesto](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T151456Z-I2-T025-T027/manifiesto.json) · [Resultados por tarea](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T151456Z-I2-T025-T027/pruebas/resultados.json) · [Huellas](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T151456Z-I2-T025-T027/SHA256SUMS)

## Limitaciones y regresiones

La recuperación HTTP está verificada con doble. La interfaz de recuperación expresa del chat se completa en T029. La paginación cubre entrevistas con ID público. La vista y el acuse de entrega mantienen su consulta autorizada. La migración de vuelta conserva el lector de registros legados y bloquea el descenso que perdería nuevas ejecuciones.

## Dictamen

2026-12-17 UTC. T025–T027 verificados. La puerta I2 queda pendiente.
