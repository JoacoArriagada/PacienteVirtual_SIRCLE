# Verification results

All listed test commands ran offline with `CARGO_BUILD_JOBS=1`, effective
`cpu.max=20000 100000` (20% CPU), and a hard thermal stop at 92 °C. Individual
logs, summaries, preflight records, and temperature samples are preserved under
`verified-test-run-20261229-01` through `-05`.

## Focal source and turn provenance

From `/home/joaquin/sircle-exp-e12-omision/backend`:

```sh
CARGO_BUILD_JOBS=1 cargo test --locked --offline --test hechos_lr -- --nocapture
CARGO_BUILD_JOBS=1 cargo test --locked --offline --test agente_lr obtiene_empeoramiento_en_turno_separado_y_preserva_el_turno_de_inicio -- --exact --nocapture
```

These verify the unchanged onset reply and a separate LR initial-phase turn whose
trace resolves to actor line 7. They use in-process fixtures and do not start a
service or call Qwen.

## Evaluator schema and suites

```sh
CARGO_BUILD_JOBS=1 cargo test --locked --offline --lib
CARGO_BUILD_JOBS=1 cargo test --locked --offline --lib --features e12-tabular-experimental
```

The new evaluator schema tests assert that a hypothesis can cite both distinct
turns, with unique IDs, under both legacy and experimental citation schemas.
The A/B fixtures in `backend/tests/fixtures/evaluacion/` now each supply both
turns to H1; the judgment key and named oracle record remain unchanged.

## A/B fixture budget

Set `SIRCLE_E12_FIXTURE_EXPORT_DIR` to a new private absolute directory with mode
0700, then run from `backend/`:

```sh
CARGO_BUILD_JOBS=1 cargo test --locked --offline --features 'dobles-m02 e12-tabular-experimental' --test agente_evaluador exporta_cotas_de_fixtures_e12_a_y_b_sin_inferencia -- --exact --nocapture
```

The test reconstructs each durable A/B vector from a read-only database copy and
uses the fixed template bound: context 4096, output reserve 1400, margin 1, entry
limit 2695. Expected: both A and B are admitted under 2695, no inference. If either
exceeds the limit, report it; do not raise the limit or reduce validation. The
additional compact turn is likely to raise both previous bounds (2654/2587), so
capture exact exported bounds before preparing any physical run.

The oracle/double comparison passed in run `-05`, a legacy-only invocation with
`--features dobles-m02`. It checks fixture judgments and evidence references
against compacted wording. It does not verify tabular request formatting or
behavior of the real model. The `-04` oracle attempt using the tabular feature
failed in the legacy test helper because it reads `criterios` as an object while
the tabular request serializes a compact table. This is a test-helper format
mismatch, not a product or fixture judgment failure. The tabular cota test checks
only its durable request and budget.

No physical harness invocation, real model inference, service startup, or image
build was performed.
