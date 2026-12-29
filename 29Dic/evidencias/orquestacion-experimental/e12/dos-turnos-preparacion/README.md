# E12 B with separate onset and progression turns

Prepared offline on 2026-12-29. This directory contains a prospective harness and
fixture only; neither has been executed and no service was started.

The source worktree `/home/joaquin/sircle-exp-e12-omision` adds a third LR initial
fact, `lr-evolucion-disnea`, from the actor's line 7, plus its exact approved
suggestion. It leaves the existing onset answer and suggestion unchanged. The
follow-up is a separate literal suggestion, not a generated paraphrase. It checks
the resulting turn's actor/phase/source trace and maps both separate turn
IDs into H1's existing `registros` field. `clave`, expected judgment, hypothesis
wording, and rubric are unchanged.

Before a later physical run, rebuild and identify the backend from the modified
source worktree, point `SIRCLE_R4_RUN_DIR` to a new empty attempt directory, and
complete the normal preflight and authorization process. The script retains the
existing `SIRCLE_R4_ENABLE_PHYSICAL=YES` guard. Do not reuse an earlier attempt.

Files:

- `driver-e12b-two-turns.py`: copy of the guarded R5 driver with one source-backed
  follow-up turn and provenance assertions.
- `one_of_four_two_turns.json`: copy of the B fixture; H1 references both turns.
- `run-verified-tests.py`: sequential offline cargo runner with `--cpus=0.2`,
  `CARGO_BUILD_JOBS=1`, effective-quota preflight, and a 92 °C stop.
- `verification-plan.md`: exact test commands and cota invariants.
- `fixture-compaction-review.md`: exact A/B explanation edits and preserved fields.

The fixture key still expects H1 `acierto` with the onset record as its named
oracle record. The added turn supplies the progression clause as evidence; the
oracle was not changed.
