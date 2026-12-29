# I2 · Comparación funcional y puerta técnica

## Problema y expectativa

EV02, EV03, EV06 y EV14. Comprobar que las nuevas comprobaciones de revisión y exclusión preservan la atención, las encuestas y la publicación, con un solo efecto por operación acreditada.

## Referencia

A0 `ee733de7a03083c3c1492aba041c21ed16ab37de`, candidato `334831b08123b28e6d41c4059ac19df9c702f3d0`. Se compilaron desde árboles separados y se usó SQLite temporal nativo de Linux. El [manifiesto](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T154430Z-I2-T038-T039/manifiesto.json) fija las revisiones, la huella del archivo y el navegador.

## Cambio

Se repitieron los oráculos de US1 y US4 sobre el candidato. Se compararon las mediciones, la reanudación educativa y el recorrido de LR con A0. Cada brazo partió de una base propia.

## Reproducción

Ejecutar en ambos árboles `node scripts/verificar-presion.mjs <destino> <base>` y `cargo test --locked --offline --test encuestas --test valoracion`. El guion integrado y el doble se reproducen como en [T037](../20261217T154228Z-I2-T037/informe.md). En I2, activar `SIRCLE_OBSERVACION_ENSAYO=1` en la serie de presión, agrupar los eventos `sqlite` por fase registrada y cotejar el plan de `SELECT EXISTS(SELECT 1 FROM reservas_operaciones WHERE ambito=? AND vence>0)`.

## Observaciones

La cancelación no emitió un POST. Hubo una toma y una marca en ficha por brazo, con dos respuestas del mismo acuse. En la serie educativa hubo tres invitados, dos pre, dos post y un par completo. La serie independiente conservó las dos secuencias opuestas. El recorrido de ambos brazos llegó a la revisión 2 publicada, con presión 148/85 y pulso 102/min.

## Comparación

Los recuentos comparados coinciden. El plan del control de exclusión en A0 muestra un recorrido de reservas. I2 utiliza el índice parcial `reservas_un_activo_por_intento` sobre el ámbito. En la serie de presión de I2 se observaron 16 operaciones SQLite, con duración mínima de 0,418 ms, mediana de 2,533 ms y máxima de 9,560 ms. La duración incluye todas las consultas de cada operación registrada y no aísla el coste de exclusión. A0 se mantuvo sin observación adicional, por lo que no se calculó una diferencia temporal.

## Soporte

[Pares funcionales](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T154430Z-I2-T038-T039/datos/pares.csv) · [Resultados](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T154430Z-I2-T038-T039/pruebas/resultados.json) · [Huellas](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T154430Z-I2-T038-T039/SHA256SUMS). Los expedientes vinculados registran [autorización y carreras](../20261217T152220Z-I2-T028-T030/informe.md), [migración y restauración](../20261217T145827Z-I2-T017-T020/informe.md) y [paridad e instrumentos](../20261217T154228Z-I2-T037/informe.md).

## Limitaciones y regresiones

El cotejo usa una réplica por brazo para los efectos de presión y pruebas independientes de encuestas. La equivalencia comprobada corresponde a estos guiones y al doble. Los resultados no acreditan capacidad, RAM, latencia real ni SC del cierre total. T005 y las campañas físicas siguen abiertas.

## Dictamen

2026-12-17 UTC. T038 cumple en los controles pareados. T039 cierra la puerta técnica de I2 por la conservación de acuses, restauración, ausencia de duplicados y controles de continuidad y paridad. Puede comenzar I3.
