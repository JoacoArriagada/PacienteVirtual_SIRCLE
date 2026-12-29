# I5 · Coordinación FIFO T076

## Alcance

El `Planificador` conserva tres colas FIFO y un cupo activo global con dos pendientes totales. La selección inspecciona la primera entrada de cada canal operativo y concede el permiso con la secuencia elegible menor. Se instrumentaron eventos fuera del mutex para admisión/rechazo, cancelación, salto por canal indisponible, plazo vencido, asignación y liberación del permiso.

## Resultado

En el candidato `3a48c5d81d4e973fcb8419b1aea64a5ddd2b539b` pasaron 29 pruebas unitarias y 9 pruebas de planificación. El test nuevo recoge con un observador rechazo por intento ocupado, canal caído, selección de otro canal, expiración mientras hay un activo y las dos liberaciones. El log y los oráculos están en [resultados](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261219-3a48c5d8-T076/pruebas/resultados.json). C permaneció sellado; no se usó motor real.
