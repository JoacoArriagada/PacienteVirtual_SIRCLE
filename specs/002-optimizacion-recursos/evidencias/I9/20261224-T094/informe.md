# T094 · migración reversible de la cola de evaluación

**Revisión:** `ab7e582f3186e4d8ca548102e5922d1f6e7d3b07`.  
**Control:** `migra_el_orden_de_las_entregas_heredadas_sin_convertirlo_en_hora_de_recepcion`, sobre fixture SQLite temporal del test.

```sh
SIRCLE_T094_V28_RESTORED="$PWD/specs/002-optimizacion-recursos/evidencias/I9/20261224-T094/pruebas/restaurada-v28.sqlite" \
cargo test --offline --locked --manifest-path backend/Cargo.toml --features dobles-m02 \
  --test recuperacion_e22 migra_el_orden_de_las_entregas_heredadas_sin_convertirlo_en_hora_de_recepcion \
  -- --exact --nocapture
```

**Resultado:** código 0, 1 aprobada, 22 filtradas. El control crea trabajos legados con empate de `creado_en`, preserva estados y orden determinista, migra 28→29, abre el respaldo con la nueva versión, repite la apertura sin alterar el resultado y verifica restauración independiente. El artefacto exportado por `SIRCLE_T094_V28_RESTORED` se inspeccionó con SQLite: `user_version=28`, `integrity_check=ok`, cero violaciones FK y dos trabajos; conserva la estructura anterior sin `llegada_verificada`. El test también contrasta las secuencias de v29 y el índice de abiertos.

El control usa fixture y no mide recepción de producción, plazos ni SC-10. T095 queda separado: llegada UTC y secuencia reales para altas nuevas. El log y la copia v28 restaurada son artefactos de esta ejecución.
