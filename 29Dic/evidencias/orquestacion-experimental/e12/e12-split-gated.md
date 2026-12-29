# E12 split/gated y perfil de sólo carga 4096

Estado: artefacto experimental en `experimental/e12-presupuesto`, basado en `d450bed843311839924e55248602d66b7c38fce2`. Se completó una carga vacía real de sólo preparación a ventana 4096, después de la liberación y autorización de host. No se envió prompt de clínica, entrevista o evaluación. El export Rust focal A/B se compiló y pasó sin arrancar Supervisor, cola ni inferencia.

## Flujo E12

`ejecutarE12SplitHttp` toma t0 justo antes del único POST. La observación docente empieza en paralelo desde t0+1 s y conserva rondas negativas y errores temporales mientras el ID aún no está correlacionado. El POST sólo se admite con base y modelo disponibles y `despacho.disponible=false`, `motivo=calibracion_pendiente`. Después del acuse 201, la preparación externa debe extraer el vector durable de esa misma entrega y devolver sus huellas, cota y parámetros. El arnés no instala el descriptor ni crea autorización.

La admisión de la apertura requiere el mismo intento y entrega, ventana efectiva 4096, salida reservada 1400, margen positivo, cota `<= 4096 - 1400 - margen` y plazo del descriptor en el rango Rust `1..240000`, además de caber en el horizonte residual desde t0. Después se registra el motivo reportado de `/api/estado`, pero no se declara despacho confirmado por ese endpoint. La callback de conciliación sólo confirma si un paquete de evidencia privado correlaciona por el mismo intento, entrega, huella de vector y operación la barrera aceptada, el permiso consumido y el envío. Una falla durante la activación se marca incierta; no se repite el POST. Después de consumir el control de un solo uso, el backend puede volver a informar `calibracion_pendiente`; la prueba de registros correlacionados puede cerrar esa incertidumbre. Una visibilidad posterior a t0+240000 no puede dar dictamen `cumple`.

Las callbacks de preparación y conciliación tienen que leer los registros/artefactos reales; el arnés comprueba campos y concordancia, pero no crea ni certifica esas pruebas. La preparación debe demostrar que la huella de evidencia corresponde a una ventana real 4096 y que la huella/cota salen del renderizado completo del backend. Las cadenas de huella entregadas por sí solas no son evidencia. La observación con E12 no evalúa el oráculo de contenido en esta modalidad; ese cotejo se conserva como paso de revisión del detalle y la traza docente.

## Presupuesto y candidato de reducción

La clase Evaluación fija ventana solicitada 4096 y salida 1400. Con margen 1, la entrada máxima es 2695. El vector histórico T060 mide 529 bytes de sistema + 2990 de usuario + 99 de marco = 3618 en la cota conservadora; excede el límite en 923. No se usa este artefacto histórico como sustituto de la huella del nuevo intento.

Se midió offline una propuesta de poda sobre el `user` histórico: quitar `tipos_para_citar` de cada criterio, campo que parece repetir el conjunto de citas permitidas ya codificado en el esquema y los tipos de las evidencias. Una serialización compacta y ordenada ahorra 293 bytes en esa muestra, dejando 3325 en la cota total; sigue excediendo el máximo por 630. Es una hipótesis de reducción semántica, no se aplicó y necesita revisión clínica y prueba con el renderizador/cota exactos antes de cualquier cambio de producto. No se identificó una poda que por sí sola resuelva la brecha.

`backend/tests/e12_vector_export.rs` agrega un test ignorado para leer una copia consistente creada con `sircle respaldar`, en modo SQLite read-only. Reusa `vector_de_doble`, el constructor exacto del Evaluador, `huella_solicitud` y `cota_para_plantilla_qwen35`. Guarda en `SIRCLE_E12_EXPORT_FILE` la solicitud y los hashes/IDs; el archivo nace `0600` y el prompt no se imprime. El export contiene datos clínicos y la ruta debe ser privada. `SIRCLE_E12_MARGEN` debe coincidir con el descriptor propuesto.

