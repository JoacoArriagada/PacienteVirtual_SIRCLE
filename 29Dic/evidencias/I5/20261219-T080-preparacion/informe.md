# T080 · Preparación de permiso y proyección

## Cambio verificado

El backend registra `proyeccion_contextual` solo si el observador está activo. La traza contiene el ID opaco de ejecución y conteos de candidatos y antecedentes, sin pregunta, historia, cookie, token ni contenido clínico. El test con doble comprueba cero proyecciones sin permiso, una tras permiso auténtico, sin duplicar por reenvío; el caso incierto conserva la barrera y no confirma.

## Secuencia de Evaluador

El código de evaluación concede el permiso exclusivo, intenta la toma condicional y registra la ejecución vinculada antes de construir contexto. Esa secuencia coincide con `contracts/planificacion.md` §5 y `data-model.md` §35 y límites transaccionales §3. Se mantiene porque no permite contexto ni IPC antes del permiso y la toma durable.

## Discrepancia y estado

`tasks.md` T080 dice «Para Evaluador adquirir después la toma condicional», frase que invierte el orden indicado por el contrato y el modelo. No se cambió el orden del código ni se reinterpretó la fila como satisfecha. T080 permanece abierta; reanudar su cierre cuando Joaquín resuelva la frase de T080 frente a `contracts/planificacion.md` §5. Después, ejecutar cualquier control adicional de toma perdida o revisión invalidada que corresponda a la interpretación aprobada. Las pruebas dirigidas y su huella están en [resultados](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261219-T080-preparacion/pruebas/resultados.json).
