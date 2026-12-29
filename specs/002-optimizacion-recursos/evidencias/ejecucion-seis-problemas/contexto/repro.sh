#!/bin/sh
set -eu

backend_dir=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_M02_6g_5632_20261224/backend/target}"
cd "$backend_dir"
cargo test --lib shared::contexto::tests::proyecta_referencias_lejanas_tras_concesion_y_alcance_vigentes -- --nocapture