El test focal `exporta_cotas_de_fixtures_e12_a_y_b_sin_inferencia` prepara cada fixture hasta el acuse durable, respalda su DB, abre la copia en `SQLITE_OPEN_READ_ONLY` y obtiene el vector usando el constructor actual. Se detiene antes de arrancar Supervisor, cola, despacho o backend de inferencia. Produce dos JSON privados bajo subdirectorios nuevos de `SIRCLE_E12_FIXTURE_EXPORT_DIR`, además del SQLite temporal correspondiente. La variable debe apuntar a un directorio base absoluto ya existente con permisos `0700`; los JSON y las copias quedan en `0600`. La salida de consola solo incluye IDs de entrega, SHA del vector y cota. Ejecución pendiente de la siguiente ventana de compilación acordada con LR:

```sh
umask 077
mkdir -m 700 /ruta/privada/e12-fixture-export
SIRCLE_E12_FIXTURE_EXPORT_DIR=/ruta/privada/e12-fixture-export \
  CARGO_TARGET_DIR=/ruta/persistente/backend/target \
  cargo test --manifest-path backend/Cargo.toml \
  --features 'dobles-m02 e12-tabular-experimental' --test agente_evaluador \
  exporta_cotas_de_fixtures_e12_a_y_b_sin_inferencia -j 2 -- --exact --nocapture
```

No se ejecutará junto a una carga o medición física. El test no toma la rama de autorización del doble ni llama a `/api/chat`.

La ejecución focal autorizada usó target de Cargo en Btrfs (no en el tmpfs de `/tmp`), `-j 2` y destino privado temporal `0700`. El constructor legado pasó 1/1 y obtuvo cotas 3585 y 3518 bytes, con límite 2695 y sin inferencia. Con `e12-tabular-experimental`, el mismo test A/B pasó 1/1 y obtuvo 2630 y 2563 bytes. Las copias SQLite pasaron SHA antes/después y se abrieron read-only. Los JSON con solicitudes clínicas permanecieron en `/tmp`; solo el resumen de SHA, IDs, cotas y transformaciones está en este expediente.

### Prototipo tabular reversible sin pérdida

`e12_compactacion_offline.py` aplica a las exportaciones privadas. Pasa cada tabla a filas posicionales, coloca nombres de columnas en la primera fila e indexa desde 0 textos de expectativa deduplicados. Reconstruye y exige igualdad exacta con el JSON original. No omite ni recorta texto, citas, hipótesis, criterios o evidencias. Mide sistema, usuario y los mismos 99 bytes de marco. La evidencia registra solo métricas y hashes; no hay conteo BPE exacto offline.

Los resultados de ambos fixtures son: sistema 646→591 B; usuario 2773→1873 y 2840→1940 B; cota 3518→2563 y 3585→2630 B. El ahorro total es 955 B; ambas cotas quedan bajo 2695, con 132 y 65 B de margen. La reconstrucción exacta de ambos fixtures pasó en el prototipo Python y el test Rust verifica el roundtrip sobre un caso aislado; el test de constructor mide los fixtures A/B. Este resultado solo acredita el candidato local. `e12-tabular-experimental` selecciona esta serialización cuando hay permiso controlado; sin esa feature y en la ruta sin permiso se mantiene el constructor legado. No altera el schema de salida ni sus validaciones. La imagen para una futura prueba física se construyó con `e12-tabular-experimental` únicamente, sin `dobles-m02`; no se ha levantado.

En la ejecución integrada, la copia consistente se crea dentro del contenedor y se copia a una ruta privada nueva del host:

```sh
SIRCLE_E12_PESOS_VOLUME=<volumen_liberado_exclusivo> docker compose -p sircle-e12-4096 \
  -f compose.yaml -f pruebas/capacidad/compose-6g.yaml -f compose.sensores.yaml \
  -f pruebas/capacidad/compose-e12-4096-solo-carga.override.yaml \
  exec -T backend /usr/local/bin/sircle respaldar \
  --db /var/lib/sircle/sircle.sqlite --destino /tmp/e12-copy.sqlite

docker compose -p sircle-e12-4096 cp backend:/tmp/e12-copy.sqlite <ruta_privada_nueva>/e12-copy.sqlite
```

El test recibe esa copia, el `entrega_id` del acuse y el margen real del descriptor. El test binario precompilado de este worktree está en `backend/target/debug/build/sircle/1f65bb96062c079e/out/e12_vector_export-1f65bb96062c079e`; una ejecución directa evita compilar durante la ventana. Una prueba con copia A/B confirmó que produce cota 2630, admite por cota y no modifica el SHA de la DB. La imagen runtime se construyó con `e12-tabular-experimental` solamente; `dobles-m02` solo está en el binario test del host.

