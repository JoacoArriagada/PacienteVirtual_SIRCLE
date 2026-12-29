# I2 · Revisión de valoración, razonamiento y encuestas

## Problema y expectativa

EV03, EV06 y EV14. FR-003, FR-004, FR-023 y FR-024. Una revisión obsoleta no debe generar una consulta de ECG ni confirmar una escritura clínica o educativa nueva.

## Referencia

Los [controles de US4](../20261217T153058Z-I2-T031-T033/informe.md) fijaron los casos anteriores a la implementación. La revisión de partida es `3b5418029845fe647fb0565ed4500a7f9c5a55db`, con A0 `ee733de7a03083c3c1492aba041c21ed16ab37de`.

## Cambio

Valoración, orden, razonamiento y encuestas usan la validación común de revisión. Las escrituras clínicas independientes comprueban la reserva activa. La primera lectura de ECG usa una clave interna ligada a la orden y confirma marca, revisión y acuse juntos. Una relectura conserva su efecto original. La encuesta post conserva su independencia después de la entrega.

## Reproducción

Con Docker sin red externa, ejecutar `cargo test --locked --offline` con Rust 1.100.1 y los montajes de fuente y fixtures en solo lectura. En el frontend, ejecutar `node scripts/build.mjs --ejemplo` y `node --test` con Chrome local.

## Observaciones

Pasaron 84 pruebas Rust y 16 de frontend. La primera lectura obsoleta devolvió 409. Las lecturas concurrentes dejaron un informe marcado una sola vez. El borrador volvió a abrir con el mismo orden de evidencias, y las dos formas de encuesta conservaron su ciclo esperado.

## Comparación

La revisión vencida pasó de aceptar la primera lectura a rechazarla sin efecto. Se verificó que los acuses previamente confirmados siguen recuperándose. Los casos usan medidas de ensayo y no prueban capacidad o ahorro de RAM.

## Soporte

[Manifiesto](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T153710Z-I2-T034-T036/manifiesto.json) · [Resultados por tarea](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T153710Z-I2-T034-T036/pruebas/resultados.json) · [Huellas](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T153710Z-I2-T034-T036/SHA256SUMS)

## Limitaciones y regresiones

Ocho pruebas Rust y dos pruebas de navegador quedan fuera de este comando por su configuración. Los controles integrados de recorrido, instrumentos y paridad siguen a cargo de T037–T039.

## Dictamen

2026-12-17 UTC. T034–T036 verificadas con pruebas dirigidas y regresiones. Continúa T037 sobre esta revisión.
