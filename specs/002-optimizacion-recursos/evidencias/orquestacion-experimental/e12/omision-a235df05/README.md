# E12 decision-omission fix — attempt D1

Date: 2026-12-29. No physical inference was run for this attempt. No application service was started.

## Source

- Branch: `experimental/e12-omision-decisiones`
- Commit: `a235df05f7aa0f1bc2e0412687c1f68fc94ec187`
- Tag: `e12-omision-decisiones-20261229`
- Worktree: `/home/joaquin/sircle-exp-e12-omision` (clean at commit)

`Evaluar.ambitos` is populated from the loaded approved rubric's `ctx.rubrica.criterios`, preserving the rubric's typed `Ambito`. The schema removes `omision` only when the criterion is in `Decisiones`, its allowed sources contain both `Orden` and `Informe`, and the input contains both types. A missing type or another criterion scope leaves the prior enum intact. If the same guard applies while the hypothesis foundation is missing, the schema keeps `revision_docente` available.

## Tests and budget fixtures

- `unit-default.log`: `cargo test --locked --offline --lib`, **49 passed**. Includes the focal enum test for complete decision evidence, missing report, non-decision scope with both evidence types, and missing hypothesis foundation.
- `unit-e12-tabular-experimental.log`: same suite with `e12-tabular-experimental`, **51 passed**.
- `cotas-e12-fixtures.log`: A/B fixture budget test, **1 passed**, no generation. Exported fixture budgets are 2654 and 2587 bytes under the unchanged 2695 byte entry limit (4096 context, 1400 output reserve, margin 1).
- The two fixture JSONs and read-only SQLite copies are in `fixtures/` with directory mode 0700.

## Release binary, image, exporter

- Release binary was built with Rust 1.100, locked dependencies, offline mode, only `e12-tabular-experimental`, `CARGO_BUILD_JOBS=1`. The compiler container used `--cpus=0.5`; `release-compile-cpuhalf.log` records effective cgroup quota `50000 100000`. The build log ends in `Finished release profile`; the binary SHA-256 is `3db18e4e29351d5cece0f26f4c63057a838033e26dcf52e1a22bd4095df901ec`.
- The direct final Dockerfile build was cancelled at the 93 °C thermal threshold; see `docker-build-j1.log`. The capped release binary was copied into an overlay based on `sircle-exp-qwen-backend:e12-telemetria-r5-ac3bf20d` (the runtime image built from the experimental Dockerfile). The overlay build used `--network=none` and did not start a container.
- Final image: `sircle-exp-qwen-backend:e12-omision-a235df05`, ID `sha256:5fb1402d28c840f4ad4a3b3994c02c6078b9f35353d7e4232bbb4f5e56eba3ce`. OCI revision label is the full source SHA; OCI version label is `e12-omision-decisiones-20261229`. `image-overlay.log` records the base image ID and copy step.
- Exporter was precompiled offline, with `dobles-m02 e12-tabular-experimental`, `--no-run -j1`; it was not executed. Binary: `/home/joaquin/sircle-exp-qwen/build/e12-omision-a235df05/artifacts/e12_vector_export-a235df05`, SHA-256 `a828ae0c0d91989148ef18baf7e4bc751bac2d58acccb44b6b75618254189c2c`.

`identidad.json` and `SHA256SUMS` record artifact identities. No application container or service is running.
