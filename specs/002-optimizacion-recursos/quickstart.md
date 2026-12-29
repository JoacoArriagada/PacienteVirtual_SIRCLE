# Guía de validación de M02

Para cerrar la entrega funcional, ejecuta las pruebas independientes y recorre la aplicación con doble autorizado, incluyendo restauración en copia, aislamiento, colas y protección. Verifica perfiles con `docker compose --env-file perfiles/12g.env config` y repite para las demás opciones. Este comando resuelve cuotas sin arrancar servicios. Los pasos de Qwen real corresponden a la aceptación técnica. Ejecuta el preflight de 6 GiB de servicios más 2 GiB de margen y el protocolo A/A y A/B solo al activar la campaña futura, con host apto y guardas vigentes.

Guía para la ejecución posterior. Los comandos de M01 existen en el repositorio. Los perfiles y el ejecutor comparativo marcados como propuestos se crearán durante la implementación. Plan no ejecuta las pruebas ni habilita actividades formales.

## Ejecutar y reanudar la entrega funcional

Desde la raíz del repositorio en `feature/prototipo`, consulta la cola e invoca directamente `$speckit-implement` para este módulo. El ciclo completo de Spec Kit se usa al regenerar la especificación o el plan.

```sh
python3 tools/flujo_m02.py estado
```

El estado muestra las tareas listas, las predecesoras abiertas, los bloqueos registrados y las cadenas de las seis puertas. Usa `--estado /ruta/privada/flujo-m02` **antes** del subcomando para compartir el mismo diario entre clones o sesiones. Sin esa opción se guarda bajo el directorio privado de Git. Conserva los expedientes por tarea como evidencia de cierre y las marcas de `tasks.md` como registro autorizado de avance.

Para un control reproducible, indica ID, nombre, oráculo, archivos externos que influyen en el resultado y comando. Tras cada ejecución inspecciona la salida y recalcula la cola. El diario registra SHA, criterio, dependencias, comando, salida, código de retorno, huellas e intentos anteriores. Solo se reutiliza un resultado aprobado de un árbol limpio con firma y artefacto intactos. Los controles que dependan de un servicio o un entorno cambiante deben registrar ese insumo con `--entrada` o ejecutarse con `--repetir`. Si el proceso se interrumpe, vuelve a invocar el control desde el mismo candidato y directorio de estado. Un control que dejó de ejecutarse sin resultado se repite después de liberar sus recursos. Usa comandos que puedan repetirse en bases temporales y destinos aislados.

```sh
python3 tools/flujo_m02.py control T071 --control holgura \
  --oraculo 'La espera vence al perder holgura y libera su cupo' --preparacion -- \
  cargo test --offline --locked --manifest-path backend/Cargo.toml --test planificacion
python3 tools/flujo_m02.py estado
```

`--preparacion` permite ejecutar controles aislados mientras el cierre depende de otra tarea. Guarda su alcance en el diario. Usa `bloquear Tnnn 'causa y condición para reanudar'` para registrar impedimentos persistentes. Al resolverlos, usa `reanudar Tnnn`, reintenta el control y recalcula la cola. Un fallo se registra para la tarea afectada y sus sucesoras. Continúa con el resto. Una salida de prueba satisfactoria aporta evidencia, y la marca solo se cambia al satisfacer todos los criterios y dependencias.

### Insumos humanos

Joaquín completa las siete valoraciones y el motivo para los 17 casos de `evidencias/I4/20261219-validacion-fuera-de-c/revision-ciega.csv`. Conserva los IDs y las columnas de entrada y salida tal como aparecen en la hoja ciega. Antes de consultar la correspondencia de brazos, valida y custodia sus bytes:

```sh
python3 tools/flujo_m02.py sellar-revision \
  specs/002-optimizacion-recursos/evidencias/I4/20261219-validacion-fuera-de-c/revision-ciega.csv
```

El comando compara los datos fijos con la revisión Git que congeló la hoja y guarda una instantánea por SHA-256 en el directorio privado. Conservar esa revisión Git al crear el clon. Luego cotejar pasajes, resolver discrepancias y vincular la huella de la hoja al dictamen de T068. T069 consume ese dictamen. Mientras llega la revisión se pueden cerrar T117, T118 y T137 si sus controles pasan, y preparar pruebas aisladas de I5.

