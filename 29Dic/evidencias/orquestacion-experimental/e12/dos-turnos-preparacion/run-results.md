# E12 B two-turn preparation: run inventory

Source worktree: `/home/joaquin/sircle-exp-e12-omision`, base commit
`a235df05f7aa0f1bc2e0412687c1f68fc94ec187`, dirty experimental changes captured
in `source-changes.patch`. The five monitored runs used offline Cargo,
`CARGO_BUILD_JOBS=1`, effective `cpu.max=20000 100000` (20% CPU), and a stop
threshold of 92 °C. No thermal stop occurred. No physical harness, real-model
inference, image build, or service startup occurred.

## Results

| Run | Checks and outcome | Failure retained | Thermal range |
|---|---|---|---|
| `verified-test-run-20261229-01` | `hechos_lr` passed 1/1. | First integration compile failed: the integration test called private `pertinente`; fixed by keeping this assertion in the module unit test. | highest start 81 °C; no stop |
| `verified-test-run-20261229-02` | `hechos_lr` 1/1 and LR API integration 1/1 passed. | Default lib suite 51/52: the unit test's onset phrasing omitted “falta de aire”; test stimulus was corrected. | no stop |
| `verified-test-run-20261229-03` | LR focal tests passed; default lib 52/52; `e12-tabular` lib 54/54. | Initial A cota was 2814, over unchanged 2695 by 119; preserved with its export. | no stop |
| `verified-test-run-20261229-04` | LR focal tests, lib default 52/52, lib feature 54/54, and A/B cota passed. A=2685 and B=2679, both admitted under 2695. | Oracle/double attempt under tabular feature failed because legacy test helper at `tests/agente_evaluador.rs:179` expects `criterios` as an object, while the tabular request serializes a compact table. | no stop |
| `verified-test-run-20261229-05` | Legacy `dobles-m02` oracle/double check passed 1/1 for compacted A/B. | None. | 78 °C start, 47 °C end; no stop |

The failed runs are retained as evidence and are not represented as passing. The
run `-05` double validates fixture judgment/evidence references only. It does not
validate experimental tabular request formatting or the real model. The cota run
`-04` validates durable tabular request budget only, with no inference.

## Fixture review

The onset response, second-turn response, hypothesis titles, evidence references
except H1's additional evolution-turn citation, expected judgments, rubric,
validation, and budget were preserved. No oracle labels were changed. Parent
reviewed the compacted wording recorded in `fixture-compaction-review.md`:

- A H1 retains onset two days ago, worsening today, and no cause attribution.
- A H2 retains that the ECG report supports sinus origin.
- A H3 retains the measured 148/85 value and limits the interpretation to this
  measurement, without claiming sustained hypertension.
- B H2 does not add “no FA” or another new negation.
- B H4 retains LR attribution, the exact quote, its classification as a
  measurement, and its attribution to the onset turn.

The original over-budget export from run `-03` and successful A/B exports from
run `-04` remain under their run directories.
