# Revalidación focal T140 y T141 en d88efa3f

Fecha: 2026-12-24

## Revisión

- SHA de producto: `d88efa3fdd73168e9b25dc106a8e97b0b0267542`.
- SHA del árbol: `4e3e974aa40ed9da45d38d73b393d490c5962d80`.
- Código de producto no cambió entre los dos controles.
- Cada prueba usó su fixture SQLite temporal aislada de `backend/tests/fixtures/mod.rs`, sin compartir datos persistentes.
- Se ejecutaron con dobles locales, `--offline` y `--locked`, sin Qwen real.

## T140

Oráculo: `backend/tests/catalogo_reversion.rs::cambiar_y_revertir_el_catalogo_solo_afecta_altas_nuevas`.

```sh
cargo test --offline --locked --features dobles-m02 --test catalogo_reversion cambiar_y_revertir_el_catalogo_solo_afecta_altas_nuevas
```

Resultado: salida 0, 1 aprobada, 0 fallidas. La fixture crea V2 solo en SQLite temporal, fija la versión en un intento nuevo y comprueba que un intento V1 abierto retiene su catálogo. Tras volver a V1, la nueva alta usa V1 y el intento ya creado con V2 conserva V2. La traza y entrega previas permanecen iguales.

## T141

Oráculo: `backend/tests/agente_evaluador.rs::rectifica_con_motivo_y_reproduce_desglose_de_v1_despues_de_v2`.

```sh
cargo test --offline --locked --features dobles-m02 --test agente_evaluador rectifica_con_motivo_y_reproduce_desglose_de_v1_despues_de_v2
```

Resultado: salida 0, 1 aprobada, 0 fallidas. El test cubre rectificación con motivo y cita propia, preservación del desglose previo y rechazo de actor, motivo, cita o revisión inválidos.

## Alcance

Estos rechecks corroboran sus controles en este SHA de producto. No constituyen dictamen SC-16 completo ni cambian por sí solos el tablero o el índice. Los stdout y códigos de salida están guardados junto a este informe. `SHA256SUMS` usa rutas relativas a la raíz del repositorio.
