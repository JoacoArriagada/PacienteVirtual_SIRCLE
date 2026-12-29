# Arquitectura

![Flujo entre navegador, Nginx, API, persistencia, planificador, trabajadores y Ollama](imagenes/arquitectura.svg)

El navegador envía solicitudes a Nginx por el puerto local 8080. Nginx sirve el frontend y reenvía la API a Axum en el puerto interno 8081. El inicializador importa las fuentes y prepara el volumen de SQLite antes de que la API acepte solicitudes. El backend administra las sesiones, las asignaciones y la persistencia. El motor de inferencia permanece en la red interna del proyecto.

| Límite | Responsabilidad |
|---|---|
| Navegador y API | La API verifica la sesión, el rol y el alcance de la operación. El frontend presenta el resultado y recupera operaciones pendientes. |
| Backend y SQLite | Las escrituras preservan la revisión del intento y su acuse. El inicializador aplica el historial de migraciones de esta rama. |
| Planificador y trabajadores | La concesión de permiso y la autorización de envío se controlan por separado. El supervisor verifica identidad, generación y correlación de mensajes. |
| Trabajador y Ollama | El modelo recibe la entrada autorizada dentro de un presupuesto. El backend comprueba el estado de la ejecución y valida el resultado antes de guardarlo. |

## Pregunta rápida

1. La API autentica la sesión y recupera la actividad, el caso y la versión fijados al inicio del intento.
2. El catálogo decide si una intención tiene una respuesta inequívoca vinculada a hechos autorizados.
3. El backend confirma el turno y el acuse en SQLite. El navegador puede recuperar el efecto de la operación tras recargar.
4. Si faltan referencias que distingan una interpretación válida, el sistema pide aclaración.

## Pregunta contextual

1. Se recuperan los antecedentes pertinentes y se verifica el presupuesto de entrada y salida.
2. El planificador evalúa la disponibilidad, la protección y el plazo de la operación.
3. El supervisor envía la petición al trabajador autorizado. La resolución conserva la correlación con intento, generación y toma.
4. Un tiempo de espera o pérdida del canal deja la ejecución incierta hasta comprobar su término o aplicar el procedimiento de conciliación.

## Entrega y evaluación

1. El estudiante confirma la entrega. SQLite conserva la instantánea, el acuse y un trabajo pendiente.
2. El evaluador recibe los datos autorizados de esa entrega y su rúbrica. La cola usa la misma autoridad de despacho que la entrevista contextual.
3. El backend verifica citas, criterios y consistencia antes de guardar un borrador. El docente asignado puede consultar las versiones, rectificar con motivo y publicar.
4. El estudiante accede a la devolución publicada según el estado de su recorrido. Las encuestas se conservan aparte de la evidencia de calificación.

El [diagrama Mermaid editable](imagenes/arquitectura.mmd) permite actualizar la imagen junto con el código. Las razones de estas fronteras quedan en el [registro de decisiones](decisiones/README.md).
