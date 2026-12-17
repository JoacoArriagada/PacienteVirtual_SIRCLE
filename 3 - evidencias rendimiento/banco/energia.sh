#!/bin/sh
set -eu
printf '%s\n' 'timestamp,ac_online,battery_percent,status,power_microwatt,freq_max_khz' 
while :
do
    printf '%s,%s,%s,%s,%s,%s\n' "$(date -Ins)" \
        "$(cat /sys/class/power_supply/AC0/online)" \
        "$(cat /sys/class/power_supply/BAT0/capacity)" \
        "$(cat /sys/class/power_supply/BAT0/status)" \
        "$(cat /sys/class/power_supply/BAT0/power_now)" \
        "$(cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_max_freq)"
    test -f bruto/resistencia-3600/integridad.jsonl && exit 0
    sleep 20
done
