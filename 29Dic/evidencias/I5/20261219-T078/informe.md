# I5 · Llegada, plazo y salida viable T078

## Alcance

La cola durable ordena los trabajos legados por el orden histórico estable de fecha e identificador, y las recepciones nuevas por primera llegada observada y secuencia. El test de migración conserva una fecha antigua como aproximación no verificada; el recorrido de recuperación comprueba que el vencimiento original no se reinicia, se registra el aviso de tardanza y una evaluación válida puede terminar después del objetivo.

El planificador compara la holgura con el coste completo de la evaluación. Si el despacho ya no puede concluir dentro del plazo, emite `evaluacion_plazo_inviable` con coste, holgura y `sin_preempcion=true`. El activo admitido conserva su permiso hasta el fin acreditado; la evaluación durable continúa después y conserva su resultado tardío. El coste de evaluación debe quedar estrictamente por debajo de 240 s: 239999 ms es admisible y 240000 ms bloquea el perfil.

Los controles de planificación cubren el orden invertido de SQL, empate, evaluación antes o después de entrevista, alternancia tras incumplimiento, espera inviable y preservación de FIFO. La prueba de llegada repite reenvío y reinicio; la prueba de entrega antigua mantiene explícitamente `llegada_verificada=0`.

## Resultado

En `1972f5901965908d2d7e22ce0ecc5776b9825b15` compiló el binario ordinario, pasaron 13/13 pruebas unitarias del planificador, 10/10 pruebas de planificación y los cuatro controles focales de migración, orden/aviso tardío, primera llegada y recuperación. Los comandos, oráculos y logs brutos están en [resultados](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261219-T078/pruebas/resultados.json). Se usaron dobles, reloj monotónico y SQLite temporal; no se ejecutó Qwen real ni se modificó el corpus C.

## Alcance diferido

La migración reversible con comparación integral de copias se documenta y cierra en T094. La visibilidad física del borrador, el coste real de servicio y las mediciones comparativas se reservan para la aceptación correspondiente; este expediente acredita la lógica funcional con dobles.
