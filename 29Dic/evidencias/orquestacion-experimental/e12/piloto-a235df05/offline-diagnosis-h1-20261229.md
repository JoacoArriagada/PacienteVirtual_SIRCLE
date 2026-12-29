# Offline diagnosis — E12 B `hipotesis-1`

Source evidence: `final-results.md`, `delivery/e12-b-r4-vector-da2804c763fe61fc67ee90048eec3e8a.json`, and `api-visibility-and-traces.json`. This note does not run inference, tests, builds, or services.

## Observed request and output

- The rubric criterion is `hipotesis-1`, scope `hipotesis`, and its only allowed evidence type is `turno`.
- The hypothesis title is “Dificultad respiratoria progresiva en dos días”. Its explanation says the patient reports onset two days ago and worsening today, then names the turn as support.
- The only cited turn in the vector is: `Pregunta: ¿Desde cuándo comenzó?. LR respondió: Empecé a notar que me faltaba el aire hace dos días.` It records onset; it does not record worsening today or a measured respiratory rate.
- The generated schema for H1 allowed `acierto`, `error`, `omision`, and `revision_docente`; citation `1` was the only allowed citation. This was not an enum restriction.
- Qwen returned `error`, cited turn `1`, and explained `La frase no es una medición objetiva.` It recommended measuring respiratory rate. The backend accepted and persisted the result; there was no worker, schema, or persistence failure.

## Root cause assessment

The explanation applies an objective-measurement requirement to a criterion whose rubric permits a patient-report turn. That is an evidence-type interpretation error: a turn can support what was reported, while it cannot establish an objective measurement.

The expected `acierto` is also not supported by the supplied turn. The hypothesis includes “progresiva” and “empeoramiento hoy”, but its cited source reports only that breathing difficulty began two days ago. The turn does not contradict progression; it leaves that part unlinked. Under the current system instruction, which distinguishes contradiction (`error`) from a missing link (`omision`), the captured output's `error` rationale does not establish a contradiction. The evidence does not justify forcing `acierto`; whether the intended oracle should be `omision` needs a rubric/oracle decision.

## Source and phase trace (read-only audit, 2026-12-29)

The clinical source does explicitly contain worsening: `dataset/medsp1000/mededportal_10181/scenario1/sp_actor/Case A-Asthma.md:6-7` places “Now feeling more short of breath” under “Scenario conditions initially (give only what is asked for).” This is LR's actor source and it is in the initial phase. So the clinical fact is available to the initial-phase voice when elicited; the earlier statement above is specifically about the persisted, cited turn, not the source narrative.

The configured initial fact is narrower: `backend/tests/fixtures/lr/hechos_iniciales.json:3-6` maps an onset/duration question to “Empecé a notar que me faltaba el aire hace dos días.” The trace records that fact as `fase=inicial`, `hablante=LR`, with source line 7 in `specs/001-simulacion-clinica/evidencias/h1/T012/hechos.tsv:3`; `T012/procedimiento.txt:12-17` says the test verified two initial-phase LR facts and their actor-source passages. The passage is the full source sentence, including worsening, but the generated turn response is only the onset answer. The physical E12 vector cites this turn alone (`delivery/e12-b-r4-vector-da2804c763fe61fc67ee90048eec3e8a.json`, evidence `1`; see `final-results.md`), so it still does not expose the worsening clause to the evaluator.

The `acierto` oracle is traceable to earlier evaluator fixtures: `specs/001-simulacion-clinica/evidencias/h3/T059/traza-inferencia.json:688-692` contains the same criterion and onset-only cited turn, while the student hypothesis says “hoy le cuesta más” and labels it `acierto`; `specs/001-simulacion-clinica/evidencias/revision-pull-08a90308/e12-cpu-windows.json:14-31` names the expected content “Relato con inicio hace dos días y empeoramiento hoy” and `acierto`. Those oracle fixtures state the expected judgment but do not add the missing worsening statement to the cited turn. A later captured student hypothesis in `specs/001-simulacion-clinica/evidencias/h3/T060/uno-de-cuatro.json:423-425` likewise claims worsening while citing the onset-only turn.

This narrows the issue: the underlying clinical fact is authorized in the initial source, but this specific onset question/fixture response omits it. The model's “not an objective measurement” rationale remains a category error because H1 allows a patient-report turn; however, the response itself still lacks the clause required to substantiate the `acierto` oracle. To preserve the oracle without hard-coding a label, the interaction needs a cited LR turn eliciting current progression (per the source's “give only what is asked for” instruction), or the oracle must be changed. Do not silently widen the onset answer or synthesize a turn.

## Focal proposal

1. Clarify the general evaluator instruction: honor each criterion's allowed evidence types; a turn supports reported facts, not objective measurements. Compare all clauses in a hypothesis with its cited records. Use `error` only for a contradiction and `omision` when a required link is absent. This does not prescribe `acierto` for H1.
2. If `acierto` is the intended H1 oracle, update the fixture source so the cited turn explicitly contains the worsening-today fact. Otherwise, revise the expected judgment/criterion to reflect the missing link. Do not loosen validation or hard-code a desired label.

No source files were edited while producing this diagnosis.
