# Lectura autenticada con cien sesiones · ensayo focal B

La revisión `2f99fa77ead4f5a020c77625ad71885f1960c1ec` atendió dos ráfagas de cien lecturas simultáneas de intentos propios. Se usó un backend Debug en el anfitrión Linux, SQLite temporal, una sesión por titular ficticio y despacho de IA bloqueado. La medición empezó después del alta de las cien sesiones. [Manifiesto](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261218-b-lectura/manifiesto.json)

| Ráfaga | Lecturas propias | p95 | Referencia histórica M01 | Diferencia |
|---|---:|---:|---:|---:|
| 1 | 100/100 | 467 ms | 438 ms | +29 ms |
| 2 | 100/100 | 437 ms | 384 ms | +53 ms |

Se denegaron 100 accesos ajenos y hubo cero cruces. La consulta SQLite de solo lectura al finalizar devolvió cero ejecuciones, turnos, entregas y evaluaciones. La telemetría de la corrida tampoco registró intervalos de inferencia ni errores de SQLite ocupada. [Muestras anonimizadas](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261218-b-lectura/datos/lecturas.csv) · [Resultados](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261218-b-lectura/pruebas/resultados.json)

El ensayo alcanzó el umbral de SC-14 en este anfitrión. La aceptación sigue abierta porque falta el conjunto de réplicas con las condiciones del protocolo en ambos brazos. Las diferencias históricas son descriptivas. Las ráfagas R con inferencia, el piloto mixto y la capacidad por agente siguen pendientes. [Inventario de custodia](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261218-b-lectura/archivos.csv) · [Huellas](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261218-b-lectura/SHA256SUMS)
