# T139 · auditoría de la correlación con trazas históricas

Fecha: 2026-12-24. Revisión examinada: `2903c13fe2b00e09bac37c3e9711b9ca56cc2597`, árbol `97fb2b87b596b449fab12588abe9c89bf00fcbd2`. La auditoría fue de archivos preservados y metadatos. No inició servicios, no usó el host de 8 GiB y no ejecutó pruebas.

## Fuentes cotejadas

- Revisión ciega custodiada en `.git/flujo-m02/revision-ciega/d46783e4a95e5b679a9c7331948107378ab62c1fdd4e8f1cd1b4a74ce4774766.csv`. Tiene campos `caso`, pregunta, respuesta observada y criterios, con referencias V01–V17. No tiene un campo de identificador de operación.
- Diagnóstico sanitizado `I8/20261219-T139-preparacion/datos/diagnosticos.csv`, SHA-256 `b1136485b7afc13f8614b98d49c80a65dc67178a7e63475af124e2af7de3c8ac`. Conserva los 17 V, dimensión, aceptación o descarte, hecho, familia, fuente y motivo. Declara como revisión de origen `a61cf8d9b5aa6eb1e96c0d57ca8eb1da74d569f5c8ba717248779efcf79fa188`, diferente del SHA `d46783e4...` de la única hoja custodiada presente.
- Rutas I4 `I4/20261219-validacion-fuera-de-c/datos/rutas.csv`. Mapea V a brazo, ordinal de control, ruta y estado HTTP. El ordinal no es un `operacion_id`.
- Replay I8 `I8/20261221-T139-replay/datos/correlacion-replay.csv`, SHA-256 `37366fd5ef924d4c0bc1ef7017715b43a74a3c22cfacecac00a1044dc8b041db`. Cada V se asocia a un `operacion_id_nueva` creado para el replay aislado. Su manifiesto declara `crosswalk_historico_V_a_traza=false` y `cierre_T139=false`.

## Resultado fila por fila

Se cotejaron las 17 filas del CSV de replay con el diagnóstico sanitizado. Las 17 referencias son únicas, los 17 IDs de replay son únicos y todos los campos de decisión, dimensión, hecho, familia, SHA de fuente, motivo original y revisión de origen coinciden. No se encontró en las fuentes preservadas una columna, fila o registro que proporcione el ID de operación histórico para ninguna V. La columna `operacion_id_historica` queda vacía en [correlacion-auditada.csv](../../../../specs/002-optimizacion-recursos/evidencias/I9/20261224-T139-auditoria-2903c13f/correlacion-auditada.csv) para cada una de las 17 referencias.

En las diez selecciones, la traza nueva confirma el SHA de la fuente en 10/10 casos. En los siete rechazos sin despacho, la nueva traza no lleva SHA de fuente; fuente, familia y motivo original aparecen en el sidecar sanitizado. Los motivos de la revisión original y los motivos producidos por la nueva ejecución se conservan por separado. Por ello, el replay permite verificar decisiones en una ejecución nueva, pero no demuestra qué operación histórica originó cada diagnóstico ni que los motivos nuevos sean los históricos.

## Dictamen sobre T139

El replay disponible acredita la asociación V01–V17 con 17 operaciones nuevas y el cotejo de metadatos. No satisface una exigencia de correlación con identificadores de trazas históricas. Si T139 se interpreta estrictamente según `tasks.md`, que pide una referencia opaca al original y reconstrucción mediante los módulos de traza, el replay aporta una base de cierre funcional, sujeto a que el responsable acepte el vínculo V original → operación nueva y el sidecar de rechazo. Si la condición de aceptación exige, como en esta solicitud, un `operacion_id` histórico por V, T139 no se puede cerrar con los artefactos disponibles.

Para completar la correlación histórica se necesita una exportación autorizada y saneada de T068/T069 o un expediente original que una cada V con `operacion_id`, junto con origen, familia y motivo verificables. Si ese material ya no existe, debe documentarse la ausencia y resolverse formalmente si se acepta el replay nuevo bajo el criterio de `tasks.md`; no se deben reconstruir IDs por ordinales ni atribuir los IDs nuevos al pasado.

## Qué habilita T140 y T141

T140 depende de T139 y T069. La prueba `catalogo_reversion` pasó 1/1 en el candidato 2903 dentro del expediente T138. Demuestra activación de una versión de ensayo para altas nuevas, reversión y conservación de intentos previos en fixtures, pero por sí sola no incorpora diagnóstico aceptado por T139. T141 depende de T140. Su prueba focal existente es `backend/tests/agente_evaluador.rs::rectifica_con_motivo_y_reproduce_desglose_de_v1_despues_de_v2`; no se ejecutó en esta revisión por el estado térmico del anfitrión comunicado durante la campaña. La evidencia histórica de T140/T141 corresponde a revisiones previas y no basta para atribuir el resultado al candidato 2903, cuyo diff respecto a 67c5 incluye cambios de recursos y preparación de inferencia y cuyo diff respecto a 7774 también incluye cambios en evaluación y trazas.

Antes de cerrar T140/T141 en el integrado se requiere una decisión de cierre de T139, ejecución con salida íntegra de `catalogo_reversion` y la rectificación de `agente_evaluador` sobre el candidato exacto, fixtures aisladas, comparación antes/activación/reversión y huellas por revisión. No deben editarse `tasks.md` ni la matriz hasta satisfacer el grafo.
