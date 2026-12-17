#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
base() {
    docker compose -p sircle-rend26-8g -f configuracion/compose.yaml \
        -f configuracion/backend-vigente.yaml -f configuracion/8g.yaml "$@"
}
docker start sircle-rend26-8g-backend-1
python3 banco/evaluacion.py sircle-rend26-8g bruto/resultado-evaluacion bruto/mezcla/evaluacion-docente.jsonl bruto/contexto/intentos.jsonl
python3 banco/fallo_cliente.py sircle-rend26-8g bruto/timeout-cliente
python3 banco/conectados.py sircle-rend26-8g bruto/conectados
base down
sh banco/perfiles.sh
project=sircle-rend26-8g-e07
export LAB_SLOTS=1
export LAB_CACHE=256
export LAB_KV=f16
compose() {
    docker compose -p "$project" -f configuracion/compose.yaml -f configuracion/backend-vigente.yaml \
        -f configuracion/8g.yaml -f configuracion/perfil.yaml "$@"
}
compose up -d --no-build --pull never
compose run --rm --no-deps -T --entrypoint /bin/sh sqlite-init -ec '
    for key in memory.max memory.swap.max memory.current memory.events; do
        echo "$key"; cat "/sys/fs/cgroup/$key"
    done
    sircle preparar --db /tmp/sircle-init-verificacion.sqlite --fuentes /datos --rubrica-ensayo
    echo "memory.peak"; cat /sys/fs/cgroup/memory.peak
' > bruto/sqlite-init-cgroup-activo.txt
status=0
python3 -u banco/campana.py "$project" bruto/resistencia-3600 resistencia --duration 3600 || status=$?
compose down
test "$status" = 0 || exit "$status"
python3 banco/resumir.py bruto
