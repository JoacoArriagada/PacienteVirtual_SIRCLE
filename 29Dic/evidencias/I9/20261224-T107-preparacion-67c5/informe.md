# Prueba focal de preparación T107 en el candidato 67c5e244

Fecha: 2026-12-24. SHA del producto: `67c5e2446b6560e57df0f4cdebc34bf095e75488`. Árbol del producto antes de agregar esta evidencia: `0d236e5b69fe101d16907ebbe0dc827b337e61c2`.

## Ejecución

Se corrió en el worktree limpio `PacienteVirtual_M02_candidato_2903c13f`, con un trabajo de compilación concurrente como máximo. El comando completo fue:

```sh
CARGO_BUILD_JOBS=1 cargo test --offline --locked --features dobles-m02 --test preparacion
```

Resultado esperado: tres pruebas aprobadas, incluyendo `preparar_motor_solo_publica_marca_si_la_carga_no_genero_texto`, que había fallado en el producto `2903c13f` por el predicado awk multilínea del sensor. Resultado observado: 3 aprobadas, 0 fallidas, código de salida 0. La salida completa está en `pruebas/preparacion.log`.

No se inició Compose, no se descargó ningún modelo y no se envió inferencia. La suite acredita únicamente estos tres casos del binario de preparación. No cubre todos los controles de `backend/tests/router.rs` que T107 enumera, así que no basta por sí sola para cerrar T107 ni T114.

## Reanudación

Para acreditar T107 completo en esta revisión, ejecutar también el conjunto dirigido de router y los controles de pérdida, protección, recuperación y precedencia 503/429 de la tarea, conservar sus resultados en el mismo SHA y recalcular elegibilidad. T115 permanece fuera de este expediente.

Las huellas del informe, JSON y log están en `SHA256SUMS`.
