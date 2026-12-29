# Paciente Virtual SIRCLE

![Estudiante utiliza una entrevista con una paciente virtual en el aula de simulación](docs/imagenes/paciente-virtual-sircle.webp)

Paciente Virtual SIRCLE es un entorno de simulación clínica para practicar entrevistas, registrar hallazgos y justificar decisiones con evidencias. Los agentes representan a pacientes y acompañantes dentro de escenarios definidos. El equipo docente puede revisar las entregas, contrastar el razonamiento con una rúbrica y publicar una devolución. Las actividades de ensayo usan identidades y datos ficticios.

## Primer arranque

Desde la raíz del repositorio, con Docker y Compose disponibles, ejecuta:

```sh
docker compose up --build
```

Abre [la aplicación local](http://127.0.0.1:8080) y selecciona el rol de estudiante para entrar a la práctica de LR. Las identidades de ensayo son `estudiante-lr` y `docente-demo`. La primera construcción descarga las imágenes base y sus dependencias. En un entorno autorizado, la preparación de Ollama puede descargar también los pesos de Qwen.

Consulta [el estado del servicio](http://127.0.0.1:8080/api/estado). `base.disponible` indica que SQLite está lista. `modelo.disponible` indica que Ollama verificó el modelo. `despacho.disponible` indica que el sistema puede admitir trabajo que necesita inferencia. El arranque base permite las acciones compatibles con el estado de protección. Para habilitar inferencia real, prepara los sensores y la calibración descritos en la [guía de arranque](docs/arranque.md).

`docker compose stop` detiene los servicios conservando los datos y pesos en volúmenes. Si ya tienes una instalación o usaste el prototipo con el mismo nombre de proyecto, revisa el [procedimiento de actualización y respaldo](docs/operacion.md) antes de conectar los volúmenes existentes.

## Cómo funciona

La API intenta resolver las preguntas conocidas con hechos autorizados del caso. Las preguntas contextuales usan antecedentes seleccionados y pasan por un planificador con guardas de recursos. Los trabajadores se comunican con Ollama, que ejecuta localmente **Qwen 3.5 de 4.000 millones de parámetros** (`qwen3.5:4b`). Las entregas se confirman en SQLite y la evaluación se procesa después. El docente revisa el borrador y decide qué devolución se publica.

| Componente | Tecnología y función |
|---|---|
| Interfaz | HTML, CSS y TypeScript. Node.js construye los archivos estáticos y Nginx los sirve y reenvía la API. |
| Backend | Rust, Axum y Tokio para la API, las tareas y el supervisor. Serde define los datos intercambiados. |
| Persistencia | SQLite mediante rusqlite conserva intentos, evidencias, versiones y trabajos. |
| Inferencia | Ollama sirve Qwen localmente. El backend verifica el modelo y controla el despacho. |
| Arranque | Docker Compose coordina la preparación de SQLite, el backend, el frontend y la inferencia. |

![Arquitectura de SIRCLE con navegador, frontend, backend, SQLite y Ollama](docs/imagenes/arquitectura.svg)

## Documentación

- [Guía de arranque y diagnóstico](docs/arranque.md)
- [Recorrido de estudiante y docente](docs/recorrido.md)
- [Arquitectura y flujos de datos](docs/arquitectura.md)
- [Agentes y ocho capas](docs/agentes.md)
- [Dataset, adaptaciones y versiones de datos](docs/datos.md)
- [Operación, actualización y restauración](docs/operacion.md)
- [Pruebas y criterios de aceptación](docs/pruebas.md)
- [Índice de documentación y decisiones](docs/README.md)
