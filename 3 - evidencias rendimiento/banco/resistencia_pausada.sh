#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
line=$(cat /sys/class/power_supply/AC0/online)
capacity=$(cat /sys/class/power_supply/BAT0/capacity)
profile=configuracion/cpu-eficiencia-2h.yaml
if test "$line" -eq 0
then
    test "$capacity" -ge 60 || exit 2
    profile=configuracion/cpu-bateria.yaml
fi
printf '%s alimentación=%s batería=%s perfil=%s
' "$(date -Ins)" "$line" "$capacity" "$profile" > bruto/pauta-energetica.txt
project=${LAB_PROJECT:-sircle-rend26-8g-e07-ac2}
prior=${LAB_PRIOR:-bruto/resistencia-ac2}
out=${LAB_OUT:-bruto/resistencia-pausada}
export LAB_SLOTS=1
export LAB_CACHE=256
export LAB_KV=f16
compose() {
    docker compose -p "$project" -f configuracion/compose.yaml -f configuracion/backend-vigente.yaml \
        -f configuracion/8g.yaml -f configuracion/perfil.yaml -f "$profile" "$@"
}
compose up -d --no-build --pull never
status=0
python3 -u banco/resistencia_pausada.py "$project" "$out" "$prior" || status=$?
compose down
exit "$status"
