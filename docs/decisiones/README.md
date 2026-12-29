# Decisiones de arquitectura

| Decisión | Motivación y consecuencia observable | Comprobación |
|---|---|---|
| Conservar el historial SQLite publicado | Las ramas asignaron pasos distintos a la misma posición. La actualización de develop usa una ruta incremental y verifica la compatibilidad del esquema. | Instalación nueva, actualización de base anterior, rechazo de linaje incompatible y segundo arranque. |
| Resolver preguntas cubiertas con hechos versionados | La ruta rápida devuelve el hecho aprobado sin abrir una ejecución de inferencia. Una interpretación ambigua requiere aclaración. | Preguntas conocidas, variantes ambiguas, cambios de catálogo y acuse recuperable. |
| Seleccionar antecedentes para la ruta contextual | La entrada acotada reduce información innecesaria y preserva el ámbito de la actividad. | Límite de presupuesto, hechos distantes pertinentes y aislamiento de voces. |
| Coordinar despacho con permiso compartido | Entrevistas y evaluaciones comparten el modelo. Una ejecución incierta retiene su barrera hasta acreditar el término. | Saturación, pérdida de guardas, reinicio y conciliación. |
| Evaluar después de confirmar la entrega | El estudiante recibe un acuse durable mientras el evaluador trabaja sobre un corte versionado. | Caída del motor, revisión visible al docente y conservación de un único resultado. |
| Separar ensayo, actividad formal y publicación | La simulación incorpora datos de prueba. El docente aprueba el material formal y decide qué resultado publica. | Asignaciones, autorización y visibilidad de cada versión. |
| Proteger el perfil de recursos | El perfil base reserva 6 GiB a servicios y exige margen del anfitrión para inferencia. La calibración acota la admisión. | Configuración efectiva, motivo de protección y comprobación en un anfitrión compatible. |
| Conservar el catálogo en una única ruta | El repositorio mantiene MedSP1000 íntegro y el contenedor importa solo los documentos de los escenarios admitidos. | Rutas y huellas de importación, catálogo intacto y clon limpio. |

Las [pruebas](../pruebas.md) vinculan estas decisiones con los comandos de verificación. Los [diagramas y secuencias](../arquitectura.md) localizan las fronteras de ejecución.
