#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
timeout=480
while test ! -s bruto/resistencia-3600/integridad.jsonl ||
      test ! -s bruto/resistencia-3600/inferencia.log ||
      test -n "$(docker ps --quiet --filter label=com.docker.compose.project=sircle-rend26-8g-e07)"
do
    timeout=$((timeout - 1))
    test "$timeout" -gt 0 || exit 1
    sleep 10
done
python3 -c 'import json; from pathlib import Path; p=Path("bruto/resistencia-3600")
v=[json.loads(line) for line in (p/"recursos.jsonl").read_text().splitlines()]
assert not any(s["alarms"] for s in v)
a=json.loads((p/"integridad.jsonl").read_text()); assert not a["missing_or_wrong"] and not a["fk"] and a["integrity"]==[["ok"]]'
exec sh banco/conversaciones.sh
