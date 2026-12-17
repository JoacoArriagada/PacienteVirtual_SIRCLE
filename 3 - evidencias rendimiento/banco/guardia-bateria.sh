#!/bin/sh
set -eu
while test ! -s bruto/resistencia-3600/integridad.jsonl
do
    capacity=$(cat /sys/class/power_supply/BAT0/capacity)
    online=$(cat /sys/class/power_supply/AC0/online)
    if test "$online" -eq 0 && test "$capacity" -le 12
    then
        printf '%s batería=%s conexión=%s razón=reserva_del_anfitrión\n' \
            "$(date -Ins)" "$capacity" "$online" > bruto/energia-parada.txt
        pid=$(pgrep -u "$(id -u)" -f '^python3 -u banco/campana.py sircle-rend26-8g-e07 bruto/resistencia-3600 resistencia --duration 3600$' || true)
        if test -n "$pid"
        then
            kill -INT "$pid"
            for i in 1 2 3 4 5 6 7 8
            do
                test -s bruto/resistencia-3600/integridad.jsonl && exit 0
                sleep 2
            done
        fi
        docker stop -t 3 sircle-rend26-8g-e07-inferencia-1
        exit 0
    fi
    sleep 10
done
