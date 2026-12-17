#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
for slots in 1 2 4; do
    proyecto="sircle-rend26-8g-p$slots"
    export LAB_SLOTS="$slots"
    export LAB_CACHE=256
    export LAB_KV=f16
    compose() {
        docker compose -p "$proyecto" -f configuracion/compose.yaml \
            -f configuracion/backend-vigente.yaml -f configuracion/8g.yaml \
            -f configuracion/perfil.yaml "$@"
    }
    compose config > "bruto/compose-perfil-$slots.yaml"
    compose up -d --no-build --pull never
    status=0
    python3 -u banco/campana.py "$proyecto" "bruto/perfil-$slots" perfiles --slots "$slots" || status=$?
    compose down
    test "$status" = 0 || exit "$status"
done
