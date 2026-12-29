# T079 · Coordinador Tokio integrado

## Implementación revisada

`Estado` comparte un único `Arc<Planificador>` entre sus clones. La admisión ordinaria de entrevista y evaluación consume `Planificador::solicitar`; el coordinador mantiene el mutex breve sobre las colas y el permiso, usa `oneshot` para entregar el resultado y despierta por `Notify` o temporizador. Los envíos de trazas se realizan fuera del mutex. Si el receptor se desconecta, la espera se retira; un permiso activo no se libera hasta `fin_acreditado` o conciliación.

## Evidencia

Pasaron las 13 pruebas unitarias del módulo, 10 pruebas de integración de planificación y 2 pruebas del estado de entrada. Cubren concurrencia entre clases, un único activo, límite de dos pendientes, FIFO y antigüedad, vencimiento, despertador por pausa, cancelación, retención de activo, límites de entrada y reserva de SQLite. Los comandos, oráculos, resultados e intento de filtro corregido constan en [resultados](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261219-T079/pruebas/resultados.json); [SHA256SUMS](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261219-T079/SHA256SUMS) conserva las huellas.

No se habilita inferencia real: calibración, autorización IPC y pruebas de motor mantienen sus puertas posteriores. El cierre se limita a T079, cuya dependencia T078 está cerrada.
