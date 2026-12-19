# Reconciliación de T052 y puerta funcional T055

Revisión de código probada: `d0d3390ac35cbf61355de067ccc13dac88ff4a89`. Los controles funcionales se repitieron sobre SQLite temporal en 12 diálogos de LR, Nannu, Acompañante y Dan Sparks, con 30, 50 y 100 turnos. Se recuperaron 36/36 antecedentes autorizados. No hubo referencias ajenas ni sin fuente. El control también conserva tres referencias propias previas en orden, niega la proyección sin concesión y rechaza la revisión obsoleta.

La ejecución registró 12 pares L, 48 planes SQL, bytes serializados y de contexto vivo, candidatos, copias de identificadores, CPU de hilo y pasos de VM por consulta. Los planes usan índices esperados de intento, asignación, hechos y contexto. Los resultados de T047 muestran una fila con huella válida y una consulta primaria adicional. La recuperación selectiva requiere más tiempo que la ventana breve en esta prueba local. Se registra como coste medido del constructor, sin inferir una mejora de rendimiento.

Los tokens reales quedan sin dato porque no hubo motor autenticado. La cota de T049 se verifica sin generación. El recuento de tokens de una llamada y su coste con Qwen siguen en el hito opcional de aceptación con motor T122. Esta ausencia no afecta el cierre funcional de I3.

T055 queda validada como puerta funcional con versión SQLite 28 recuperable, controles L y de IPC, sin inferencias de prueba y con límite de motor explícito. El informe anterior de T055 conserva el estado histórico cuando T049 aún figuraba pendiente. La evidencia vigente de T049 está en [la reconciliación anterior](../20261219T012710Z-I3-reconciliacion/informe.md).

Pruebas reproducibles, datos, planes y resultados en este expediente. [Índice](../../README.md)
