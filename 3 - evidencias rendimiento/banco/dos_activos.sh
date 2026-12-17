#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
project=sircle-rend26-8g-e07-ac2
prior=bruto/resistencia-pausada
limit=700
while test ! -s "$prior/integridad.jsonl" || test ! -s "$prior/inferencia.log" ||
      test -n "$(docker ps -q --filter "label=com.docker.compose.project=$project")"
do
    limit=$((limit-1))
    test "$limit" -gt 0 || exit 2
    sleep 10
done
python3 -c 'import json; from pathlib import Path; import sys
p=Path(sys.argv[1])
done=json.loads(p.joinpath("termino.jsonl").read_text())
assert not done["interrupted"] and not done["safety"]
assert 3600 not in done["remaining_checkpoints"]
assert not any(json.loads(l)["alarms"] for l in p.joinpath("recursos.jsonl").read_text().splitlines())
v=next(json.loads(l) for l in p.joinpath("resumen.jsonl").read_text().splitlines() if json.loads(l)["phase"]=="E07-pausada-corte-3600")
assert v["p_s"][1] <= 40 and v["http"].get("201",0) >= .95*v["n"] and v["crossed"] == 0
rows=[json.loads(l) for l in p.joinpath("turnos.jsonl").read_text().splitlines()]
t=min(r["start"] for r in rows)
eligible=[r for r in rows if r["start"] < t+3600]
quality=sum(((r.get("trace") or {}).get("hecho") or {}).get("id")==r["expected"] for r in eligible)
assert quality >= .95*len(eligible)' "$prior"
line=$(cat /sys/class/power_supply/AC0/online)
capacity=$(cat /sys/class/power_supply/BAT0/capacity)
profile=configuracion/cpu-eficiencia-2h.yaml
if test "$line" -eq 0
then
    test "$capacity" -ge 28 || exit 3
    profile=configuracion/cpu-bateria.yaml
fi
export LAB_SLOTS=1
export LAB_CACHE=256
export LAB_KV=f16
compose() {
    docker compose -p "$project" -f configuracion/compose.yaml -f configuracion/backend-vigente.yaml \
        -f configuracion/8g.yaml -f configuracion/perfil.yaml -f "$profile" "$@"
}
compose up -d --no-build --pull never
status=0
python3 -u banco/dos_activos.py "$project" bruto/dos-activos || status=$?
compose down
exit "$status"
