# Réplica funcional contextual LR

## Estado de la preparación

La carga física de E12 tiene prioridad en el mismo equipo. Esta carpeta contiene solo la preparación offline de una réplica LR: no creó ni inició contenedores y no compiló código mientras se cedió el host.

La copia consistente `../cache-reclaim-20261228/vector-lr-context.sqlite` conserva el intento ficticio `e57f0a3dc31ae8902d449d5d71a747bc` en revisión 2, con un turno LR confirmado, una referencia a `lr-inicio` y ninguna segunda respuesta. Su SHA está en `../cache-reclaim-20261228/vector-lr-context.sha256`. El vector exportado mantiene el mismo intento y la misma huella de contenido que la primera corrida; `contexto::proyectar` devuelve el turno de antecedente y un solo candidato `lr-inicio`. La clase es `SinRegla`, por lo que no acredita CA-03.

`preparar-modelo-shift-off.sh` deriva del preparador contractual del candidato. El único cambio de carga añade `shift:false` y `truncate:false` al POST vacío de `/api/generate`; conserva cuotas, sensores, digest, contexto 2048, ventana, plazo y los dos preflight. Este script no emite una pregunta clínica. El bind de `fadvise-model-blob` deja disponible la misma herramienta focal autorizada para medir y reclamar páginas limpias del blob principal después de cargar.

El proyecto `m02-qwen-replica-20261228` tendrá frontend en `127.0.0.1:18081`, base propia copiada del respaldo y el volumen original de pesos verificado, reutilizado secuencialmente solo cuando E12 ya se haya detenido. Conserva presupuesto total de servicios 6144 MiB, inferencia 5632 MiB y margen de anfitrión 2048 MiB. El descriptor se crea con ventana 2048, margen 1 y plazo 39000 ms, ligados a la huella exportada.

## Secuencia cuando se libere el host

Desde el checkout `~/sircle-exp-qwen/product-e1a233bd`, configurar las variables del mismo perfil batería/pausado:

```sh
export SIRCLE_SENSOR_TEMPERATURA=/sys/class/hwmon/hwmon5/temp1_input
export SIRCLE_SENSOR_ALIMENTACION=/sys/class/power_supply/AC0/online
export SIRCLE_SENSOR_BATERIA=/sys/class/power_supply/BAT0/capacity
export SIRCLE_ALIMENTACION=bateria
export SIRCLE_REGIMEN=pausado
export SIRCLE_CALIBRACION_SHA256=
export SIRCLE_ENTORNO_CALIBRADO=m02-qwen-replica-20261228
export SIRCLE_ARCHIVO_CALIBRACION=/home/joaquin/sircle-exp-qwen/evidence/replica-lr-context-20261228/calibracion-ensayo-replica.json
export SIRCLE_PREPARADOR_VARIANTE=/home/joaquin/sircle-exp-qwen/evidence/replica-lr-context-20261228/preparar-modelo-shift-off.sh
export SIRCLE_FADVISE_TOOL=/home/joaquin/sircle-exp-qwen/evidence/cache-reclaim-20261228/fadvise
```

Crear la base nueva desde la copia consistente en un volumen propio. No reutilizar el volumen de datos de la primera corrida. Montar el volumen de pesos original solo después de confirmar que E12 detuvo sus contenedores; no copiar ni hashear sus blobs, pues el manifiesto y digest verificados identifican el modelo:

```sh
docker volume create m02-qwen-replica-20261228_sircle-datos
docker run --rm --network none \
  --mount type=volume,source=m02-qwen-replica-20261228_sircle-datos,target=/datos \
  --mount type=bind,source=/home/joaquin/sircle-exp-qwen/evidence/cache-reclaim-20261228/vector-lr-context.sqlite,target=/respaldo.sqlite,readonly \
  --entrypoint /bin/sh sircle-exp-qwen-backend:e1a233bd \
  -c 'cp /respaldo.sqlite /datos/sircle.sqlite && chmod 600 /datos/sircle.sqlite'
```

Inicializar el volumen de datos mediante el preparador ordinario y crear el descriptor vigente:

```sh
docker compose -p m02-qwen-replica-20261228 --env-file perfiles/6g.env \
  -f compose.yaml -f compose.sensores.yaml -f pruebas/capacidad/compose-6g.yaml \
  -f /home/joaquin/sircle-exp-qwen/evidence/replica-lr-context-20261228/compose-replica.yaml \
  run --rm --no-deps sqlite-init
/home/joaquin/sircle-exp-qwen/evidence/replica-lr-context-20261228/prepare-replica-descriptor.sh
export SIRCLE_CALIBRACION_SHA256=$(sha256sum "$SIRCLE_ARCHIVO_CALIBRACION" | awk '{print $1}')
```

Después de revisar el preflight 6+2, levantar solo servicios propios. El `inferencia` ejecuta los dos preflight del preparador antes del POST vacío. Cotejar el digest y contexto 2048, capturar args del runner, luego observar `/api/estado` hasta que indique `ensayo_restringido`. Sin rehash de los blobs antes de tomar las muestras.

```sh
docker compose -p m02-qwen-replica-20261228 --env-file perfiles/6g.env \
  -f compose.yaml -f compose.sensores.yaml -f pruebas/capacidad/compose-6g.yaml \
  -f /home/joaquin/sircle-exp-qwen/evidence/replica-lr-context-20261228/compose-replica.yaml \
  up -d backend frontend inferencia
```

Si el cgroup queda por encima de 95 %, confirmar que el blob principal sigue en el volumen externo esperado, que no está mapeado por runner y que sus páginas están limpias; aplicar una sola vez `docker exec m02-qwen-replica-20261228-inferencia-1 /run/sircle/fadvise-model-blob /root/.ollama/models/blobs/sha256-a9d0a3e1d8c91732a3812becd31f8d4a8ff57414903f226306069f0437e2ac50`. Registrar `memory.stat` y host PSI/RAM antes y después y esperar dos muestras válidas.

Antes de la réplica, cotejar que la base continúa en rev2 con un antecedente, reconstruir exactamente el vector de 950 de entrada y confirmar la huella `6dc0894b211e8c7a0aa5f2e4ae10cefa42610e2cceb1c95ff5ec75bdd86793b9`. Enviar una sola petición desde `127.0.0.1:18081` con texto «¿Cuándo empezaste a notar que te faltaba el aire?» y una clave de operación nueva. Medir t0 antes del POST, conservar respuesta, tokenización, traza docente y GET de persistencia. No reenviar si el acuse es incierto. Al cerrar, detener inferencia, backend y frontend del proyecto réplica.

## Perfil CPU/iGPU observado

El compose candidato fuerza `CUDA_VISIBLE_DEVICES=-1`, `GGML_VK_VISIBLE_DEVICES=-1`, `HIP_VISIBLE_DEVICES=-1`, `ROCR_VISIBLE_DEVICES=-1` y `OLLAMA_VULKAN=0`; no declara dispositivos GPU en el contenedor. Los perfiles 6+2 disponibles cambian cuotas, pero no habilitan aceleración. La réplica conserva el perfil CPU.