En T145 reúne los resultados y desviaciones en el expediente funcional. Desde el clon limpio del candidato con sus predecesoras de T146 cerradas, crea un borrador con `python3 tools/flujo_m02.py preparar-dictamen`. Joaquín completa el responsable, decisión, ruta de evidencia y desviaciones, usando `ninguna` cuando corresponda. Registra el archivo con `python3 tools/flujo_m02.py registrar-dictamen /ruta/privada/dictamen.json`; el registro conserva la huella de la evidencia y el candidato. Esta validación comprueba la forma y la vinculación del dictamen. Joaquín aporta la decisión. Conservar su referencia al cerrar T146 en `tasks.md`.

### Clon reproducible

Identifica las rutas pertinentes con `git status --short`, revisa el diff y prepara únicamente esas rutas o fragmentos. Crea un commit local del candidato, sin incorporar entradas privadas ni trabajo ajeno. Si una prueba usa los oráculos locales, primero decide si forman parte de ese candidato y fija su contenido. Clona el commit en una ruta persistente e independiente que no contenga bases de trabajo.

```sh
CANDIDATO=$(git rev-parse HEAD)
git clone --no-local --no-checkout . /ruta/persistente/m02-candidato
git -C /ruta/persistente/m02-candidato checkout --detach "$CANDIDATO"
git -C /ruta/persistente/m02-candidato status --porcelain
```

En el clon, activa Node 24 mediante el gestor local y exporta `SIRCLE_CHROMIUM` con la ruta absoluta a un Chromium compatible con Playwright. Ejecuta `python3 tools/flujo_m02.py entorno` para comprobar las versiones de las herramientas y de navegador sin arrancar servicios. Guarda esa salida en el expediente. Instala dependencias con los lockfiles (`npm --prefix frontend ci --no-audit --no-fund`, Cargo con `--locked`). Si usas `--offline`, verifica previamente que la caché contiene las dependencias. Usa perfiles Compose, bases, puertos y destinos de prueba independientes del entorno de trabajo. En una pasada funcional bastan la configuración de Compose y las pruebas con dobles para las guardas, el arranque y la recuperación.

Para instalar el navegador correspondiente al lockfile en una caché que sobreviva a `npm ci`, usa una ruta privada persistente. Si reutilizas un navegador ya provisionado, basta con exportar su ruta absoluta y comprobarla.

```sh
# Con Node 24 activo y frontend/node_modules instalado.
M02_NAVEGADOR="$(git rev-parse --absolute-git-dir)/flujo-m02/navegador"
PLAYWRIGHT_BROWSERS_PATH="$M02_NAVEGADOR" \
  node frontend/node_modules/playwright-core/cli.js install chromium --only-shell
export SIRCLE_CHROMIUM="$(find "$M02_NAVEGADOR" -type f -name chrome-headless-shell -print -quit)"
python3 tools/flujo_m02.py entorno
```

### Controles funcionales de las tareas mixtas

Ejecuta desde el clon, con Node 24 y `SIRCLE_CHROMIUM` ya verificados. Mantén separados estos resultados de la campaña física.

| Tarea | Comandos y evidencia |
|---|---|
| T087 | `cargo test --offline --locked --manifest-path backend/Cargo.toml --features dobles-m02 --test planificacion --test mensajes --test trabajadores --test recuperacion_e22`. Vincula autorización, concurrencia, renovación y barrera a los cuatro pasos de la tarea. Completa cualquier frontera que falte con el fixture autorizado. |
| T114 | `cargo test --offline --locked --manifest-path backend/Cargo.toml --test preparacion --test recuperacion_e22 --test router` y `node --test pruebas/capacidad/preflight-6g.test.ts pruebas/capacidad/recursos.test.ts`. Ejecuta `docker compose --env-file perfiles/6g.env config` para la configuración y repite con los perfiles del criterio. Verifica el respaldo y restauración en copia, y documenta degradación y retorno con doble. |
| T120 | Desde el candidato fijado, `npm --prefix frontend run build`, luego `cargo test --offline --locked --manifest-path backend/Cargo.toml --features dobles-m02 --test navegador_m02 navegador_rapida_contextual_y_evaluacion_con_permisos_de_un_solo_uso -- --ignored`. La prueba lanza ambos guiones con bases independientes y `SIRCLE_MODO_IA=doble`. Conserva aparte la regresión histórica de T037. |
| T128 | `node --test pruebas/capacidad/perfiles.test.ts pruebas/capacidad/comparar.test.ts` y `cargo test --offline --locked --manifest-path backend/Cargo.toml --test autorizacion`. Ejecuta el perfil B de solo lectura contra el entorno aislado con identidades ficticias, verifica autorización, conciliación e inferencias cero. Los ensayos dirigidos aportan oráculos para la corrida funcional. |

