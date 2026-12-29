# R5 categorical validation telemetry — attempt C1

Date: 2026-12-29. This is an offline source build and fixture test from the cited commit. It does not start the backend, Docker, Ollama, or a physical inference run.

## Source and build isolation

- Source commit: `ac3bf20d7bb4a3bcfc9144c5177b1c80342c1ed7`
- Tag: `e12-telemetria-r5-20261229`
- Source worktree: `/home/joaquin/sircle-exp-e12-telemetry` (detached, clean)
- Separate Cargo target: `/home/joaquin/sircle-exp-qwen/build/e12-telemetry-r5-ac3bf20d`
- Binary: `/home/joaquin/sircle-exp-qwen/build/e12-telemetry-r5-ac3bf20d/debug/sircle`

## Diagnosis from captured B2 evidence

B2 records `SIRCLE_INFERENCIA_EVALUACION` before `resultado_controlado`. That confirms the authorized worker response passed dispatch-budget cotejo and host interpretation. No `persistencia_borrador_evaluacion` event follows; the subsequent SQLite write/commit belongs to operation reconciliation. The remaining application boundary is `criterios::aplicar`, including `perfil::validar_borrador`.

The patch assigns fixed safe categories to each validation rejection in criteria and profile checks. It preserves each predicate and failure path. Arbitrary worker text still maps to `error_trabajador`; no model or clinical response text is recorded.

The fixture `borrador_rechaza_citas_duplicadas_y_tipos_no_permitidos` drives the real `criterios::aplicar` duplicate and disallowed-type guards and checks their categorical errors.

## Commands and results

- `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/home/joaquin/sircle-exp-qwen/build/e12-telemetry-r5-ac3bf20d cargo test --locked --offline --lib` — **48 passed**.
- `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/home/joaquin/sircle-exp-qwen/build/e12-telemetry-r5-ac3bf20d cargo test --locked --offline --lib --features e12-tabular-experimental` — **50 passed**.
- `CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/home/joaquin/sircle-exp-qwen/build/e12-telemetry-r5-ac3bf20d cargo build --locked --offline --bin sircle --features e12-tabular-experimental` — **built**.

Both unit suites include the IPC second-response rejection and the HTTP body limit test (`limita_cuerpos_http_con_y_sin_longitud_antes_de_deserializar`).

See the three `unit-*.log` / `build-*.log` files and `SHA256SUMS` for captured outputs and hashes.

## Docker and exporter identities

- Docker image tag: `sircle-exp-qwen-backend:e12-telemetria-r5-ac3bf20d`
- Image ID: `sha256:6a3a992824cc3b1ef0494ed90087bc3a50f5e71d7135564fcd3ab85f91392f1a`
- OCI revision label: `ac3bf20d7bb4a3bcfc9144c5177b1c80342c1ed7`
- OCI version label: `e12-telemetria-r5-20261229`
- Docker command: `DOCKER_BUILDKIT=1 docker build --pull --build-arg CARGO_BUILD_JOBS=2 --label org.opencontainers.image.revision=ac3bf20d7bb4a3bcfc9144c5177b1c80342c1ed7 --label org.opencontainers.image.version=e12-telemetria-r5-20261229 --file backend/Dockerfile.e12-tabular-experimental --tag sircle-exp-qwen-backend:e12-telemetria-r5-ac3bf20d .`
- Release image build completed. No container was started.
- Exporter compile command: `CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/home/joaquin/sircle-exp-qwen/build/e12-telemetry-r5-ac3bf20d cargo test --locked --offline --features 'dobles-m02 e12-tabular-experimental' --test e12_vector_export --no-run -j 2`.
- Exporter test binary: `/home/joaquin/sircle-exp-qwen/build/e12-telemetry-r5-ac3bf20d/debug/build/sircle/1f65bb96062c079e/out/e12_vector_export-1f65bb96062c079e`.
- The exporter was compiled only; it was not run and it did not read any SQLite copy or export data.
- `identidad.json` records the complete identities and exporter checksum.
