# Arranque y operación local

En Windows, clona en una ruta corta o usa `git clone -c core.longpaths=true <URL>`. Los nombres de los documentos de MedSP1000 se conservan íntegros.

## Aplicación con Docker Compose

Necesitas un motor Docker para contenedores Linux y el complemento Compose. La primera construcción descarga las imágenes y dependencias. Ollama puede descargar `qwen3.5:4b` cuando pasan las comprobaciones del perfil de inferencia.

La imagen de inferencia incorpora el binario y las bibliotecas para CPU de la distribución oficial de Ollama para Linux, con la versión y las huellas declaradas en el Dockerfile. [Artefactos de Ollama v0.40.5](https://github.com/ollama/ollama/releases/tag/v0.40.5)

Ejecuta los siguientes comandos desde la raíz del repositorio.

```sh
docker compose up --build -d
docker compose ps -a
docker compose logs sqlite-init inferencia
```

`sqlite-init` termina con código cero después de migrar SQLite e importar las 14 fuentes. Abre `http://127.0.0.1:8080` con la identidad ficticia `estudiante-lr`. Consulta `http://127.0.0.1:8080/api/estado`. `base.disponible` indica que la práctica puede abrirse. Para solicitudes que requieren Qwen, verifica también `modelo.disponible` y `despacho.disponible`.

Si la preparación de Ollama queda protegida, consulta `despacho.motivo` y `docker compose logs inferencia`. Las acciones independientes del modelo siguen disponibles con la base lista. `docker compose stop` detiene la aplicación y conserva los volúmenes `sircle-datos` y `sircle-pesos`.

Compose activa el catálogo versionado para las nuevas prácticas de ensayo compatibles. Puedes seleccionar el recorrido legado con SIRCLE_CATALOGO_ENSAYO=0. Los intentos previos conservan el catálogo que tenían fijado.

## Perfil con inferencia

El perfil de referencia reserva 6 GiB para servicios y exige 2 GiB de margen. Comprueba la memoria disponible desde el motor Docker y conserva espacio para la descarga y la reserva del volumen de pesos. Configura `SIRCLE_SENSOR_TEMPERATURA` y `SIRCLE_SENSOR_ALIMENTACION` con archivos de sensores verificables del anfitrión Linux. En batería configura además `SIRCLE_SENSOR_BATERIA` y la alimentación correspondiente. Para habilitar el despacho, proporciona un archivo de calibración vigente en `SIRCLE_ARCHIVO_CALIBRACION`, su SHA-256 en `SIRCLE_CALIBRACION_SHA256` y el identificador `SIRCLE_ENTORNO_CALIBRADO` que corresponde al archivo y al perfil.

```sh
docker compose --env-file perfiles/6g.env -f compose.yaml -f compose.sensores.yaml config --quiet
docker compose --env-file perfiles/6g.env -f compose.yaml -f compose.sensores.yaml up --build
```

Consulta el estado y los registros después de iniciar. Un código 503 con protección activa requiere resolver la causa antes de enviar trabajo nuevo. Un código 429 con el despacho activo indica que la operación excede la capacidad admisible.

## Demo estática y desarrollo del frontend

Con Node.js 24, ejecuta estos comandos desde `frontend/`.

```sh
npm ci
npm run dev:ejemplo
```

La demo abre en `http://127.0.0.1:4173/simulacion` y usa datos de demostración locales. La hoja compartida se sirve en `/app/semana5.css`. Los iconos e imágenes se sirven en `/recursos/semana5/`.

Para trabajar con el backend nativo, prepara y sirve SQLite desde `backend/` con Rust instalado. Configura `OLLAMA_URL` si Ollama usa otro endpoint local.

```sh
cargo run --locked --bin sircle -- preparar --db target/demo.sqlite --fuentes ../dataset --rubrica-ensayo
cargo run --locked --bin sircle -- servir --db target/demo.sqlite
```

En otra terminal, ejecuta `npm ci` y `npm run dev:integrado` desde `frontend/`. Este servidor abre en `http://127.0.0.1:8080` y reenvía la API al backend local en el puerto 8081.

## Actividad formal de LR

1. Obtén el borrador con `docker compose exec -T backend sircle material-formal --db /var/lib/sircle/sircle.sqlite`.
2. Guarda el objeto `actividad` en `privado/actividad-formal.local.json` y la rúbrica en `privado/rubricas/`, con el nombre de archivo que indica la actividad. El espacio `privado/` se usa para el material de aprobación local.
3. Después de revisar ficha, instrumento y rúbrica, copia los archivos al contenedor y ejecuta `huellas-formales` para obtener sus huellas definitivas. Registra la aprobación docente en `clinica.aprobacion`, `instrumento.aprobacion` y `aprobacion` de la rúbrica. Cada constancia incluye `tipo` con valor `formal`, `docente_id`, `fecha` en UTC, `motivo`, `codigo`, `version` y `sha256`.
4. Copia de nuevo los archivos con las constancias y ejecuta `preparar` para validar y cargar la actividad.

```sh
docker compose exec -T backend mkdir -p /tmp/aprobacion-lr/rubricas
docker compose cp privado/actividad-formal.local.json backend:/tmp/aprobacion-lr/
docker compose cp privado/rubricas/. backend:/tmp/aprobacion-lr/rubricas/
docker compose exec -T backend sircle huellas-formales --archivo /tmp/aprobacion-lr/actividad-formal.local.json
docker compose exec -T backend sircle preparar --db /var/lib/sircle/sircle.sqlite --fuentes /datos --actividad-formal /tmp/aprobacion-lr/actividad-formal.local.json
```

El preparador fija las versiones aprobadas para los intentos nuevos. Los intentos previos conservan las versiones con las que se abrieron.
