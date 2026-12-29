# I5 · Admisión, cotas y recuperación T077

## Alcance

La admisión de una entrevista ahora proyecta el tiempo restante del activo y sus precedentes y evalúa los dos órdenes posibles frente a una evaluación urgente. Conserva la entrada si el Evaluador puede ejecutarse primero y ambos plazos siguen siendo viables; rechaza cuando ninguno de los órdenes permite cumplirlos.

La prueba de elegibilidad de un control acotado no crea permiso ni encola trabajo. La cota conservadora sigue usando la mayor medición entre bandas de entrevista, carga fría/residente e incertidumbre. Si el activo excede esa cota, el planificador protege el servicio, retiene el permiso y no modifica la calibración en caliente.

En la ruta HTTP normal, el rechazo probado sin envío admite una acción expresa con la misma clave dentro de los 40 s iniciales. Después del límite, el estado propio presenta un identificador de recuperación asociado a la ejecución cerrada. La siguiente toma exige `X-Recuperar-Toma`, conserva la primera llegada y recibe como máximo 40 s operativos; el identificador se consume una vez.

## Resultado

En el candidato `1d3b1fdeb15ce13207cd9a448c5b957dfd121eab` pasaron 12 pruebas unitarias dirigidas, 10/10 pruebas de planificación y 5/5 pruebas de reenvío/recuperación. Los logs brutos, comandos y oráculos están en [resultados](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261219-1d3b1fde-T077/pruebas/resultados.json). El doble fue local; no se ejecutó Qwen real ni se usaron datos clínicos. El corpus C permaneció sellado.
