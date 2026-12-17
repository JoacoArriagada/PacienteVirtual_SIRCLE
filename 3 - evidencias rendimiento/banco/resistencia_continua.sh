#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
attempts=30
while test "$(cat /sys/class/power_supply/AC0/online)" != 1
do
    attempts=$((attempts - 1))
    test "$attempts" -gt 0 || exit 2
    sleep 5
done
project=sircle-rend26-8g-e07-ac2
export LAB_SLOTS=1
export LAB_CACHE=256
export LAB_KV=f16
compose() {
    docker compose -p "$project" -f configuracion/compose.yaml -f configuracion/backend-vigente.yaml \
        -f configuracion/8g.yaml -f configuracion/perfil.yaml -f configuracion/cpu-eficiencia-2h.yaml "$@"
}
date -Ins > bruto/inicio-conectado-ac2.txt
cat /sys/class/power_supply/AC0/online /sys/class/power_supply/BAT0/capacity >> bruto/inicio-conectado-ac2.txt
compose config > bruto/compose-resistencia-ac2.yaml
compose up -d --no-build --pull never
status=0
python3 -u banco/resistencia_continua.py "$project" bruto/resistencia-ac2 --duration 3600 || status=$?
compose down
exit "$status"
