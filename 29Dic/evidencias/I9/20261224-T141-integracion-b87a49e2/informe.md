# Revalidación T141 en el candidato integrado 6+2

Fecha: 2026-12-24.

## Revisión y alcance

- SHA de producto candidato: `b87a49e278c0a10577399dcbfc98f487ed6cc5f2`.
- SHA del árbol del producto: `bba53bc9fa67215d083e2ce855b8afa8a4345fef`.
- Revisión donde se ejecutó el control focal: `d88efa3fdd73168e9b25dc106a8e97b0b0267542`.
- Se compararon ambos commits. Entre ellos no cambiaron `backend/src/modules/entrevista/catalogo`, `backend/src/modules/evaluacion`, `backend/tests/catalogo_reversion.rs` ni `backend/tests/agente_evaluador.rs`. El cambio integrado del perfil 6+2 no modifica los oráculos de T140/T141.

## Evidencia cotejada

1. Activación y reversión para altas nuevas, conservación de una entrega y un intento V1 anteriores, y persistencia de versión para intentos nacidos con V2: [control T140, 1/1](../20261224-rechecks-T140-T141-d88efa3f/informe.md).
2. Rectificación con motivo y cita del propio intento, revisión nueva, fundamento anterior recuperable y rechazo de actor, motivo, cita o revisión inválidos: [control T141, 1/1](../20261224-rechecks-T140-T141-d88efa3f/informe.md).
3. Conciliación antes/activación/reversión con la rectificación aislada y registro EV08/SC-16: [pares congelados](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261221-auditoria-138-141/adicional-T140-20261222/datos/pares.csv) y [suplemento de control](../../I8/20261221-auditoria-138-141/adicional-T140-20261222/informe.md).

El resultado de rectificación es 1/1 para la operación de fixture observada; el 100 % se limita a ese caso. Las fixtures de activación/reversión y rectificación son separadas, como indican los expedientes, y no se presenta como un ensayo físico único ni como acreditación general de SC-16. No se copiaron conversaciones ni se atribuyeron IDs históricos.

## Oráculos, resultado y reanudación

- T140: `cargo test --offline --locked --features dobles-m02 --test catalogo_reversion cambiar_y_revertir_el_catalogo_solo_afecta_altas_nuevas`; salida 0, 1 aprobada.
- T141: `cargo test --offline --locked --features dobles-m02 --test agente_evaluador rectifica_con_motivo_y_reproduce_desglose_de_v1_despues_de_v2`; salida 0, 1 aprobada.
- Las salidas y códigos están en `../20261224-rechecks-T140-T141-d88efa3f/`; sus hashes aparecen en el manifiesto de esa carpeta.
- Reanudar T141 si cambia cualquiera de las fuentes de catálogo/evaluador enumeradas arriba, sus oráculos, o la semántica de rectificación. Qwen real y las series comparativas siguen fuera de este control.

