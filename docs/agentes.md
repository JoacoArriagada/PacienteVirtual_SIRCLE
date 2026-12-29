# Agentes y ocho capas

Cada intento queda vinculado a una actividad, una versión clínica y su propietario. El trabajador recibe solo el contexto autorizado para la tarea. El evaluador obtiene una instantánea de lo entregado y una rúbrica fijada. El supervisor y el código compartido implementan controles transversales. Las fichas siguientes vinculan cada responsabilidad con sus fuentes, implementación y pruebas.

| Capa | LR · P01 | Nannu · P02 | Dan Sparks · P03 | Evaluador |
| Rol, objetivo y modelo | [Ficha](../backend/src/agentes/lr/01_rol_objetivo_modelo/README.md) | [Ficha](../backend/src/agentes/nannu/01_rol_objetivo_modelo/README.md) | [Ficha](../backend/src/agentes/dan_sparks/01_rol_objetivo_modelo/README.md) | [Ficha](../backend/src/agentes/evaluador/01_rol_objetivo_modelo/README.md) |
| Fuentes, recuperación y memoria | [Ficha](../backend/src/agentes/lr/02_fuentes_recuperacion_memoria/README.md) | [Ficha](../backend/src/agentes/nannu/02_fuentes_recuperacion_memoria/README.md) | [Ficha](../backend/src/agentes/dan_sparks/02_fuentes_recuperacion_memoria/README.md) | [Ficha](../backend/src/agentes/evaluador/02_fuentes_recuperacion_memoria/README.md) |
| Herramientas y operaciones | [Ficha](../backend/src/agentes/lr/03_herramientas_mcp/README.md) | [Ficha](../backend/src/agentes/nannu/03_herramientas_mcp/README.md) | [Ficha](../backend/src/agentes/dan_sparks/03_herramientas_mcp/README.md) | [Ficha](../backend/src/agentes/evaluador/03_herramientas_mcp/README.md) |
| Identidad y acceso | [Ficha](../backend/src/agentes/lr/04_identidad_acceso/README.md) | [Ficha](../backend/src/agentes/nannu/04_identidad_acceso/README.md) | [Ficha](../backend/src/agentes/dan_sparks/04_identidad_acceso/README.md) | [Ficha](../backend/src/agentes/evaluador/04_identidad_acceso/README.md) |
| Controles de entrada, contexto y salida | [Ficha](../backend/src/agentes/lr/05_controles_entrada_contexto_salida/README.md) | [Ficha](../backend/src/agentes/nannu/05_controles_entrada_contexto_salida/README.md) | [Ficha](../backend/src/agentes/dan_sparks/05_controles_entrada_contexto_salida/README.md) | [Ficha](../backend/src/agentes/evaluador/05_controles_entrada_contexto_salida/README.md) |
| Caché y reuso | [Ficha](../backend/src/agentes/lr/06_cache/README.md) | [Ficha](../backend/src/agentes/nannu/06_cache/README.md) | [Ficha](../backend/src/agentes/dan_sparks/06_cache/README.md) | [Ficha](../backend/src/agentes/evaluador/06_cache/README.md) |
| Enrutamiento | [Ficha](../backend/src/agentes/lr/07_enrutamiento/README.md) | [Ficha](../backend/src/agentes/nannu/07_enrutamiento/README.md) | [Ficha](../backend/src/agentes/dan_sparks/07_enrutamiento/README.md) | [Ficha](../backend/src/agentes/evaluador/07_enrutamiento/README.md) |
| Observabilidad y regresión | [Ficha](../backend/src/agentes/lr/08_observabilidad_regresion/README.md) | [Ficha](../backend/src/agentes/nannu/08_observabilidad_regresion/README.md) | [Ficha](../backend/src/agentes/dan_sparks/08_observabilidad_regresion/README.md) | [Ficha](../backend/src/agentes/evaluador/08_observabilidad_regresion/README.md) |

- **LR** es el caso del recorrido integrado. La entrevista usa la voz de la paciente y la valoración exige confirmación de la operación.
- **Nannu** distingue las respuestas de la paciente y su acompañante. El control de integración usa las fuentes del escenario P02.
- **Dan Sparks** conserva su voz y separa sus antecedentes de los de pacientes abiertos previamente.
- **Evaluador** examina la evidencia entregada, aplica la rúbrica fijada y produce un borrador con referencias verificables. La decisión docente ocurre después.

La tercera capa conserva el nombre de carpeta histórico `herramientas_mcp`. Describe consultas y operaciones internas autorizadas. Docker levanta la API, el frontend, Ollama y el inicializador de SQLite.

La memoria confirmada pertenece al intento en SQLite. El reuso de resultados requiere identidad y versión compatibles. La residencia de pesos en Ollama reduce cargas repetidas y se administra por separado. Para verificar atribución de hablante, aislamiento y persistencia, ejecuta las [pruebas de agentes](pruebas.md).
