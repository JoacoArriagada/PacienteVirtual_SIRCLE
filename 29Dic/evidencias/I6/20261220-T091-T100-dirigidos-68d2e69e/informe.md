# I6 · evaluación durable y concurrencia

Se ejecutaron los controles en una copia de `68d2e69e075f93236d8772e0bf608d9d1bce49bd` con la prueba nueva de `backend/tests/recuperacion_e22.rs` (SHA-256 `846e6157aa03b77cf0e09223faeef13b1e1a9c0133b7e0d22019fc65a9ca8428`). Rust 1.100 en un contenedor sin red, dependencias de `Cargo.lock`, bases temporales por prueba. El informe registra preparación de I6 mientras T090 sigue abierta.

```sh
cargo test --offline --locked --manifest-path backend/Cargo.toml --features dobles-m02 \
  --test recuperacion_e22 --test agente_evaluador --test version_rubrica --test visibilidad -- --nocapture
```

| IDs | Oráculo y resultado |
| --- | --- |
| T091, T094–T097 | Orden legado y llegada verificada, reenvío, reinicio, pérdida de toma, 15/30 s y respuesta tardía se comprobaron en `recuperacion_e22` (22/22). |
| T092, T098–T099 | Instantánea de rúbrica, citas, exclusión de encuestas, distinción de omisión y acuse sin evento, E12 A/B con doble y conservación de versiones. `agente_evaluador` (18/18, dos casos de motor real ignorados) y `version_rubrica` (1/1). |
| T100 | Una primera inferencia detenida en el doble conserva su toma y su ejecución. Un segundo despertar no confirma borrador ni despacha. Al liberar el doble queda una evaluación, una revisión inicial, una traza y una ejecución confirmada. |
| T093, T101–T102 | Reactivación simultánea con un ciclo y acuse únicos, visibilidad por propietario (1/1), rectificación con motivo y publicación de la revisión elegida tras resolver post. El recorrido docente se registra por separado. |

El primer intento del control T100 usó el supervisor histórico y no encontró la fila de ejecución que exige el oráculo. Se cambió al supervisor controlado y pasó 1/1 antes de repetir las cuatro suites. El primer intento conjunto no compiló `visibilidad` por faltar `frontend/tests/fixtures/reserva-publica.json` en la copia. Se repitió con los fixtures del mismo SHA.

[Salida de los controles](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261220-T091-T100-dirigidos-68d2e69e/pruebas/controles.txt). SHA-256 del registro íntegro `2e1977954fbdc040553dba213db568ca2f7e3a6e223cd9fa0c734a1b30586f3d`. Para cierre queda cotejar cada oráculo con su fila y la secuencia de dependencias de I6, además de la serie M y el ensayo de restauración de la migración.
