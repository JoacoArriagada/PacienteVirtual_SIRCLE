# Reanudación aislada de Qwen y ruta rápida — 2026-12-27

## Dictamen

- El producto `e1a233bddfdba77163c3f9fc501b329845bdeb68` pasó una nueva preparación de Qwen `qwen3.5:4b` con digest contractual `d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04`, cuantización `Q4_K_M` y contexto efectivo 2048.
- La única pregunta enviada fue una ruta determinista del catálogo en un intento ficticio nuevo P01/LR. Respondió HTTP 201 y la traza registra `origen=catalogo`, `inicio-disnea → lr-inicio`, `ruta=determinista` y `generacion_motor=null`. No hubo generación Qwen para esa pregunta.
- La aceptación contextual con Qwen y E12 siguen pendientes. Al cerrar, `/api/estado` muestra `despacho.disponible=false`, motivo `calibracion_pendiente`; faltan una calibración vigente y la autorización/presupuesto de ensayo por operación. No se atribuyen ahorros ni resultados a SC-15.
- No se cambiaron marcas de tareas, T090, T146 ni expedientes anteriores. El stack r4 permanece activo para revisión; los volúmenes r1–r4 no se eliminaron. El volumen de datos r4 contiene el intento sintético descrito abajo; el volumen de pesos r4 no se modificó.

## Revisión y alcance

- Candidato de producto: `e1a233bddfdba77163c3f9fc501b329845bdeb68`.
- HEAD del checkout de evidencia: `9c01359340428d5ef00047271e5ed8b06cc019e8`.
- `git diff --stat` está vacío. Los cambios de este expediente son evidencia sin commit; `git-state.json` conserva el estado observado.
- Proyecto Compose: `m02-6g5632-r4-qwen-20261224`.
- Presupuesto: 6144 MiB de servicios + 2048 MiB de margen del anfitrión (8 GiB total). Límites efectivos: frontend 128 MiB, sqlite-init 128 MiB, backend 256 MiB, inferencia 5632 MiB; swap de cada servicio en cero. Se registraron cgroups v2, OOM y presión.

## Causa y recuperación de la preparación

La inferencia anterior agotó su espera porque la marca `/var/lib/sircle/.sircle-cuota-init` conservaba el boot ID `0d3776ba-c054-414d-be70-87280f30279e`; el anfitrión estaba en `1cc7d716-08d6-4db2-ba91-e6fdfe932481`. Sin una marca vigente, el backend rechazaba el preflight y el proxy no publicaba `preparado.json`.

Se detuvieron solo backend e inferencia r4, se tomó snapshot de la base y se ejecutó una vez el inicializador de ese proyecto con `--no-deps --pull never`. `database-init-comparison.json` compara el estado anterior y posterior: `quick_check=ok`, mismo esquema y hash de filas en las 53 tablas, mismos catálogos, 201 intentos y 201 vínculos de catálogo; no cambió ninguna tabla. La nueva marca coincide con el boot ID actual. No se usó `down`, `rm` ni borrado de volúmenes.

Comando de inicialización:

```sh
SIRCLE_SENSOR_TEMPERATURA=/sys/class/hwmon/hwmon5/temp1_input \
SIRCLE_SENSOR_ALIMENTACION=/sys/class/power_supply/AC0/online \
SIRCLE_SENSOR_BATERIA=/sys/class/power_supply/BAT0/capacity \
SIRCLE_ALIMENTACION=red SIRCLE_REGIMEN=pausado SIRCLE_CATALOGO_ENSAYO=1 \
docker compose --project-directory "$PWD" -p m02-6g5632-r4-qwen-20261224 \
  --env-file perfiles/6g.env -f compose.yaml -f compose.sensores.yaml \
  -f pruebas/capacidad/compose-6g.yaml run --rm --no-deps --pull never sqlite-init
```

## Preflight y comportamiento de memoria

El preflight inmediatamente anterior a la ruta rápida está en `preflight-before-rapid-request.json`. Sus dos muestras, tomadas a las 13:16:46.563Z y 13:16:47.572Z, observaron 13,027,180,544 y 13,026,283,520 bytes disponibles, temperaturas 48 °C y 42 °C, PSI 0, AC conectada y batería 84 %. Docker informó cgroup v2, límites de memoria y swap disponibles; disco libre observado: 344,557,039,616 bytes. Las guardas del preflight pasaron.

La carga inicial del modelo sí elevó el cgroup de inferencia cerca del tope: 5,867,720,704 / 5,905,580,032 bytes (99.36 %), y el backend reportó temporalmente `cuota_inferencia`. Se hizo una medición de 120 muestras, una por segundo, sin llamadas HTTP ni peticiones de aplicación. En ese tramo:

- `memory.current` tuvo p95 de 5,797,789,696 bytes (98.18 %), máximo 98.24 %; 115 muestras superaron 95 % y las últimas cinco quedaron por debajo. La última fue 5,444,186,112 bytes (92.19 %).
- PSI `full avg10` p95 y máximo: 0. Swap: 0. `oom` y `oom_kill`: 0 y sin cambios durante el tramo. El contador `memory.events.max` quedó en 1004, sin OOM.
- Temperatura observada: 42–70 °C; AC estuvo conectada y la batería entre 81–82 %. El máximo de 70 °C cerraba temporalmente el régimen pausado, aunque las muestras previas al ensayo rápido cumplieron el umbral térmico.
- Tras la descarga natural del modelo y dos muestras nuevas válidas, la causa de despacho cambió a `calibracion_pendiente`. Antes y después de la ruta rápida ese fue el estado registrado. `runtime-after-rapid.json` contiene la lectura de cgroups posterior; no se usó la salud de contenedor como sustituto de la guarda.

