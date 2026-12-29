# Cierre funcional de T056 y T067

Código base `9b0b84a5`. Sonda `backend/tests/autorizacion.rs` con SHA-256 `d5491716305959ea6d4197687d2910ba19223efd6542ec893e930784c538e4b4`.

T056. El literal de LR con ID de sugerencia devolvió 201 sin invocar el doble. La solicitud contextual devolvió el mismo texto y generó una invocación correlacionada con su operación. El reenvío devolvió el mismo acuse y mantuvo una sola invocación total. Pasaron nueve pruebas de autorización y catálogo mediante `cargo test --offline --manifest-path backend/Cargo.toml --test autorizacion --test catalogo`. Los [23 pares de variantes](../../../../specs/002-optimizacion-recursos/evidencias/I4/20261219-variantes-legado/metricas.csv) completan el contraste por voz. El coste de motor queda para T121.

T067. La [regresión funcional de I4](../20261219-revalidacion-funcional/informe.md) registra 15 pruebas aprobadas y cuatro reservadas para motor real. Los controles activos cubren preguntas rápidas, IPC contextual, caída e invalidaciones por fase, voz, revisión y permisos. T056 satisface la dependencia transitiva pendiente de ese expediente.
