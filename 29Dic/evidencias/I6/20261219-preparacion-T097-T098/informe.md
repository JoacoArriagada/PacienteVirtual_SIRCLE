# I6 · Controles preparatorios T097–T098

## Resultados dirigidos

En el candidato `b3f42dc63d092849a8ff8aa6a7f81025b0b5b059`, con dobles y SQLite temporal, pasaron cuatro controles: caso sin criterios aplicables, error permanente sin reintento, demora con evaluación aún ocupada y salida tardía inválida conciliada a revisión manual. Ninguno requiere Qwen real ni datos clínicos.

Los controles comprueban que una ausencia de criterios no genera juicio parcial por IA, que el error permanente no inicia un bucle de llamadas y que la demora de 240 s no cancela ni duplica una operación activa. Una respuesta tardía solo se guarda si es válida; si no lo es, queda sin borrador y pasa a revisión manual. Los comandos y logs están en [resultados](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261219-preparacion-T097-T098/pruebas/resultados.json).

## Estado de cierre

Esto es preparación ejecutable, no cierre de T097 ni T098. La serie M y el oráculo acordado de T090 todavía no están fijados; T094–T096 y T097 siguen sin sus controles de dependencia y expediente de campaña. Por tanto no se marcaron tareas.
