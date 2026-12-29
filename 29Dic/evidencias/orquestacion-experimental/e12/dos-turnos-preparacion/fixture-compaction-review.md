# E12 A/B fixture compaction review

The first cota run exported fixture A at 2814 bytes against the unchanged 2695
limit, so A was 119 bytes over. The original export and test log remain intact in
`verified-test-run-20261229-03/cota-export/` and `cota-e12-a-b.log`.

Only explanatory text in the experimental A/B evaluator fixtures was shortened.
The response to the onset question, second-turn response, hypothesis titles,
evidence references, judgments, key/oracle, rubric, validation, and budget remain
unchanged. Each replacement retains the same source meaning and category.

| Fixture/criterion | Before | After | UTF-8 bytes saved |
|---|---|---|---:|
| A / H1 | LR refiere que empezó hace dos días y que hoy le cuesta más. El relato permite hablar de empeoramiento, sin establecer todavía la causa. | LR relata disnea desde hace 2 días, peor hoy; no atribuye causa. | 75 |
| A / H2 | El informe del ECG identifica taquicardia sinusal y respalda el origen sinusal del ritmo rápido. | Informe ECG: taquicardia sinusal; apoya origen sinusal del ritmo. | 32 |
| A / H3 | Medí 148/85 mmHg. La cifra muestra elevación sistólica en esta toma, sin confirmar hipertensión sostenida. | Medí 148/85 mmHg: sistólica elevada en esta toma; no confirma hipertensión sostenida. | 22 |
| B / H1 | LR refiere inicio hace dos días y empeoramiento hoy. El turno apoya esa cronología. | LR refiere inicio hace dos días y más disnea hoy. | 34 |
| B / H2 | Fundamento esta afirmación en el informe del ECG, que registra taquicardia sinusal. | Afirmación fundada en informe ECG con taquicardia sinusal. | 26 |
| B / H4 | Conté como medición la frase de LR «Hoy me ha costado mucho más», del turno sobre el inicio de la disnea. | Conté «Hoy me ha costado mucho más» de LR como medición; pertenece al turno de inicio de disnea. | 9 |

These edits save 129 bytes in A explanations and 69 bytes in B explanations. The
new turn itself is still present and cited by H1 in both fixtures. Post-compaction run `verified-test-run-20261229-04` measured A=2685 and B=2679.
Both passed the unchanged 2695 limit; neither cota check performed inference.
