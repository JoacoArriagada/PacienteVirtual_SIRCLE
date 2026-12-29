# T080 · Permiso, toma y proyección contextual

## Secuencia implementada

Se aclaró la fila T080 para alinearla con el contrato y el modelo: el permiso global precede a la toma condicional del Evaluador; ambos quedan vinculados al `Ejecucion.id` en una transacción durable antes de construir contexto. El código sólo proyecta después del permiso. Para entrevista vuelve a validar sesión, intento, versión, revisión y toma antes de proyectar; vuelve a validar mandato y toma y persiste la barrera antes de autorizar IPC.

La traza `proyeccion_contextual` registra sólo ID opaco y conteos. No incluye preguntas, historial, sesión, clave ni contenido clínico. El control con doble comprobó cero proyecciones sin permiso, una proyección tras permiso auténtico y ninguna repetición con reenvíos.

## Controles

Pasaron cinco controles dirigidos: cancelación por revalidación fallida antes del POST, rechazo de IPC sin permiso auténtico, rechazo de revisión obsoleta sin segundo envío, proyección contextual única tras permiso y retención de barrera tras perder la toma. Los comandos, oráculos y logs están en [resultados](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261219-T080/pruebas/resultados.json); [SHA256SUMS](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261219-T080/SHA256SUMS) cubre los artefactos.

La evidencia usa dobles y SQLite temporal. No se habilitó tráfico real ni se acredita coste, calibración o despacho con Qwen; esas puertas siguen en T087/T121.
