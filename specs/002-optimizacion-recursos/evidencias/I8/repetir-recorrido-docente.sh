#!/usr/bin/env bash
set -euo pipefail

# Ejecutar desde un clon limpio; el destino debe estar fuera del clon.
raiz=$(git rev-parse --show-toplevel)
cd "$raiz"
destino=${1:?Indicar directorio de salida absoluto fuera del clon}
: "${SIRCLE_CHROMIUM:?Indicar ruta absoluta al Chromium de Playwright}"
[[ "$destino" = /* && "$destino" != "$raiz"/* ]] || { echo 'Destino debe estar fuera del clon' >&2; exit 2; }
[[ -z $(git status --porcelain --untracked-files=all) ]] || { echo 'El clon debe estar limpio' >&2; exit 2; }
[[ -x "$SIRCLE_CHROMIUM" ]] || { echo 'Chromium no es ejecutable' >&2; exit 2; }
[[ ! -e "$destino" ]] || { echo 'El destino ya existe' >&2; exit 2; }
python3 - <<'PY'
import socket
for puerto in (8080, 8081):
    with socket.socket() as s:
        s.bind(("127.0.0.1", puerto))
PY
mkdir -p "$destino"
temporal=$(mktemp -d "${TMPDIR:-/tmp}/m02-docente.XXXXXXXX")
api_pid=''
web_pid=''
limpiar() {
  [[ -z "$web_pid" ]] || kill "$web_pid" 2>/dev/null || true
  [[ -z "$api_pid" ]] || kill -INT "$api_pid" 2>/dev/null || true
  [[ -z "$web_pid" ]] || wait "$web_pid" 2>/dev/null || true
  [[ -z "$api_pid" ]] || wait "$api_pid" 2>/dev/null || true
  rm -rf "$temporal"
}
trap limpiar EXIT
sha=$(git rev-parse HEAD)
export CCACHE_DISABLE=1
cargo build --offline --locked --manifest-path backend/Cargo.toml --bin sircle >"$temporal/build.log" 2>&1
SIRCLE_T062_DB="$temporal/seed.sqlite" cargo test --offline --locked --manifest-path backend/Cargo.toml --features dobles-m02 --test agente_evaluador rectifica_con_motivo_y_reproduce_desglose_de_v1_despues_de_v2 -- --exact >"$temporal/seed.log" 2>&1
npm --prefix frontend run build >"$temporal/frontend-build.log" 2>&1
backend/target/debug/sircle servir --db "$temporal/seed.sqlite" --direccion 127.0.0.1:8081 >"$temporal/api.log" 2>&1 &
api_pid=$!
(cd frontend && node scripts/dev-integrado.mjs) >"$temporal/web.log" 2>&1 &
web_pid=$!
for intento in {1..40}; do
  if curl --silent --fail http://127.0.0.1:8080/ >/dev/null; then break; fi
  sleep 0.25
done
kill -0 "$api_pid"
kill -0 "$web_pid"
(cd frontend && M02_CANDIDATE_SHA="$sha" node scripts/verificar-revision-docente.mjs "$temporal/navegador") >"$temporal/navegador.log" 2>&1
python3 - "$temporal/navegador/navegador.json" "$destino/resultados.json" "$sha" <<'PY'
import json
import sys
from pathlib import Path

entrada = json.loads(Path(sys.argv[1]).read_text())
salida = {
    "sha_producto": sys.argv[3],
    "entrada": entrada["entrada"],
    "rectificacion": {k: entrada["rectificacion"][k] for k in ("http", "anterior", "revision", "total_centesimas")},
    "publicacion": {k: entrada["publicacion"][k] for k in ("http", "revision")},
    "acceso_ajeno": entrada["acceso_ajeno"],
    "reactivacion_backend_real": entrada["reactivacion_backend_real"],
    "reactivacion_ui_fixture": {k: entrada["reactivacion_ui_fixture"][k] for k in ("replay_http", "replay_cuerpo_distinto_http", "competencia")},
    "post": "bloqueado mientras pendiente y visible después de omitir",
    "limites": "doble de evaluación en seed; reactivación positiva UI mediante fixture; sin Qwen real",
}
Path(sys.argv[2]).write_text(json.dumps(salida, indent=2, ensure_ascii=False) + "\n")
PY
{
  git rev-parse HEAD
  sha256sum backend/target/debug/sircle backend/src/modules/evaluacion/revisiones.rs frontend/scripts/verificar-revision-docente.mjs
  node --version
  "$SIRCLE_CHROMIUM" --version
} >"$destino/manifiesto.txt"
(cd "$destino" && sha256sum resultados.json manifiesto.txt > SHA256SUMS)
echo "Resultado saneado en $destino"