Para la rúbrica E12, `exporta_rubrica_e12_aprobada_para_ensayo` produce una copia privada de `backend/tests/fixtures/rubricas/lr-e12-v1.json` con la constancia de ensayo ficticia que usa `calibrar_e12`; SHA de rúbrica 20ff3e9b…b0728b. En una DB aislada preparada con `sircle preparar --rubrica_ensayo`, se importa con `sircle cargar-rubrica-ensayo --db <db> --archivo <json>` y se habilita el ID devuelto con `sircle habilitar-rubrica-ensayo --db <db> --rubrica-id <id>`. La utilidad no modificó volúmenes del host. El runbook físico debe declarar esta fixture y hash antes de crear el intento.

También incluye un test sin infraestructura de DB sobre T059 y T060 que reproduce cotas 3685 (529/3057 bytes) y 3618 (529/2990 bytes), y el rechazo de ambos con margen 1. La ejecución física futura requiere volver a exportar la solicitud del nuevo acuse antes de instalar un descriptor; estos fixtures A/B no sustituyen ese vector.

La evidencia histórica T049 documenta la identidad `gpt2/qwen35`, los 256 tokens base de byte y la huella de plantilla; el prefijo GGUF bruto no está presente en este worktree y no se encontraron archivos `merges.txt`/`vocab.json`/tokenizer ni librerías locales `tiktoken`, `tokenizers`, `transformers` o `llama_cpp`. Por eso no hay aquí un conteo BPE exacto fiel para el candidato. La función de cota basada en bytes sigue siendo un límite superior válido, pero no es el conteo BPE exacto. `EnsayoAcotado` comprueba hash del renderizado y un conteo proporcionado; por sí solo no calcula tokens. No se usará con una cifra no obtenida por un contador offline que use las fusiones del GGUF fijado y el renderizador exacto.

## Sólo carga 4096

`inferencia/preparar-4096-solo-carga.experimental.sh` deriva de `e1a233bd`: cambia `num_ctx: 2048` a `num_ctx: 4096`, falla cerrado si el volumen exclusivo no contiene el digest (sin descargar modelo) y comprueba/loguea `/api/ps` para el mismo nombre y digest, con `context_length == 4096`. Conserva las guardas de RAM/cgroup, swap/OOM, host, sensores, red/batería, espacio, instancia, preflight y digest. La llamada `generate` sigue usando prompt vacío y exige `done_reason=load`, respuesta vacía y cero tokens. `/api/ps` se consulta dentro de `preparar`; no se llama al runner desde el arnés de E12.

Se montó esta variante sobre la imagen existente `sircle-exp-qwen-inferencia:e1a233bd`, sin build ni pull, en el perfil pausado 6144/5632 MiB. El volumen de pesos estaba liberado y no tenía contenedores activos; el proyecto usó su propio volumen SQLite. `/api/ps` reportó 4096 para el mismo digest y el log del runner confirmó `n_ctx_slot=4096`. Esta evidencia cubre la carga actual, no un primer chat con el prompt de evaluación ni presupuesto E12. Ver [resultado de carga](evidencias/e12-loadonly-4096-20261228T1214Z.md) y [resumen de máquina](evidencias/e12-loadonly-4096-20261228T1214Z-summary.json).

El registro previo de LR mostró que la carga sin generación pudo iniciar el runner con `--context-shift --keep 4`; el primer chat de producto (`shift:false`, `truncate:false`) lo recargó sin ambos flags y cambió la cuota observada. Por eso, `/api/ps` después de la carga vacía no caracteriza por sí solo el runner tras una solicitud de Evaluador. No se hará una generación de 3618 tokens ni de cualquier vector sobre presupuesto. Una solicitud real sólo se puede considerar después de extraer la entrada exacta, comprobar su cota contra el límite y tener autorización del orquestador; debe observarse si el runner cambia y medir el efecto de esa transición.

`pruebas/capacidad/compose-e12-4096-solo-carga.override.yaml` fija las imágenes `e1a233bd`, monta el script sobre el entrypoint, deja el frontend en loopback `18080`, aísla el descriptor sin calibración y exige declarar explícitamente el volumen de pesos. El nombre de proyecto `sircle-e12-4096` aísla SQLite y redes. En el host sólo el contenedor LR detenido montaba `m02-qwen-experiment-20261227_sircle-pesos`; se usó secuencialmente. Sus sensores read-only son los declarados abajo. La secuencia fue ejecutada:

