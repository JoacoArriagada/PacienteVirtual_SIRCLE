# Reconciliación de presupuesto y contexto de I3

Revisión probada `0c9e1730821efd3130eff5ac0d6c512e5fc70590`. T049 cumple el control sin generación. El [inventario GGUF](../20261218-tokenizador/pruebas/resultados.json) fija el vocabulario, las fusiones, 256 bytes y la huella de plantilla. El [contraste de Ollama](../20261218-render-ollama/pruebas/resultados.json) verifica el marco renderizado y ventanas efectivas de 2.048 y 4.096. El código acota por bytes el marco y el texto, y limita la cota a los roles y plantilla auditados. Pasaron cinco pruebas de presupuesto y cuatro de IPC. Los ensayos autorizados de recuentos reales, prefijos y costes corresponden a T087 y T122.

T052 recuperó 36 antecedentes propios en doce diálogos de 30, 50 y 100 turnos. El contraste sigue parcial mientras falten los planes y la atribución por operación. La comprobación de T055 queda parcial sobre esta revisión. La [puerta previa](../puerta-T055/informe.md) conserva su alcance histórico.

Con batería, Docker Linux con cgroups v2 y el clon A0 en disco persistente, la segunda muestra del preflight registró 10.436.964.352 bytes disponibles frente a los 10.737.418.240 requeridos. El riesgo es interrumpir la serie o perder comparabilidad bajo presión. T005 retoma la medición con una comprobación previa apta. T115 y T121 deberán verificar las condiciones de sus propias series.

Reproducir los controles con `cargo test --offline --manifest-path backend/Cargo.toml --test mensajes --test presupuesto` y `cargo test --offline --manifest-path backend/Cargo.toml --lib proyecta_referencias_lejanas -- --nocapture`. [Resultados](pruebas/resultados.json) · [Preflight](pruebas/preflight.json)
