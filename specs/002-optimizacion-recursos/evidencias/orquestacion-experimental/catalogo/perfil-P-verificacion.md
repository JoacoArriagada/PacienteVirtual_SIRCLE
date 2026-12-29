# Oferta P provisional y brechas para congelarla

## Comprobación de antecedentes

T090 no sirve como oferta P: su JSON saneado registra tres ventanas, LR y Dan solamente, 10 rápidas y 2 contextuales por actor y ventana; las preguntas están reducidas a hashes. P requiere tres actores, 36 ráfagas de tres en 900 s, y por actor 24 rápidas y 12 contextuales.

## Calendario provisional

`calendario-P-provisional.csv` contiene 108 slots: 36 tiempos 0, 25, …, 875 s; tres actores por ciclo; 24 rápidas y 12 contextuales por actor. Cada actor rota sus dos variantes rápidas existentes 12 veces cada una. La secuencia de pares está en el manifiesto: cinco semillas A/A y seis A/B en orden AB, BA, BA, AB, AB, BA. `validate_p.py` comprueba la forma, reparto, textos exactos de catálogo, antecedentes y secuencia. Es una plantilla provisional, no una oferta clínica congelada.

Las variantes rápidas son del catálogo de ensayo activo y ya se ajustaron/usaron en controles. Son tráfico público conocido para P; no son inéditas ni sirven como conjunto independiente de generalización. Se excluyen expresamente de C. Si se usa P para certificar calidad de reconocimiento, NFR-008 exige otro lote público no usado en ajuste o limitar el dictamen a carga/ruta conocida.

## Consultas contextuales públicas y cotejo de predicados

Se añadieron tres preguntas públicas derivadas solo del hecho y antecedente ya existentes:

- LR: `¿Desde cuándo tiene esa falta de aire que comentó?`; antecedente/oráculo `lr-inicio`.
- Nannu: `¿En qué lado está ese dolor de pecho que mencionó?`; antecedente/oráculo `p02-dolor`.
- Dan: `¿Qué actividad estaba haciendo cuando empezó la falta de aire que mencionó?`; antecedente/oráculo `p03-inicio`.

`verify_p_predicates.py` espeja literalmente el clasificador y los predicados de pertinencia actuales por actor y guarda sus SHA-256 en `P-predicates.json`. Sin compilar ni ejecutar Docker, las tres preguntas clasifican `SinRegla` (ruta contextual), no coinciden con variante rápida y pasan el filtro del hecho-oráculo. Esto corrige una falla de las redacciones previas: las tres empezaban con el token `y`, que el clasificador incluye en su regla de `Compuesta`; la pertinencia LR/Dan además fallaba para esas redacciones. No se modificó código del producto.

La prueba focal también confirma que `p02-dolor` acepta “duele” por sí solo: el predicado Nannu usa `any-of` entre raíces `dolor`, `duele` y `molest`. Por eso la pregunta pública incluye explícitamente “dolor”; no se alteró el predicado. Los filtros LR y Dan exigen a la vez una marca temporal y un término de respiración/referencia, y las preguntas actuales satisfacen ambos requisitos.

Cada pregunta remite a un único hecho confirmado del actor propio. Sus respuestas y hechos están en las fixtures fijadas. El seed previo usa preguntas y respuestas existentes de P01/P02/P03 y registra versión/hash de fixture. El control ligero demuestra clasificación y selección candidata prevista, no ejecuta el importador ni prueba la respuesta del runtime contextual.

T047 prueba `¿Y eso?` sin antecedentes y espera aclaración; no fundamenta estos contextos. T065 usa consultas sin intercambios previos. T042 tiene respuestas P02 con texto placeholder y no se reutiliza.

## Estado de oferta y requisitos restantes

Los conteos, rotación y calendario están listos como especificación provisional. El estado previo se prepara antes de los 900 s medidos y queda fuera de las 108 ofertas. A0/A leen una fila de turno propio reciente; B requiere además `referencias_turno` con fuente, hecho, versión, fase y hablante. Se comparan el mismo caso, bytes de fuente, ID lógico, prompt/respuesta, fase y actor. La proyección interna de candidatos difiere por brazo; no se afirma que los prompts internos sean byte a byte idénticos. El importador común debe conservar ese mapeo y el texto literal de A.

Antes de congelar P falta ejecutar el control de resolución contextual de las tres preguntas en cada brazo sobre ese seed y verificar la respuesta observable contra el oráculo. También falta fijar/hash de la oferta canónica después de ese control. La calibración física y las corridas A/A/A/B siguen como aceptación de P posterior. Las familias rápidas y contextuales quedan públicas, sin promoción a C.

## Estado de oferta y requisitos restantes

Los conteos, rotación y calendario están listos como especificación provisional. Antes de congelar P falta ejecutar y documentar el control de resolución de las tres frases contextuales con antecedente propio y el cotejo A/B de sus estados, versiones y voces. La importación debe hacer el antecedente disponible a ambos brazos bajo la misma fase, versión, hablante, pasaje y respuesta; A conserva su ruta literal. Una vez aprobado el control, se congela la oferta canónica y se guarda su hash. La calibración física queda separada y posterior.

`estado-inicial-P.json` fija un antecedente confirmado por actor con prompt/respuesta existentes, fuente/fixture y ID lógico. La preparación de ese estado queda fuera de los 900 s y se exige idéntica en cada brazo. `validate_p.py` coteja cada antecedente con la plantilla contextual del calendario. La ruta literal de A no se cambia. Se requiere que el harness use el importador de ensayo común y conserve esas equivalencias al comparar.
