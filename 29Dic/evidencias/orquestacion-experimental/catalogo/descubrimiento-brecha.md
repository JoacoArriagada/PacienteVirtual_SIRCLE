# Búsqueda de siete intenciones independientes

## Resultado en guiones autorizados

Se inspeccionaron únicamente los guiones de actor P01 (LR), P02 (Nannu/familiar) y P03 (Dan) que ya respaldan el inventario, y el guion de actor Nanu incluido en MedSP1000/T005, que es el mismo P02. La comparación por línea completa encontró:

- P01: el material de entrevista de líneas 7–17 ya está repartido entre los objetivos del inventario. La línea 5 es triage, la 18 contiene observaciones y 20–22 son progresión condicional/tardía. No son siete respuestas iniciales nuevas.
- P02: línea 5 y la tabla médica posterior ya originan los candidatos P02 de las 61 anclas. No se añadió una segunda etiqueta para los mismos hechos.
- P03: línea 13 (tratamiento en ruta) queda duplicada con el candidato C51 de eficacia de broncodilatador y no demuestra respuesta; líneas 29–37 ya están en las 61 anclas.

Por tanto, las fuentes clínicas de actor autorizadas revisadas no producen siete hechos independientes fuera de las 61 anclas. Las 61 anclas se verifican; siguen siendo 43 claves preliminares, no 61 objetivos.

## Lote técnico disponible

`lote-fuerte-7.tsv` selecciona siete hechos de LR en líneas 8–13. Son targets distintos y single-fact a nivel técnico. La fuente fija hablante potencial LR, fase inicial y la polaridad/temporalidad (cuando aplica). Este lote es trabajo de adjudicación para siete de los 43 objetivos existentes; no aumenta 43 a 50. Sus oráculos son extracción fiel del pasaje, no respuestas clínicas aprobadas.

El importador de ensayo puede registrar el dato común con hecho, voz, condición, respuesta, fuente/revisión, fase y pasaje desde `HechoEnsayo`. Esa compatibilidad es estructural. Las siete filas todavía necesitarían respuesta española revisada y seeding común A/B; no se ejecutó el importador ni se modificó la lógica literal de A.

## Única fuente adicional de texto de entrevista en el checkout

`datos/adaptaciones/lr/entrevista-lr.json` es una adaptación de proyecto. `procedencia.md` advierte una discrepancia clínica con el guion de actor en signos vitales y solicita acuerdo docente antes de elegir versión. En consecuencia no se consideró un guion de actor independiente y no se sumó al catálogo.

Entre sus respuestas, “opresión torácica/descripción respiratoria” y “movimiento/habla empeoran; sentarse alivia” podrían constituir objetivos candidatos distintos; sibilancias también podría ser un hecho asociado. Su oráculo literal vive en el JSON copiado en `sources/authorized/entrevista-lr.json`. Se conservan como candidatos subordinados a revisión del profesor, no como objetivos aprobados. El polvo contextual, la tos, la fiebre, la atención previa y el inhalador se solapan con targets del inventario o requieren separar desconocido/negativo. Preferencia de pausas, temor y expectativa son comunicación/afecto y no se cuentan como hechos clínicos de esta colección.

## Decisión necesaria para cerrar el déficit

Un docente/propietario clínico debe resolver por escrito una de estas opciones: (a) autorizar el JSON LR como versión clínica vigente, con pasajes y respuestas concretos, y aprobar por lo menos siete intenciones independientes no redundantes; o (b) aportar otro guion de paciente estandarizado ya autorizado, con actor, fase y respuestas explícitas suficientes para siete intenciones nuevas. Un evaluator, environment controller, observación de triage, paráfrasis del mismo objetivo o una negación/tiempo diferente no satisface ese requisito.
