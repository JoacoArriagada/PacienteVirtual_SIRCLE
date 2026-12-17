#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
if test -r /sys/class/power_supply/AC0/online &&
   test -r /sys/class/power_supply/BAT0/capacity &&
   test "$(cat /sys/class/power_supply/AC0/online)" -eq 0 &&
   test "$(cat /sys/class/power_supply/BAT0/capacity)" -le 20
then
    printf '%s
' 'Conversaciones suspendidas por margen de batería.'
    exit 2
fi
project=sircle-rend26-8g-conversaciones
export LAB_SLOTS=1
export LAB_CACHE=256
export LAB_KV=f16
compose() {
    docker compose -p "$project" -f configuracion/compose.yaml -f configuracion/backend-vigente.yaml \
        -f configuracion/8g.yaml -f configuracion/perfil.yaml "$@"
}
compose config > bruto/compose-conversaciones.yaml
compose up -d --no-build --pull never
status=0
python3 -u banco/conversaciones.py "$project" bruto/conversaciones || status=$?
compose down
test "$status" = 0 || exit "$status"
