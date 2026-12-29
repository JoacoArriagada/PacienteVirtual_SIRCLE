#!/bin/sh
set -eu

: "${SIRCLE_M02_FICTITIOUS_DB:?set this to a private copy of the synthetic SQLite backup}"
backend_dir=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_M02_6g_5632_20261224/backend/target}"
cd "$backend_dir"
cargo test --lib modules::entrevista::ollama::tests::exporta_huella_y_cota_offline_de_pregunta_lr_exacta -- --ignored --nocapture