```sh
export SIRCLE_E12_PESOS_VOLUME=m02-qwen-experiment-20261227_sircle-pesos
export SIRCLE_SENSOR_TEMPERATURA=/sys/class/hwmon/hwmon5/temp1_input
export SIRCLE_SENSOR_ALIMENTACION=/sys/class/power_supply/AC0/online
export SIRCLE_SENSOR_BATERIA=/sys/class/power_supply/BAT0/capacity
export SIRCLE_ARCHIVO_CALIBRACION=/dev/null
export SIRCLE_CALIBRACION_SHA256=
export SIRCLE_ENTORNO_CALIBRADO=
export SIRCLE_ALIMENTACION=bateria
export SIRCLE_REGIMEN=pausado

docker compose -p sircle-e12-4096 \
  -f compose.yaml -f pruebas/capacidad/compose-6g.yaml -f compose.sensores.yaml \
  -f pruebas/capacidad/compose-e12-4096-solo-carga.override.yaml config --quiet

docker compose -p sircle-e12-4096 \
  -f compose.yaml -f pruebas/capacidad/compose-6g.yaml -f compose.sensores.yaml \
  -f pruebas/capacidad/compose-e12-4096-solo-carga.override.yaml \
  up -d --no-build --pull never sqlite-init backend frontend inferencia
```

`--no-build --pull never` forzó las imágenes locales exactas; el volumen ya contenía el digest, y la variante no permite pull. Se iniciaron los cuatro servicios porque el preflight exige init del boot y el cgroup de frontend. Al terminar, `docker compose down` detuvo y retiró el proyecto sin borrar sus volúmenes; `docker ps` quedó sin contenedores activos.

La serie capturó 20 muestras durante 20 s. `memory.current` osciló de 4.652.335.104 a 4.653.608.960 B; mediana 4.652.965.888 B. `memory.max` fue 5.905.580.032 B, anon 3.644.751.872–3.644.764.160 B y file/inactive_file 995.708.928–995.741.696 B. Swap actual/máximo 0, `max/oom/oom_kill/oom_group_kill` 0, PSI some/full 0.00, temperatura 41–42 °C y batería 46 %. No se envió entrevista ni evaluación. El expediente preserva imagen, volumen, estado API, `/api/ps`, marca, log de runner y TSV.

## Validación dirigida ligera

Comando ejecutado en el worktree experimental:

```sh
node --experimental-strip-types --test pruebas/capacidad/e12-split-http.test.ts pruebas/capacidad/e12-http.test.ts pruebas/capacidad/visibilidad.test.ts
sh -n inferencia/preparar-4096-solo-carga.experimental.sh
```

Resultado: 9 pruebas aprobadas, 0 fallidas; sintaxis shell válida. Incluye una entrega única, t0 con observación concurrente durante preparación, correlación con el mismo ID, confirmación sólo con evidencia correlacionada, rechazo de cota 2696 sin abrir despacho y activación incierta ante la carrera de consumo del descriptor. El test Rust offline de T059/T060 y el export desde copia DB están escritos, pero no compilados ni ejecutados.

## Condiciones para una futura prueba real

1. Usar hardware sólo cuando se libere la ventana y mantener el perfil/cgroup y todas las guardas actuales.
2. Preparar modelo en vacío con esta variante; conservar `/api/ps`, `memory.current`, límites, swap/OOM, temperatura, PSI, batería y digest. No generar tokens en esta etapa.
3. Mantener despacho con `calibracion_pendiente`, iniciar observador y tomar t0 antes del POST único.
4. Extraer el `Evaluar` de la DB correspondiente al acuse, canonicalizarlo con el backend y medir BPE/cota del system + user + marco exactos. Si excede `4096-1400-margen`, no instalar descriptor ni abrir despacho.
5. Si cabe, preparar descriptor con mismo intento/huella, ventana comprobada y plazo dentro del residual; mantener el observador activo durante reinicio y registrar rondas 503/negativas.
6. No reintentar ante envío o activación inciertos. Sólo aceptación docente íntegra recibida hasta t0+240000 puede cumplir el límite.
7. Si `/api/estado` vuelve a `calibracion_pendiente` tras consumir el descriptor, conciliar los registros de barrera/permiso/envío por operación antes de reportar despacho; conservar `activacion_incierta` si falta correlación.
