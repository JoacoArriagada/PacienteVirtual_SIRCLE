# Proyección selectiva y persistencia de referencias

Doce diálogos de ensayo con 30, 50 y 100 turnos cubrieron LR, Nannu, Acompañante y Dan Sparks. La selección recuperó 36 referencias distantes mediante extremos y menciones explícitas, preservó negación y momento y devolvió un solo hecho vigente pertinente por caso. Un selector repetido conservó una sola referencia. Los controles descartaron turnos ajenos y de fase posterior y denegaron la proyección cuando faltó la concesión o cambió la revisión.

La transacción de escritura conservó las tres referencias anteriores en orden y rechazó una confirmación con revisión obsoleta antes de producir otro turno. El caso se reproduce con `cargo test --offline --manifest-path backend/Cargo.toml --lib proyecta_referencias_lejanas`. La concesión aislada solo permite ensayar la proyección sobre una base temporal. Su vinculación al planificador real corresponde a T080 y T087. [Resultados](pruebas/resultados.json)
