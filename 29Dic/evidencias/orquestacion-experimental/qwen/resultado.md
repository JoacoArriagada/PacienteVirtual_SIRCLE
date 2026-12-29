# Ensayo contextual real LR

El producto `e1a233bddfdba77163c3f9fc501b329845bdeb68` atendió «¿Cuándo empezaste a notar que te faltaba el aire?» por el planificador con un descriptor restringido y una sesión ficticia. La [respuesta](../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/qwen/contextual-result.txt), la [traza saneada](../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/qwen/contextual-traza-saneada.json) y el [control de persistencia posterior](../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/qwen/contextual-persistencia-saneada.json) conservan la correlación. Los artefactos completos y la sesión se custodian en el directorio privado de la prueba.

El antecedente entró por el servicio como pregunta rápida y se confirmó en revisión 2. El [exportador](../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/qwen/vector-export.txt) recuperó el turno de inicio de disnea, con cota de entrada 950, reserva 72 y resguardo 1 en ventana 2.048. La huella de `Pregunta` fue `6dc0894b211e8c7a0aa5f2e4ae10cefa42610e2cceb1c95ff5ec75bdd86793b9`. El intento se clasificó como contextual sin regla. La muestra aporta evidencia del antecedente enviado y del camino real de inferencia. CA-03 exige comprobar antecedentes indispensables en los escenarios contractuales de memoria.

Después de [recuperar margen de memoria y ligar el backend a la generación vigente](memoria.md), el servicio informó `ensayo_restringido`. El cliente recibió HTTP 201 a los 14,680214 s y el turno en revisión 3 conservó «hace dos días». Qwen seleccionó el hecho `lr-inicio` y la aplicación emitió el texto aprobado. La consulta posterior devolvió dos turnos y el mismo turno confirmado vinculado a la operación. La traza docente recuperó la invocación y el runner registró cero recortes en la secuencia.

| Medición | Resultado |
|---|---:|
| Entrada, prefijo reutilizado y salida | 231, 0 y 11 tokens |
| Latencia HTTP | 14,680214 s |
| Tiempo del motor | 14,508459 s |
| Carga en esa llamada | 6,824301 s |
| Prefill | 6,512289 s |
| Generación | 1,164155 s |

El [runner de carga](../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/qwen/contextual-runner-delta.txt) usó `--context-shift --keep 4`. El chat real inició otro proceso sin esos argumentos y con ventana igual. Después de la respuesta el servicio registró `cuota_inferencia`. La confirmación acredita integración bajo descriptor restringido. La estabilidad de residencia y el p95 por perfil requieren sus controles propios, y la habilitación ordinaria sigue condicionada a la calibración de ambas bandas de entrevista y de la evaluación.

En la [lectura anterior al envío](../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/qwen/cgroup-before-contextual.txt) se registraron 4.352.417.792 B. La [lectura de reposo posterior](../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/qwen/cgroup-after-contextual.txt), cerca de 109 s después del fin, alcanzó 5.901.328.384 B de 5.905.580.032 B disponibles en el cgroup. La memoria anónima pasó de 3.578.146.816 a 3.715.629.056 B y la de archivos de 761.622.528 a 2.169.679.872 B. Estas lecturas no identifican el pico dentro de la ventana. El aumento de memoria de archivos y la próxima revisión de los argumentos de carga constituyen hipótesis medibles para corregir la residencia posterior al chat.

## Réplica sobre la copia de revisión 2

La réplica usó otro proyecto Compose y otro volumen SQLite, inicializado desde la copia consistente anterior al primer despacho. Conservó hecho, antecedente, pregunta, modelo, ventana, CPU y guardas. Reutilizó secuencialmente el volumen de pesos ya verificado. El [cambio local de preparación](../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/qwen/replica/preparer-diff.patch) añadió `shift:false` y `truncate:false` a la carga vacía para igualar el modo del chat. El log acredita un solo arranque y un chat real en la réplica. Se conservó un rechazo HTTP 422 por clave inválida previo a la reserva, sin efecto de turno ni llamada al motor. La corrida válida utilizó una clave nueva y guardas vigentes.

| Medición | Réplica con preparador alineado |
|---|---:|
| Acuse | HTTP 201 en 8,739339 s |
| Entrada, prefijo y salida | 231, 0 y 11 tokens |
| Motor, carga, prefill y generación | 8,665067 s, 0,001691 s, 7,480813 s y 1,178326 s |
| RAM del cgroup previa | 3.882 MB aproximadamente en dos lecturas |
| RAM del cgroup posterior | 4.010.872.832 B |
| Resultado | Hecho `lr-inicio` y texto autorizado idéntico |
| Persistencia | ID de turno y operación iguales entre acuse propio, GET posterior y traza docente |
| OOM, swap y eventos de límite | Cero en las capturas de la réplica |

El cambio de preparación evitó en este control la recarga observada en el primero. La réplica conserva el carácter de ejecución funcional bajo descriptor restringido. Su preparación y caché difieren de las de la primera serie. Se requiere alternancia controlada para cuantificar el efecto sobre recursos y latencia, y calibración por banda y clase para habilitar el tráfico ordinario. [Resultado](../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/qwen/replica/replica-vector-result.txt) · [Traza](../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/qwen/replica/replica-traza-saneada.json) · [Persistencia](../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/qwen/replica/replica-persistencia-saneada.json) · [Runner](../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/qwen/replica/replica-runner-delta.txt) · [Cgroup posterior](../../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/qwen/replica/replica-cgroup-after-vector.txt).
