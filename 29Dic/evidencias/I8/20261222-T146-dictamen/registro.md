# T146 · dictamen funcional de Joaquín · 22 dic 2026

## Decisión registrada

Joaquín Arriagada: **aprobar la entrega funcional** con las desviaciones del informe T145. No equivale a aceptar Qwen real, Compose, el perfil físico, SC-15, capacidad o cupo.

| Campo | Valor |
|---|---|
| SHA limpio del snapshot de decisión | `4f53776338ae112b41a41275a708e50cec4e13c2` |
| SHA del producto probado | `7774fc8fe3e386bf955eb730e66d44507e214cba` |
| Evidencia que se dictaminó | [Informe T145 para Andrés Santos](../20261222-T145-informe-funcional-andres-santos/informe.md) |
| SHA-256 del informe | `a3fe778298400c59816664d912250b2f23cd0408bb1105c6f1b383aa701b8458` |
| Decisión | `aprobar` |

El SHA de snapshot se generó en un clon limpio a partir del producto `7774fc8`; el commit `4f5377` añade el expediente funcional y la marca T145, sin cambiar fuentes de producto. `tools/flujo_m02.py registrar-dictamen` validó dependencias, revisión ciega custodiada, SHA candidato limpio y huella del informe. El registro de forma validada está en [dictamen.json](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261222-T146-dictamen/dictamen.json). El repositorio principal no se reescribió para crear ese candidato.

## Alcance de las desviaciones

- Qwen real y Compose no se ejecutaron.
- Los 17 hitos opcionales T005, T115, T121–T127 y T129–T136 permanecen abiertos.
- SC-15, optimización medida, estabilidad física y cupo no están demostrados.
- Copias y sondeos internos de SQLite en T090 permanecen ausentes; CPU total de operación no atribuida.
- T139 acredita un replay trazable nuevo en copia, no una correlación recuperada de IDs históricos.
- Las quince referencias R4 no son comparables sin la fuente autorizada.

El informe T145 conserva estas ausencias y la condición para reanudar cada rama. C sellado y originales permanecen bajo custodia.
