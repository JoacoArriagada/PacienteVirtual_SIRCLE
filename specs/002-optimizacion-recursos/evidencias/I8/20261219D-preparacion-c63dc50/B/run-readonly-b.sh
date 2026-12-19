#!/bin/sh
set -eu
E=/workspace/specs/002-optimizacion-recursos/evidencias/I8/20261219D-preparacion-c63dc50/B
DB="/d-data/lectura.sqlite"
LOG="$E/axum.log"
OUT="$E/resultado.json"
rm -f "$DB" "$DB-shm" "$DB-wal" "$LOG" "$OUT"
/cargo-target/debug/sircle preparar --db "$DB" --fuentes /workspace/datos --rubrica-ensayo > "$E/preparacion.log" 2>&1
SIRCLE_CATALOGO_ENSAYO=1 OLLAMA_URL=http://127.0.0.1:39997 /cargo-target/debug/sircle servir --direccion 127.0.0.1:18088 --db "$DB" > "$LOG" 2>&1 &
SERVER=$!
trap 'kill "$SERVER" 2>/dev/null || true; wait "$SERVER" 2>/dev/null || true' EXIT
READY=0
for i in $(seq 1 40); do
  if /opt/node24/node -e 'fetch("http://127.0.0.1:18088/api/estado").then(r=>process.exit(r.ok?0:1)).catch(()=>process.exit(1))'; then READY=1; break; fi
  sleep 0.25
done
test "$READY" = 1
/opt/node24/node /workspace/pruebas/capacidad/sesiones_abiertas.ts --modulo m02 --lectura-pura --usuarios 100 --url http://127.0.0.1:18088 --base "$DB" --salida "$OUT" --log "$LOG" --espera-http 5