## Modelo y capas

La etiqueta runtime es `qwen3.5:4b`, digest `d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04`, tamaño de etiqueta 3,324,173,934 bytes, cuantización Q4_K_M. El archivo `api-ps-after-restart.json` informa contexto efectivo 2048; el metadata del modelo publica una ventana nativa superior, que no se usó como ventana de servicio. La carga de preparación fue `num_ctx=2048`, `num_thread=4`, `keep_alive=10m`, KV cache f16, paralelismo 1 y una sola carga residente. La marca declara `carga_sin_generacion=true`; el preparador exige `done_reason=load`, respuesta vacía y `eval_count=0`.

Las capas esperadas se verificaron de nuevo en el volumen r4: modelo `a9d0a3e1…e2ac50`, projector `e56a899b…921ca60`, plantilla `b507b9c2…05fb315`, parámetros `9371364b…78871ff` y licencia `50cbab8a…d99b86b32`. Las sumas completas están en `layers-sha256-after-restart.txt`; el digest del manifiesto runtime coincide con el contractual. `image-ids.txt` registra las imágenes de los tres servicios.

## Intento y prueba de ruta rápida

El intento legacy del 24 de diciembre no se reutilizó. Se tomó el respaldo SQLite consistente `database-current-before-rapid.sqlite` y se preparó una copia para el ensayo con solamente una identidad ficticia (`qwen-ensayo-20261227-lr`) y una asignación a `lr-ensayo`/`docente-demo`. `fixture-rapid-current-report.json` limita el diff a `identidades` y `asignaciones`, confirma `quick_check=ok` y preserva los 201 intentos anteriores. La copia instalada tiene el mismo SHA que el fixture.

La API creó el intento `b7b4aee8169b6abfee5ecbb44e61b462` (HTTP 201), actividad `lr-ensayo`, caso P01, voz LR. Antes de enviar la pregunta, la consulta SQL comprobó la versión `entrevista-m02-ensayo-v1`, huella `a3aa855dc2106a3396b75a1a3f642c9fd92a71629390b9bc68d5f5ad87521414` y regla activa `inicio-disnea → lr-inicio` para P01/LR/inicial. Se resolvió el pre ficticio con:

```sh
docker exec m02-6g5632-r4-qwen-20261224-backend-1 \
  sircle resolver-pre-ensayo --db /var/lib/sircle/sircle.sqlite \
  --intento b7b4aee8169b6abfee5ecbb44e61b462
```

Única pregunta enviada, por frontend loopback `127.0.0.1:8080`:

```http
POST /api/intentos/b7b4aee8169b6abfee5ecbb44e61b462/turnos
Idempotency-Key: qwen-rapid-question-20261227
Content-Type: application/json

{"texto":"¿Cuándo empezó la disnea?","destinatario":"LR"}
```

Resultado HTTP 201; respuesta ficticia: «Empecé a notar que me faltaba el aire hace dos días». La traza SQL registra una referencia a `lr-inicio`, `origen=catalogo`, ejecución confirmada y `ruta=determinista`; `generacion_motor` es nulo y hay cero filas de inferencia para la operación. `rapid-route-result.json`, `rapid-route-sql-verification.json` y `backend-log-through-rapid.log` conservan el resultado. La diferencia entre recepción y confirmación de backend fue 13 ms; la ejecución persistida marcó 4 ms. Son cifras de la ruta determinista, no latencia Qwen ni evidencia de mejora SC-15. No se midieron tokens ni CPU de Qwen para una respuesta porque no hubo esa respuesta.

## Bloqueos restantes

- La entrevista contextual ordinaria no se ejecutó: `/api/estado` mantuvo `calibracion_pendiente`, con `SIRCLE_CALIBRACION_SHA256` y `SIRCLE_ENTORNO_CALIBRADO` vacíos. No hay calibración/cota de servicio vigente ni permiso `ensayo` acreditado por operación. La protección no se debilitó y no se hizo POST directo a Ollama.
- E12 no se ejecutó: falta acreditar su permiso propio y presupuesto efectivo de 4096. No se inventó coste ni se reutilizó la ruta rápida como prueba de Qwen.
- SC-15 no se midió: faltan aceptación real, A/A, A/B, réplicas y la oferta/corpus comparables. Este expediente no cierra tareas.

## Evidencia y reproducción

Los JSON guardan preflights, Compose efectivo, estado, cgroups, DB y resultados; los logs preservan arranque y ruta. `SHA256SUMS` cubre todos los archivos de este expediente excepto el propio manifiesto y se verificó con `sha256sum -c SHA256SUMS`. Las bases son copias de la fixture ficticia del ensayo, no datos de pacientes reales. Para reanudar una solicitud contextual hacen falta una cota/permiso de ensayo válidos para el vector y guardas de recursos vigentes; para aceptación ordinaria hace falta la calibración contractual completa. No reutilizar el intento de esta prueba.
