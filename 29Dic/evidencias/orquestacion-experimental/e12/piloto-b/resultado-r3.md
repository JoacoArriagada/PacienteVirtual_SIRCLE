# Evaluación experimental B mediante Qwen real

## Preparación y despacho

La segunda entrega se creó sobre otro intento ficticio y otro volumen SQLite con el producto experimental de imagen `sha256:8e43394b113592554c2819cbf3afb3ab360d73ce7e71f1a910e6cd20143a2462`. La revisión reproducible de la variante es `5bc942dba1dd14990b8e284c9499d542a152fadb`. Se rectificó la divergencia entre cuotas declaradas y efectivas. El Compose resolvió 5.632 MiB de inferencia, 256 de backend, 128 de frontend y 128 de inicializador, con límites de swap iguales a memoria. El inicializador en la base aislada habilitó la rúbrica E12 de huella `20ff3e9b8cf0afc3c3ef0d47b8766319eea392b98af4c889c56815d3c6b0728b`. La API normal creó turno, medición, ECG e hipótesis previos a la entrega.

El único POST se confirmó HTTP 201 a t0 = 17:35:18.275Z. Del respaldo SQLite consistente de esa entrega se exportó el vector exacto con cota 2.563. Se montó el descriptor de 6.144 MiB, ventana 4.096 y plazo 180 s sobre el backend, con salida reservada 1.400 y resguardo 1. El observador docente conservó el reloj original. La traza correlacionó la selección de la entrega, admisión, permiso global y toma de trabajo. El permiso se liberó después del fin acreditado. No hubo un segundo POST de entrega ni generación directa fuera del servicio.

## Generación y persistencia

| Medición | Observación |
|---|---:|
| Ventana real de la secuencia | 4.096 |
| Cota de entrada conservadora | 2.563 |
| Tokens de entrada del runner | 682 |
| Tokens de salida del runner | 524 |
| Tiempo de prefill | 39,07040 s |
| Tiempo de generación | 90,11613 s |
| Tiempo total del runner | 129,18653 s |
| Recorte informado | 0 |
| HTTP de Ollama al terminar | 200 |
| Fin correlacionado de la ejecución desde t0 | 135,688 s |
| Primera lista docente con estado manual | Cerca de 136 s |
| Primer borrador docente íntegro | Ausente hasta el límite de 240 s y en el corte posterior |

Las cifras del runner vienen del mismo POST físico. La respuesta no se archivó como traza de evaluación: el respaldo final devolvió `integrity_check=ok`, conservó una entrega y un trabajo, y mostró una ejecución resuelta con motivo `resultado_descartado`. El trabajo quedó pendiente manual bajo `revision_tecnica`. El respaldo contiene cero evaluaciones, revisiones y trazas de evaluación. El acuse IPC fue válido como trama de comunicación. La evidencia disponible no distingue si el descarte provino de la salida del trabajador, las citas, el cotejo o una validación posterior. El estado persistido preservó la entrega y cerró la ejecución sin duplicados ni barrera incierta. Los diez minutos de residencia y la estabilidad de un solo despacho no acreditan convivencia ni cupo.

El cgroup de inferencia registró 3.758.563.328 B antes del POST y 3.998.818.304 B después del horizonte de observación, con cuota de 5.905.580.032 B. En ambos cortes los contadores de OOM e intercambio fueron cero. La lectura posterior se hizo con la alimentación de red ya detectada y no se incorpora como punto comparable de una serie de batería. Los dos cortes tampoco identifican el máximo durante generación. [Estado de recursos al cierre](../../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/e12/piloto-b/pilot-b-r3-runtime-final.json).

El incumplimiento de visibilidad, persistencia del borrador y resultado esperado B se registra como FALLIDO en CA-12, CA-13 y CA-19 para este piloto. CA-11 quedó comprobado mediante la secuencia efectiva. El caso A sigue pendiente de despacho físico y la entrada y salida ordinarias requieren su calibración independiente.

[Acuse](../../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/e12/piloto-b/pilot-b-r3-ack.json) · [Cuotas verificadas](../../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/e12/piloto-b/pilot-b-r3-compose-preflight.json) · [Ventana y sensores](../../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/e12/piloto-b/pilot-b-r3-window-final.json) · [Descriptor saneado](../../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/e12/piloto-b/r3-descriptor-saneado.json) · [Runner](../../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/e12/piloto-b/r3-runner-delta.txt) · [Toma, IPC y liberación](../../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/e12/piloto-b/r3-toma-y-fin.txt) · [Observador](../../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/e12/piloto-b/r3-observador-resumen.json) · [SQLite](../../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/e12/piloto-b/r3-sqlite-resumen.json) · [Resultado saneado](../../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/e12/piloto-b/pilot-b-r3-result-sanitized.json).

## Diagnóstico de la frontera de citas

Una reconstrucción del encuadre explica la diferencia entre el acuse de preparación de 466 B y el fin de 498 B. En ambos sobres viaja el mismo objeto de correlación. El reto tiene 32 caracteres ASCII, y la trama JSON añade un LF. Las tres categorías conocidas de fin del trabajador producen 498 B para `cita_invalida`, 500 B para `salida_invalida` y 504 B para `motor_no_verificado`. La variante de éxito incluye solicitud y respuesta, de tamaño superior. La observación apunta a la frontera de resolución de citas y justifica probar un cambio focal de instrucciones junto con telemetría verificable. La respuesta original no se conservó. Falta distinguir si la cita se repitió, estaba fuera de lo permitido o su número no se resolvió. [Reconstrucción de tamaños](../../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/e12/piloto-b/r3-reconstruccion-encuadre.json).