## 1. Preparar el entorno

Aplicar el [control de versiones de Tasks](tasks.md#control-de-versiones-y-commits-locales-incrementales) y verificar la Constitución 2.3.0 en la copia de trabajo de Spec Kit. El selector `.specify/feature.json` es local. En una copia nueva usar `SPECIFY_FEATURE_DIRECTORY=specs/002-optimizacion-recursos` al comprobar los prerrequisitos de Spec Kit. Verificar la versión constitucional antes de trabajar, pues el SHA original de M01 contiene la 1.0.0. Usar un clon de ensayo limpio por versión y un proyecto Compose distinto por brazo. Un solo despliegue activo en el puerto 8080. Preparar Docker con Compose, CPU y RAM con margen, espacio para imágenes, pesos y dos copias de SQLite, acceso a registros públicos en primera carga o artefactos verificados. Para las pruebas independientes usar Rust compatible con edición 2024 e imagen 1.100, Node 24, npm, Chromium, curl, jq y sqlite3. Ejecutar desde la raíz. Conservar el directorio de evidencias privado.

```sh
umask 077
EVIDENCIA=$(mktemp -d)
git rev-parse HEAD
git status --short
docker version
docker compose version
docker info --format '{{.MemTotal}}'
grep -E 'MemTotal|MemAvailable|SwapFree' /proc/meminfo
docker compose config > "$EVIDENCIA/compose.yaml"
```

`$EVIDENCIA` es un espacio temporal privado. Antes de medir, asignar un ID de campaña, seleccionar las [filas EV](evidence-plan.md#matriz-de-evidencias) y preparar destinos persistentes para la referencia y el candidato. Congelar el [manifiesto](evidence-plan.md#archivo-y-trazabilidad) según el [protocolo comparativo](contracts/validacion.md) y comprobar [cuotas y guardas](contracts/recursos.md) antes de levantar carga. No usar bases de trabajo, actividades formales ni credenciales personales. Verificar que el nombre de proyecto elegido no contenga datos de otro ensayo.

### Comprobación previa del perfil de laboratorio de 6 GiB

Ejecutar desde el repositorio con el Docker local del equipo de ensayo. Seleccionar un clon limpio en disco persistente y un nombre Compose distinto para cada brazo. Declarar el régimen pausado previsto (`red` o `bateria`) y el mínimo de disco en MiB para imágenes, pesos, SQLite y respaldo. Ejecutar con la carga auxiliar ya presente para que quede reflejada en las lecturas del anfitrión. Con ese estado previo, pasar cero de RAM adicional y exigir 8 GiB disponibles. Si faltan consumos auxiliares, prepararlos antes de medir.

```sh
export SIRCLE_ALIMENTACION="$ENERGIA" SIRCLE_REGIMEN=pausado
node pruebas/capacidad/preflight-6g.ts "$CLON" "$PROYECTO" "$ENERGIA" 0 "$DISCO_MINIMO_MIB" > "$EVIDENCIA/preflight.json"
```

La comprobación resuelve el Compose externo, verifica cuotas declaradas, nombres de volúmenes, energía configurada y régimen pausado, consulta las capacidades de Docker y lee dos muestras del anfitrión con un segundo de separación. Si rechaza el perfil, conservar el JSON con la causa y aplazar esa medición. La preparación estática y las pruebas con entradas controladas pertenecen a T004. Para arrancar el ensayo, usar el mismo clon, nombre de proyecto y ajuste externo, conservando `SIRCLE_ALIMENTACION` y `SIRCLE_REGIMEN` del preflight. En batería, el sensor de carga debe superar 15 %. El perfil a 6 GiB requiere su propia calibración. El estado `previa_apta` permite continuar con la verificación efectiva requerida antes de medir en T005. Constatar cuotas de cgroup, `memory.swap.max=0`, intercambio observado, eventos OOM, digest, CPU, hilos, ventana y caché efectivos del motor. Las pruebas independientes de la sección 2 pueden continuar con un perfil experimental pendiente. Seguir el [contrato de recursos](contracts/recursos.md#protección-del-anfitrión). La comprobación es específica del laboratorio Linux con Docker local y sensores reconocibles. El script no arranca contenedores ni concede permisos al motor.

## 2. Pruebas independientes y de contrato

```sh
cargo build --manifest-path backend/Cargo.toml --locked
cargo test --manifest-path backend/Cargo.toml --locked
cargo test --manifest-path backend/Cargo.toml --locked --test valoracion toma_reenviada_conserva_un_registro
cargo test --manifest-path backend/Cargo.toml --locked --test turnos_reenvio --test entregas --test recuperacion_e22
npm --prefix frontend ci --no-audit --no-fund
npm --prefix frontend test
npm --prefix frontend run build
node --test pruebas/capacidad/perfiles.test.ts
```

Ejecutar `npm --prefix frontend run dev:ejemplo` por separado para el brazalete con datos JSON y teclado. En otra serie independiente, con motor local verificado si se necesita IA, usar estos comandos para comprobar la preparación y el servicio Axum.

```sh
backend/target/debug/sircle preparar --db "$EVIDENCIA/ensayo.sqlite" --fuentes datos --rubrica-ensayo
backend/target/debug/sircle servir --db "$EVIDENCIA/ensayo.sqlite"
```

Verificar 4, 4 y 6 fuentes por escenario y una sola lectura confirmada por reenvío HTTP. Detener la ejecución independiente antes de Compose. Separar dobles y pruebas ignoradas que necesitan infraestructura real. Revisar las [32 combinaciones](../001-simulacion-clinica/contracts/agentes.md), `backend/tests/agente_*.rs` y `backend/tests/fixtures/`. Las pruebas de permiso deben observar el número de POST y la secuencia de controles, incluso cuando falla el canal.

## 3. Levantar y comprobar Compose

En un clon limpio de M02 y con hardware apto, comprobar `docker compose up --build` en primer plano con el presupuesto seleccionado. Los valores predeterminados corresponden a 6 GiB. Verificar [guardas ordinarias](contracts/recursos.md#control-ordinario-y-observación-experimental) sin iniciar ningún ejecutor de pruebas. Comprobar margen y cuotas antes de la carga, base y motor por separado. Sin sensores obligatorios fiables exigir arranque degradado sin IA y causa visible. Para series identificadas usar en su lugar el siguiente ejemplo con proyecto nuevo.

```sh
export COMPOSE_PROJECT_NAME=sircle-m02-ensayo
docker compose up --build -d
docker compose ps -a
docker compose logs sqlite-init inferencia
docker compose ps -aq | xargs -r docker inspect --format '{{.Name}} {{.HostConfig.Memory}} {{.HostConfig.MemorySwap}} {{.State.OOMKilled}}'
curl -fsS http://127.0.0.1:8080/api/estado | jq .
```

En equipo apto esperar inicio completado. `sqlite-init` sale con cero, tres servicios quedan activos, solo frontend publica en loopback, base disponible y motor con el [digest fijado](contracts/ipc.md). Contrastar límites con cgroup, caché y secuencia efectiva en registros. Comprobar carga sin generación y [habilitación por etapas](contracts/clinica.md#habilitación-del-presupuesto) en B. No generar llamadas directas a Ollama para validar entrevistas. Usar la aplicación y comprobar permiso en la traza. Si falla la carga, verificar causa, reintentos acotados y recuperación de la misma práctica.

**Selección propuesta.** Antes de levantar otro ensayo comprobar, por ejemplo, `docker compose --env-file perfiles/12g.env config`. Para los ensayos de M02 usar `perfiles/6g.env` y el ajuste `pruebas/capacidad/compose-6g.yaml` en ambos brazos. Los perfiles superiores quedan disponibles para comprobación estática según [recursos](contracts/recursos.md#presupuestos). Verificar únicamente el presupuesto que se vaya a usar y registrar el motivo si resulta inviable. Para toda comparación de aceptación A/B de M02, limitar los servicios a 6 GiB y exigir 2 GiB de margen disponible en el anfitrión (8 GiB disponibles en total antes de cargar). El Compose de M01 requiere aplicar la misma configuración de laboratorio sin alterar su lógica.

Los perfiles fijan `SIRCLE_INFERENCIA_MIB`. Para 24 GiB, la cuota de inferencia sería `23552` MiB. `docker compose config` valida el reparto declarado. El arranque comprueba por separado la cuota efectiva, el intercambio y el margen antes de cargar el modelo. Una base lista permite usar la práctica en modo degradado.

Para el control ordinario, la API lee los seudoarchivos Linux locales y admite montajes de solo lectura de archivos concretos de los servicios. El destino del sensor de CPU es `/run/sircle/recursos/temperatura` y el de alimentación es `/run/sircle/recursos/alimentacion`. En régimen de batería, proporcionar también `/run/sircle/recursos/bateria` y configurar `SIRCLE_ALIMENTACION=bateria`. Los directorios internos de destino `frontend` e `inferencia` bajo `/run/sircle/recursos/` reciben `memory.current`, `memory.max`, `memory.events`, `memory.swap.current` y `memory.swap.max` del cgroup v2 del servicio correspondiente. La ruta y el cgroup exactos dependen del equipo y del proyecto Compose. Verificar origen, correspondencia y reinicio en el anfitrión antes de usar el perfil. Con sensores ausentes, la API conserva disponibles las operaciones seguras. `GET /api/estado` muestra por separado la base, el modelo y el despacho. El control de recursos y la calibración se comprueban en los componentes ordinarios. El observador experimental registra el contraste independiente.

En las sondas exploratorias de `pruebas/capacidad/`, `--modulo m02` usa el contrato de conciliación y registra ofertas e intercambios por separado. `preguntas_simultaneas.ts` distingue las ráfagas de `--usuarios 4` y `--usuarios 100`. `rr01_20.ts` ejecuta el escenario de actividad sostenida y `sesiones_abiertas.ts` la mezcla. Para las dos rondas autenticadas de B, usar `sesiones_abiertas.ts --modulo m02 --lectura-pura --usuarios 100`. Cada sonda requiere `--base` y `--salida` independientes. `--autorizar-reintento` permite como máximo un reenvío expreso por oferta cuando el servidor autoriza la acción, la causa se ha resuelto y existe una conciliación propia y válida. El modo predeterminado preserva el ejecutor histórico de M01.

`ejecutarExploracionX`, de `pruebas/capacidad/exploracion.ts`, coordina los cuatro escalones desde calendarios congelados. Para veinte activos exige ofertas de cada titular en los tres tramos de 300 s. Cada escalón abre una copia independiente. La fuente del ensayo verifica las guardas y concilia los efectos de cada serie antes de avanzar. Una intervención o un desenlace incierto deja registrados los escalones omitidos. Los ensayos del ejecutor con reloj y servidor controlados no acreditan capacidad física.

El complemento `compose.sensores.yaml` monta únicamente los archivos indicados, en solo lectura y con creación automática de orígenes desactivada. Para seleccionarlo, combinar `-f compose.yaml -f compose.sensores.yaml`. Fijar `SIRCLE_SENSOR_TEMPERATURA` y `SIRCLE_SENSOR_ALIMENTACION` según el anfitrión. Para batería se requiere `SIRCLE_SENSOR_BATERIA`. Frontend e inferencia exponen al backend únicamente los cinco contadores de memoria y swap de sus cgroups privados por rutas internas. El backend exige una instancia identificada y una lectura reciente para permitir inferencia. Volver a verificar los orígenes si se recrea un servicio.

En Linux con cgroup v2, arrancar primero `sqlite-init`, `backend` y `frontend` con el mismo proyecto y el presupuesto escogido. El inicializador verifica sus propios límites mientras está vivo. Luego arrancar solo `inferencia` con el complemento y `--no-deps`. En ese comando Compose requiere valores de los orígenes de cgroup por interpolación, aunque los monta solo en el backend. El proceso de preparación espera la comprobación del reparto antes de arrancar Ollama. Identificar los cgroups efectivos de frontend e inferencia de los contenedores en ejecución y actualizar los dos orígenes. Reconciliar el backend con el complemento y `--no-deps`, sin recrear esos dos contenedores. Si la espera se agotó, reiniciar la misma instancia de inferencia. Si se recrea, obtener su cgroup nuevo. La identidad interna de cada contenedor debe corresponder al cgroup montado y ningún puerto de comprobación se publica en el anfitrión.

Para el contraste de T049, usar `python3 pruebas/capacidad/verificar-tokenizador-qwen.py <manifiesto> <prefijo-gguf>`. El verificador examina el vocabulario y la plantilla del artefacto y deja la ventana efectiva en `null`. Verificar la identidad de Ollama, la plantilla del cargador y la ventana de cada clase antes de preparar el primer ensayo de T087.

El backend puede leer una calibración privada mediante `SIRCLE_CALIBRACION`, `SIRCLE_CALIBRACION_SHA256` y `SIRCLE_ENTORNO_CALIBRADO`. Con Compose, `SIRCLE_ARCHIVO_CALIBRACION` indica el origen del montaje de solo lectura. El expediente declara `digest`, `plantilla_gguf_sha256`, `entorno` (identificador, fuente de energía y régimen separados por `:`), `presupuesto_mib`, `vigente_hasta_ms`, `evidencia_sha256` y `control`. Para `control.modo=ensayo`, registrar `agente`, `intento_id`, `huella_contenido`, `ventana_efectiva`, `margen` y `plazo_ms` de un único vector en una base de ensayo. El modo `ordinario` exige `entrevista_corta`, `entrevista_completa` y `evaluacion`, cada una con ventana, margen, `frio_ms`, `residente_ms` e `incertidumbre_ms`. Usar la peor cota validada al admitir. La verificación exige guardas en vigor, generación del motor y huellas coincidentes. Las muestras simuladas sirven para verificar la lógica de la aplicación.

`SIRCLE_CATALOGO_ENSAYO=1` selecciona el subconjunto versionado para altas de ensayo compatibles. Para una revisión validada posterior, importar su definición y revisiones con `sircle cargar-catalogo-ensayo --db <base> --definicion <archivo> --revisiones <archivo>`, iniciar con su nombre de versión y volver a seleccionar la anterior para revertir solamente altas futuras.

Para conciliar una ejecución cuyo fin no se pudo comprobar, conservar la marca previa de preparación y registrar con `docker inspect` la parada del contenedor anterior antes de iniciar otra generación. Arrancar el backend conservando la barrera de SQLite y comprobar el presupuesto para preparar la nueva instancia. Cuando esta publique su marca y la toma ya esté vencida, detener el backend y ejecutar localmente `sircle conciliar-motor --db <base> --marca-anterior <marca.json> --inspeccion-parada <inspeccion.json> --ollama-url <url-interna>`. Conservar las huellas que emite el comando en la evidencia del incidente. La conciliación conserva los acuses y deja el Evaluador en intervención manual si carece de borrador. El titular de una entrevista necesita recuperación expresa para volver a solicitar una operación conciliada. Reiniciar el backend con las guardas y la calibración verificadas.

## 4. Ensayo funcional directo

En base recién preparada con LR sin abrir, ejecutar en la misma terminal. Estos datos son ficticios. La cabecera de revisión es la definida en [API](contracts/api.md).

```sh
API=http://127.0.0.1:8080/api
COOKIE="$EVIDENCIA/sesion"
curl -fsS -c "$COOKIE" -H 'Content-Type: application/json' -d '{"identidad":"estudiante-lr"}' "$API/sesiones"
ID=$(curl -fsS -b "$COOKIE" -H 'Content-Type: application/json' -H 'Idempotency-Key: alta-01' -d '{"actividad_id":"lr-ensayo"}' "$API/intentos" | jq -er .intento_id)
curl -fsS -b "$COOKIE" -X PUT -H 'Content-Type: application/json' -H 'Idempotency-Key: pre-01' -H 'X-Revision-Esperada: 0' -d '{"estado":"omitido"}' "$API/intentos/$ID/encuestas/pre"
for envio in 1 2; do
  curl -si -b "$COOKIE" -H 'Content-Type: application/json' -H 'Idempotency-Key: turno-01' -H 'X-Revision-Esperada: 1' -d '{"texto":"¿Desde cuándo comenzó?","sugerencia_id":"inicio"}' "$API/intentos/$ID/turnos"
done
curl -fsS -b "$COOKIE" "$API/intentos/$ID" | jq .
```

Esperar 201 y 200 con igual ID, un turno, inicio hace dos días y cero inferencias. Cambiar el cuerpo con la misma clave debe dar 409. Repetir deliberadamente con otra clave y revisión vigente produce otro turno. Enviar un control contextual respondible del corpus L que requiera Qwen. Como docente asignado verificar en la traza el referente, permiso y ejecución única. Intercalar dos pestañas, una desconexión y reenvío pendiente. Confirmar 202, conciliación, 409 por competidor y ausencia de cruce. Incluir cierre completo del navegador, sesión nueva y consulta por identificador propio sin clave ni POST según [conciliación](contracts/api.md#conciliación-sin-clave). Separar reintento deliberado de consulta y comprobar rechazo de ID ajeno.

Desde T088 de I5 ejecutar cada guion de B en una base independiente preparada para el recorrido, con `SIRCLE_CHROMIUM` apuntando al ejecutable. Usar la [guía M01](../001-simulacion-clinica/quickstart.md) para datos, instrumentos y calibración, con el control de acceso al motor de M02.

```sh
node frontend/scripts/verificar-recorrido-modulo01.mjs "$EVIDENCIA/recorrido"
```

Para la segunda base de B preparar su propio intento y ejecutar `node frontend/scripts/verificar-chat-integrado.mjs "$EVIDENCIA/chat"`. En A0 conservar el control histórico separado, que comprueba el digest en `traza.invocacion` para la pregunta libre por el inicio. En M02 ejecutar su versión adaptada para acreditar ausencia de invocación en la rápida y exigir ese digest en el control contextual. T114 requiere la adaptación verificada en T088. T120 repite la regresión sin modificar el candidato fijado en T119. Comprobar SC-08–SC-10, incluido el informe de pares, la separación de encuesta y nota, los dos controles E12 y la publicación. Revisar el paquete público y respuestas de red. Comparar con Semana 5 a idéntica resolución. Antes de publicar, registrar por separado la [primera visibilidad del borrador](contracts/validacion.md#L82-L84) con el docente asignado.

## 5. Fallos, respaldo y restauración

1. Sin observador, simular sensor ausente, caducado y repetido, también con cola llena. Exigir 503, sin liberación del activo por mero error. Conciliar, esperar dos muestras válidas sucesivas y comprobar 429 si aún no hay cupo o despacho autorizado si ya procede. En otro ensayo aislado ejecutar `docker compose stop inferencia`. Reanudar LR, consultar ficha, preguntar una variante rápida con nueva clave, medir, guardar y entregar. Una petición que necesita IA informa indisponibilidad. Cerrar post. Debe quedar un trabajo y ningún resultado para esa entrega. Contrastar 429 con servicio operativo y saturado frente a 503 con protección activa, incluso si no hay cupo. Mantener disponibles las operaciones independientes.
2. Ejecutar `docker compose restart backend` y `docker compose start inferencia`. Comprobar salud, generación y reconciliación. Verificar un único borrador y acuse recuperable. Repetir en serie separada reiniciando backend durante inferencia sin reiniciar el motor. Exigir bloqueo de segunda llamada hasta confirmar fin o reiniciar controladamente el motor. Verificar recuperación manual, registro y rechazo de docente ajeno. Distinguir recuperación antes del límite, indisponibilidad prolongada con intervención exclusiva y resultado tardío todavía en curso. Aplicar [límites y conciliación](contracts/planificacion.md#plazo-y-recuperación-del-mismo-trabajo) sin repetir cálculos ni reiniciar el plazo.
3. Con trabajo drenado respaldar usando destino nuevo. Repetir `docker compose up --build -d` y verificar versiones, fuentes y acuses. En la copia independiente comprobar integridad y comparar con la lista de confirmaciones al corte.

```sh
docker compose exec -T backend sircle respaldar --db /var/lib/sircle/sircle.sqlite --destino /var/lib/sircle/corte-01.sqlite
docker compose cp backend:/var/lib/sircle/corte-01.sqlite "$EVIDENCIA/corte-01.sqlite"
sqlite3 -readonly "$EVIDENCIA/corte-01.sqlite" 'PRAGMA integrity_check; PRAGMA foreign_key_check; SELECT count(*) FROM fuentes; SELECT count(*) FROM escenarios;'
cp -n "$EVIDENCIA/corte-01.sqlite" "$EVIDENCIA/restaurada.sqlite"
backend/target/debug/sircle preparar --db "$EVIDENCIA/restaurada.sqlite" --fuentes datos --rubrica-ensayo
```

Esperar `ok`, cero violaciones, 14 y 3. Servir la restaurada por separado con la pila anterior detenida y volver a abrir el intento desde una sesión autorizada. Contrastar acuses, citas, rúbricas, traza y entrega. Nunca reemplazar la base original al ensayar la [reversión](data-model.md).

## 6. Campaña comparativa posterior

`ejecutarSostenida` de `pruebas/capacidad/sostenida.ts` ejecuta la carga cerrada de U y D. Para U recibe tres guiones ordenados por Nannu, Dan y LR. Para D recibe los guiones de LR y Dan con la duración fijada en 15, 30 o 60 minutos. La fuente proporciona el reloj, la comprobación de protección y la conciliación de los desenlaces sin confirmar. El resultado distingue el fin de la oferta, los cortes alcanzados y las preguntas sin emitir. Detener el siguiente despacho de U si falta confirmar el fin del anterior. Comprobar la guarda de cuatro segundos en los registros del planificador, donde la espera cuenta desde la llegada de cada pregunta.

Los perfiles actuales `pruebas/capacidad/{rr01_20,sesiones_abiertas,preguntas_simultaneas}.ts` son exploratorios. Sus modalidades históricas modifican datos de ensayo y no miden cien lecturas puras; el modo M02 de lectura pura se describe en la sección 3. Reservar el comportamiento original para M01 histórico. Usar el [ejecutor comparativo](contracts/validacion.md#ejecutor-y-recuperación) con la conciliación de T013 y los calendarios de T119. `calendarioConvivenciaM` prepara las tres ventanas de M con dos entrevistas continuas y una entrega independiente por ventana; `calendarioPilotoF` prepara ráfaga y llegadas programadas de F y `ejecutarReflexionF` ofrece cada acción tras la lectura propia y la pausa individual. `ejecutarRafagasR` y `ejecutarRafagasS` drenan cada grupo antes de iniciar el siguiente y registran los grupos omitidos si una salida queda incierta. En S, el reintento solo se autoriza para el primer 429 según la secuencia de oferta y tras conciliar; el resultado indica si los controles ocurrieron durante la espera. Requieren preguntas y oráculos autorizados como entrada. El ejecutor focal conserva el horario y actualiza la revisión solo tras observar un acuse o una lectura propios. Distinguir A0, A y B según [equivalencia](contracts/validacion.md#equivalencia-de-la-observación). Las carreras con doble requieren 20 repeticiones por intercalado y se informan aparte del motor real. La interfaz siguiente solo admite por ahora la modalidad focal con dobles:

```sh
node pruebas/capacidad/comparar.ts --manifiesto "$EVIDENCIA/manifiesto.json" --salida "$EVIDENCIA/resultados"
```

Para evaluar por separado el criterio SC-15 cuando ya existan réplicas conciliadas, preparar un JSON con `p` y `c`, cada uno con cinco pares `referencia` A/A y seis pares `comparacion` A/B, y ejecutar:

```sh
node pruebas/capacidad/comparar.ts --dictamen "$EVIDENCIA/sc15-entrada.json" --salida "$EVIDENCIA/sc15-dictamen"
```

El formato de los pares y los campos de cada brazo están definidos por `SerieSC15` y `BrazoSC15` en `pruebas/capacidad/comparar.ts`. La entrada declara la integridad de la reserva, las resoluciones instrumentales y los controles obligatorios previamente comprobados. El resultado conserva la huella SHA-256 de la entrada y distingue una métrica ausente de un cero observado. La herramienta deja sin demostrar una serie con oferta incompleta o distinta, condiciones no equivalentes, interrupciones, observación no controlada, más rechazos o calidad degradada. Compara la mediana de las seis diferencias con la banda obtenida en los cinco pares A/A y exige mejora en cada par. Una serie inválida permite examinar la otra. El dictamen calculado no reemplaza la custodia de los datos, la verificación de los controles ni la decisión final de T146.

El manifiesto identifica SHA anterior, M01 original, A instrumentado, B exacto, ejecutor, proyectos independientes, datos iniciales y oráculos, semilla, calendario, muestras, costes, guardas, perfil efectivo y destinos privados. Ejecutar calibración, pares A/A y A/B y series de aceptación, piloto, estrés y exploración sin solapar brazos. Conservar tiempos individuales y estados conciliados, series de recursos, diferencias y dispersión, accesos cruzados y revisión clínica. Registrar por SC resultado esperado, observado, evidencia, desviación y decisión. Un informe sin las cuatro mejoras de SC-15 no acredita optimización. Aplicar [poblaciones y plazos](contracts/validacion.md#poblaciones-y-plazos) y el [guion F](contracts/validacion.md#guion-f). Registrar NFR-001 con SC-15 en EV16 para cada comparación.

## 7. Conservar cada campaña

Antes de descartar el área temporal, incluso si se interrumpió la prueba, seguir el [cierre del expediente](evidence-plan.md#custodia-y-cierre). Seleccionar únicamente los archivos autorizados. Excluir `$COOKIE`, secretos y copias de sesión. Guardar los originales necesarios en el depósito privado y los informes y tablas saneados bajo `evidencias/linea-base/` o `evidencias/I1/` a `evidencias/I8/` según corresponda. Comprobar las huellas SHA-256 en destino y respaldo, vincular los pares en `evidencias/matriz.csv` y actualizar el [índice](evidencias/README.md). Al cerrar I8 incorporar el [informe final](evidence-plan.md#informe-final-consolidado).
