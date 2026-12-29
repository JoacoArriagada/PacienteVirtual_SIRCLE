# Revalidación funcional I6 · 21 dic 2026

## Revisión y alcance

- `HEAD`: `2fd35868ec2e1490220b9ce17950930320db37b9`.
- Trabajo de pruebas: `git diff --binary` de los fuentes de calibración, trabajos de evaluación, recuperación y visibilidad, SHA-256 `508a038445b50f68310cfa08de31880890a983ae9f4ed161429fe7d06a829627`.
- No se abrió la base C ni se contactó Qwen real. Los fixtures son sintéticos y usan `dobles-m02`.

## Controles ejecutados

Comando: `cargo test --offline --locked --manifest-path backend/Cargo.toml --features dobles-m02 --test recuperacion_e22 --test agente_evaluador --test version_rubrica --test visibilidad`.

Resultado: `recuperacion_e22` 22/22; `agente_evaluador` 18 aprobadas, 2 ignoradas por requerir Ollama/Qwen real; `version_rubrica` 1/1; `visibilidad` 1/1. Total: 42 aprobadas, 0 fallidas, 2 ignoradas. La lista saneada de controles está en [resultados.txt](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-revalidacion-funcional-2fd/resultados.txt).

En el árbol de pruebas con el diff indicado arriba se ejecutó `cargo test --offline --locked --manifest-path backend/Cargo.toml --lib modules::evaluacion::trabajos::pruebas`: 5/5 pruebas unitarias. Cubren dos reintentos a 15/30 s, no reabrir una ejecución incierta, ausencia de copia profunda, barrera/antigüedad y los bordes 480 s del ciclo inicial y 240 s del reactivado. El resumen detallado está en [unidad-trabajos.txt](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-revalidacion-funcional-2fd/unidad-trabajos.txt). La suite de la revisión limpia `2fd` no incluye los dos últimos tests de borde; el hash de diff hace explícita la ampliación ensayada.

La cobertura ejercitada incluye migración/orden de llegadas, reenvío y reinicio, reintento con nueva toma, pérdida de renovación sin repetición incierta, barrera ante final sin borrador, recuperación tardía, recuperación E22, E12 A/B con doble, esquema congelado, revisión y publicación, exclusión de encuestas y visibilidad por propietario. Esta ejecución aporta corroboración a las tareas I6; el cierre de cada tarea se decide por su criterio y sus dependencias en `tasks.md`.

## Incidencia y reanudación

El primer intento del mismo comando, dentro del sandbox, esperaba ejecutar los servidores locales de prueba y falló en ocho pruebas de `agente_evaluador` con `Operation not permitted` al enlazar loopback. No alcanzó las aserciones de esas pruebas. Se reanudó con ejecución local autorizada y el lote completo pasó, sin modificar la base original. La autorización de loopback es necesaria para repetir estos tests de integración.

Al archivar el resultado unitario, se invocó una vez desde el directorio de evidencias usando una ruta relativa incorrecta (`backend/Cargo.toml`); Cargo devolvió 101 porque ese manifiesto no existe relativo a dicho directorio. Se repitió desde la raíz del repositorio y pasó 5/5.

## Archivos

- [Resumen saneado](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-revalidacion-funcional-2fd/resultados.txt)
- [Resultados unitarios](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-revalidacion-funcional-2fd/unidad-trabajos.txt)
- [Huellas](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-revalidacion-funcional-2fd/SHA256SUMS)
