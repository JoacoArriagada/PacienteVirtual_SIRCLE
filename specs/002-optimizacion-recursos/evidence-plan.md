# Plan de evidencias experimentales · Módulo 02

En la entrega funcional registra resultados reproducibles de código, configuración y dobles por ID y revisión. EV01, EV13, EV15 y EV16 conservan sus protocolos físicos como anexos del hito futuro. La matriz distingue la entrega funcional, los controles pendientes de aceptación con motor y las series opcionales. En informes de entrega, agrega cifras o dictámenes físicos únicamente cuando exista evidencia del perfil ejecutado.

**Paciente Virtual SIRCLE** · `002-optimizacion-recursos` · Responsable técnico y custodio del expediente, Joaquín Arriagada.

**Estado** Metodología prospectiva. Las mediciones y los dictámenes se registrarán durante la ejecución. El [índice de evidencias](evidencias/README.md) permitirá localizar cada comparación desde la revisión Git hasta los datos y el informe.

## Qué permite afirmar una mejora

Cada optimización relevante debe identificar el problema observado, el indicador que se espera cambiar, su dirección y las garantías que podrían degradarse. Registrar esos datos antes de intervenir. Para atribuir el efecto, comparar el incremento contra la revisión anterior reproducible y contrastarlo con M01 bajo condiciones equivalentes. La presencia de un componente solo prueba que existe. Una afirmación de mejora requiere mediciones emparejadas, controles de calidad y una explicación de las diferencias.

Rigen la [Constitución 2.3.0](../../.specify/memory/constitution.md), la [especificación aclarada](spec.md#criterios-de-éxito) y los [ocho incrementos](plan.md#estrategia-incremental-de-implementación-posterior). El [contrato de validación](contracts/validacion.md) fija muestras, umbrales, variabilidad y aceptación. El [contrato de recursos](contracts/recursos.md) fija cuotas, guardas y contadores. Este documento determina qué conservar para poder reproducir el dictamen.

### Alcance proporcional

| Cambio | Evidencia suficiente para revisar el cambio | Límite de la conclusión |
|---|---|---|
| Documentación o presentación sin efecto ejecutable | Diferencia Git, revisión de coherencia y vínculos afectados. Justificar por qué no hay indicador de ejecución aplicable. | Sin afirmaciones de rendimiento. |
| Corrección localizada | Reproducir el caso anterior y el corregido, guardar prueba dirigida y regresión vecina. Si afecta al coste, medir el mismo trabajo antes y después. | Resultado local. Si faltan réplicas o la variación impide decidir, queda como indicio. |
| Optimización relevante o cambio transversal | Seleccionar las filas de la matriz que correspondan, incluir dependencias y escenarios adversos, declarar muestras y réplicas antes de medir. Comparar con el incremento anterior y con la línea base equivalente de I1. | Dictamen del incremento y del perfil observado. Ampliar la revisión si aparecen regresiones, diferencias de entorno o efectos en otras rutas. |
| Candidato de entrega I8 | Ejecutar los controles funcionales de T142–T146. | Cierre funcional reproducible. |
| Campaña opcional | Ejecutar las series, pares A/A y A/B y controles clínicos del contrato. | Dictamen comparativo y capacidad del perfil observado. |

Agrupar cambios menores con el mismo riesgo y referencia, identificando sus commits. Si se modifican varias variables simultáneamente, atribuir el resultado al conjunto o aislarlas en comparaciones adicionales. Reutilizar evidencia identificada por huella cuando revisión, control y condiciones sigan siendo válidos. No repetir toda la campaña por cada modificación. Conservar siempre los fallos, interrupciones, resultados negativos y datos faltantes.

## Matriz de evidencias

Cada fila identifica una pregunta verificable y el producto que debe quedar disponible. El vínculo exacto requisito–principio–criterio está en la [trazabilidad técnica](plan.md#trazabilidad-técnica). Registrar en la matriz de ejecución solo las relaciones efectivamente ejercitadas. Un mismo archivo puede respaldar varias filas mediante su identificador y huella.

| ID | Incremento | Problemas | Requisitos | Criterios | Comparación y evidencia mínima |
|---|---|---|---|---|---|
| EV01 | I1 | P01, P02, P03, P04, P05, P06 | FR-028, FR-029, NFR-006, NFR-007 | SC-01, SC-03, SC-05, SC-06, SC-07, SC-11, SC-12, SC-13, SC-14, SC-15 | Identificar A0, A y B, acreditar paridad A0/A, medir con y sin observador y conservar calibración A/A focal, métricas comunes, exclusivas y ausentes, dispersión, resolución, sobrecoste, oferta y conciliación. Inventario de regresiones y 32 responsabilidades. |
| EV02 | I2 | P01, P03 | FR-001, FR-002, NFR-001, NFR-002 | SC-01, SC-02, SC-11 | Comparar recuperación y acceso antes y después de reconectar, cambiar identidad, voz o pestaña y reiniciar. Matriz de cinco marcadores, 20 pares ordenados y revisión de datos expuestos. |
| EV03 | I2 | P03, P05 | FR-003, FR-004, FR-005, FR-018, NFR-002 | SC-02, SC-06, SC-09, SC-10, SC-11 | Carreras, cambio de contenido, reenvíos, entrega durante turno y cortes de commit. Cronología por revisión, llamadas, reservas, acuses, efectos y restauración. |
| EV04 | I3 | P01, P02, P03, P05 | FR-010, NFR-004, NFR-006 | SC-03, SC-12, SC-13, SC-15 | RAM por componente, asignaciones y copias por turno, retención tras drenaje y consumo de caché. Series de carga, reposo y descarga y diagnóstico por propietario. |
| EV05 | I3 | P01, P02, P03, P04 | FR-010, FR-011, NFR-004 | SC-01, SC-03, SC-10, SC-12, SC-13, SC-15 | Serie L y fronteras de contexto e IPC. Comparar fragmentos, recuperación, bytes, tokens, redundancia y recortes por clase con referencias a la evidencia autorizada. |
| EV06 | I2, I3, I6 | P01, P02, P03, P05 | FR-004, FR-005, FR-010, NFR-004, NFR-006 | SC-02, SC-03, SC-06, SC-07, SC-15 | Consultas SQLite por operación, filas, planes, espera de escritor, duración de transacciones, relecturas, reconstrucciones y persistencia. Contrastar integridad al optimizar. |
| EV07 | I4 | P01, P03, P04, P05, P06 | FR-006, FR-007, FR-008, FR-009, FR-012, FR-013, NFR-001, NFR-008 | SC-01, SC-02, SC-03, SC-04, SC-05, SC-08 | A04–A07. Matriz de rutas y respuestas esperadas frente a observadas por intención, variante y voz. Incluir pertinencia, abstención, cambio de estado e invalidación de cachés. |
| EV08 | I4, I8 | P04, P05, P06 | FR-007, FR-030, NFR-008 | SC-04, SC-05, SC-16 | A22–A23. Versiones de catálogo, instrucciones, ejemplos aceptados y descartados, motivo y fuente. Comparar activación y reversión con intentos previos y familias inéditas. |
| EV09 | I4, I5, I8 | P01, P02, P03, P04, P05 | FR-006, FR-008, FR-014, FR-016, FR-029, NFR-003, NFR-006 | SC-02, SC-04, SC-05, SC-06, SC-07, SC-15 | Emparejar llamada necesaria, realizada, evitada, duplicada o descartada con desenlace clínico. Desglose de latencia y coste por turno útil, incluso al fallar. |
| EV10 | I5 | P01, P02, P03, P05 | FR-014, FR-015, FR-016, FR-017, NFR-001, NFR-003 | SC-01, SC-02, SC-03, SC-06, SC-07 | A08–A10 y S. Secuencia FIFO, elegibilidad, saturación, espera, ocupación y permiso hasta fin efectivo. Registrar desconexión, trabajador caído, toma vencida y reinicio. |
| EV11 | I5, I6 | P02, P03, P04, P05 | FR-018, FR-019, FR-020, FR-026, NFR-002, NFR-003 | SC-02, SC-06, SC-07, SC-09, SC-10, SC-11 | M y A14–A15. Superponer entrevistas y evaluación larga, edad, intentos, plazos y resultado persistido. Recuperar la cola y registrar incompatibilidades entre plazos. |
| EV12 | I6 | P03, P04, P06 | FR-021, FR-022, NFR-002 | SC-01, SC-02, SC-10 | E12 y A16. Contrastar citas, créditos, omisiones, incidencias, rectificación y visibilidad. Conservar prueba de autorización docente y de independencia de encuestas. |
| EV13 | I5, I7 | P02, P03, P04, P05 | FR-025, FR-026, FR-027, NFR-002, NFR-004 | SC-02, SC-11, SC-12, SC-13 | A17–A19. Comparar despliegue limpio, segundo arranque, carga, cuotas, guardas, fallo de motor y restauración. Conservar dictamen individual de los presupuestos ensayados o descartados, distinguiendo las opciones pendientes. |
| EV14 | I2, I8 | P03, P04 | FR-023, FR-024, NFR-005 | SC-08, SC-09 | Reproducir LR, teclado, paridad visual, instrumentos, ficha, ECG, hipótesis, pre/post y devolución. Capturas comparables y recuentos educativos separados de la nota. |
| EV15 | I7, I8 | P01, P02, P03, P04, P05 | FR-027, FR-029, NFR-003, NFR-004, NFR-006 | SC-04, SC-06, SC-07, SC-10, SC-12, SC-13, SC-14, SC-15 | U, D, R, F, S, B y X. Curvas por agente y conjunto, cortes de resistencia, máximos de espera, carga ofrecida, turnos útiles y guardas. Separar aceptación, piloto, estrés y exploración. |
| EV16 | I8 | P01, P02, P03, P04, P05, P06 | FR-028, FR-029, FR-030, NFR-001, NFR-003, NFR-006, NFR-007, NFR-008 | SC-01–SC-14, SC-15, SC-16 | Consolidar EV01–EV15, A01–A23, E01–E24, R4 T01–T15 y las 32 verificaciones. Para NFR-001 y SC-15 comprobar en cada brazo de P y C cero marcadores ajenos en entradas, salidas, trazas y registros, y cero material reservado en salidas públicas, informes publicables y telemetría ordinaria. Enlazar controles de EV02, EV07 y EV10 a los pares y registrar el vínculo y dictamen en `matriz.csv`. Publicar pares saneados, banda y dictamen por criterio. |

## Informe de cada incremento

La referencia original A0 es M01 `ee733de7a03083c3c1492aba041c21ed16ab37de`. Distinguir A y B instrumentados según [validación](contracts/validacion.md#equivalencia-de-la-observación). Identificar cada referencia y candidato por SHA completo y configuración efectiva según el [control de versiones de Tasks](tasks.md#control-de-versiones-y-commits-locales-incrementales). En I1 guardar por separado la evidencia histórica de [Semana 17](research.md#evidencia-que-condiciona-el-diseño), M01 reproducido y el control del observador. Los datos históricos sirven de antecedente cuando no existe equivalencia experimental.

| Informe | Comportamiento anterior y cambio cuya contribución se debe aislar | Prueba focal y comparación |
|---|---|---|
| I1 | Las cifras de las campañas de M01 proceden de cargas y condiciones distintas. Medir el efecto de instrumentar la referencia. | EV01. Misma carga con y sin observación. Guardar calibración y dispersión de referencia por separado. |
| I2 | Dos escrituras podían iniciar cálculo sobre una revisión. Aislar la exclusión por intento y la conciliación de acuses. | EV02, EV03, EV06, EV14. Repetir los mismos intercalados y cortes con la revisión previa. |
| I3 | La recuperación fija de tres intercambios y la copia de estructuras pueden omitir antecedentes o retener datos. | EV04–EV06. Misma evidencia clínica a distintas profundidades, con atribución de RAM y consultas. |
| I4 | La coincidencia literal pierde variantes libres. Contrastar la ruta híbrida y sus salvaguardas clínicas. | EV07–EV09. Separar inventario, reglas verificadas de ensayo, déficit y decisión técnica. Mantener C sellado hasta I8 y SC-05 y SC-15 abiertos si resulta insuficiente. |
| I5 | La serialización por canal deja competir a los agentes. Verificar la admisión y el permiso compartido por ambas clases. | EV09–EV11, EV13. Enlazar el presupuesto preliminar de I3 con calibración autorizada, costes y regresión de ambas rutas. Comparar trazas de llegadas idénticas con saturación y cancelaciones. |
| I6 | La toma y los reintentos del Evaluador pueden retrasar entrevistas o repetir procesamiento. | EV06, EV11, EV12. Misma entrega y oferta de entrevistas. Contrastar ambas esperas, calidad y recuperación. |
| I7 | El despliegue original carece de cuotas equivalentes a las del laboratorio. Aislar el efecto de perfiles y guardas. | EV13, EV15. Acreditar guardas sin observador y contrastar a 6 GiB con la configuración externa de referencia. Documentar cada perfil adicional por separado. |
| I8 | Los resultados locales de incrementos anteriores no bastan para acreditar el conjunto. | EV08, EV09, EV14–EV16. Enlazar la paridad, el coste y las exclusiones fijados en I1, revalidar el ejecutor y comparar el candidato congelado con M01. Distinguir ensayos independientes y pares pendientes. |

Cada `informe.md` de I1–I8 usa estos nueve apartados. Una sección sin datos explica el motivo y el efecto sobre el dictamen.

1. **Problema y expectativa.** Comportamiento previo, IDs EV, P, FR, NFR y SC, hipótesis falsable, unidad, dirección y riesgo de regresión.
2. **Referencia.** Revisión Git anterior y M01, entorno, manifiesto, estado inicial, configuración y equivalencia o diferencias conocidas.
3. **Cambio.** Commit candidato, archivos y regla modificados, mecanismo esperado, justificación y otras variables que cambiaron.
4. **Reproducción.** Comandos, versiones, preparación, controles positivos y negativos, oráculos, muestra, semilla, repeticiones y condiciones de parada.
5. **Observaciones.** Resultado esperado y observado por control. Valores anteriores y posteriores con unidad, población, ventana, denominadores y fallos.
6. **Comparación.** Diferencias por par, resolución, dispersión y relevancia para el estudiante y el docente.
7. **Soporte.** Referencias a datos brutos, resultados de pruebas, cálculos y gráficas con sus huellas y procedimiento de regeneración.
8. **Limitaciones y regresiones.** Incidencias, comparaciones incompletas, coste de la instrumentación, desviaciones y garantías afectadas.
9. **Dictamen.** Fecha, responsable, conclusión por criterio y decisión motivada de avanzar, corregir o revertir. Conservar los criterios abiertos y enlazar cualquier repetición posterior.

## Mediciones que deben poder reconstruirse

| Objeto | Datos a conservar y presentación |
|---|---|
| RAM y CPU | Serie sincronizada a 1 s por servicio con media, máximo y residual en MiB. Para cada proceso y componente identificable, guardar PSS, asignaciones y muestras disponibles con su cadencia. Separar backend, hijos, buffers, solicitudes, pesos, KV, prefijos, estados recurrentes, anon/file y parte indeterminada. Sumar cgroups disjuntos por instante para el máximo conjunto muestreado. Separar picos no muestreados según [recursos](contracts/recursos.md#L34). Informar CPU por turno útil y por entrega. |
| Retención y fugas | Comparar la media de los 60 s tras drenar con el reposo equivalente y publicar la diferencia y el techo y la banda de tendencia de [validación](contracts/validacion.md#L62). Graficar los tres ciclos y la descarga controlada aparte. Registrar recuento y bytes de asignaciones, clonaciones y objetos vivos por propietario y etapa cuando sean observables. Para declarar fuga, demostrar retención reproducible sin uso ni posibilidad de reutilización, localizar su causa y repetir después de corregirla. Una RAM residente alta por sí sola no la acredita. |
| Cachés | Distinguir frío, modelo residente, reutilización de prefijos y reglas de aplicación. Conservar límite y consumo efectivos, aciertos, fallos, invalidaciones, ahorro de prefill y coste de memoria cuando sean medibles. Probar cambios de versión, fase, voz, revisión y permisos. No deducir un acierto a partir de menor latencia. |
| Contexto y prompts | En 30, 50 y 100 turnos por paciente registrar bytes de entrada y de IPC, ventana, reserva de salida, tokens previstos y efectivos de entrada y salida, fragmentos necesarios recuperados/etiquetados, redundantes/revisados y llamadas con recorte/total. Comparar tamaño y tiempo frente a profundidad conservando la procedencia, negación y cronología. |
| Intenciones y clínica | Guardar versión y partición del corpus, frecuencia por familia, intención, voz, decisión esperada y observada. Publicar matriz de confusión y denominadores de selección, precisión rápida, cobertura, falsos positivos, abstenciones correctas e indebidas, derivaciones y naturalidad. Separar coincidencias de referencia y paráfrasis. Mantener revisión ciega de pares. |
| Inferencias y trabajo útil | Distinguir necesidad según oráculo y llamadas reales por ejecución. Enlazar reintentos, duplicadas y descartadas con su causa. Una evitada requiere la misma pregunta con llamada en A y resolución correcta sin IA en B. Contar tokens, llamadas y CPU de intentos fallidos en el coste. Conservar turnos útiles totales, en plazo y por minuto. |
| Tiempos y SQLite | Conservar las tres poblaciones, censuras y denominadores de [SC-07](contracts/validacion.md#poblaciones-y-plazos). Por ruta, agente y clase, conservar tiempos individuales desde llegada original y etapas de reserva, admisión, cola, contexto, IPC, inventario, carga, prefill, generación, validación, espera de escritor, commit y respuesta. Guardar plantilla de consulta sin valores privados, frecuencia, filas, plan y repeticiones evitables. Distinguir revalidaciones obligatorias. Graficar distribuciones y línea temporal sin sumar percentiles ni intervalos superpuestos. |
| Concurrencia y evaluación | Por operación conservar secuencia, cola, elegibilidad, motivo de salto, toma, marcas de permiso, revalidación, contexto, despacho y fin efectivo. Graficar ocupación y antigüedad junto a rechazos e intervalos de motor. Superponer entrega, acuse, espera del Evaluador, persistencia y detección docente con tiempos de entrevista en la misma ventana. Guardar t0, último negativo, primer positivo, errores y omisiones del [sondeo docente](contracts/validacion.md#L82-L84). |
| Aislamiento y recuperación | Conciliar operaciones únicas y envíos físicos con acuses, historial, versiones y restauración. Conservar recuentos de cruces, pérdidas y duplicaciones y la evidencia de cada conflicto, interrupción y recuperación. Para E12 vincular criterios, citas, incidencias y permiso de publicación mediante identificadores opacos. |
| Despliegue y arranque | Cronometrar desde el inicio de Compose hasta interfaz utilizable y hasta motor verificado, registrando por separado descarga de imágenes y pesos, construcción, inicialización SQLite, salud de API, verificación de digest, prueba de carga y primera respuesta. Distinguir clon limpio, cachés disponibles y reinicio con volúmenes. Separar demoras de red de la carga local. |
| Regresión M01 | Registrar build, caso, versión, navegador, resolución, capturas comparables, teclado, pre/post, instrumentos, devolución y resultados de E01–E24. Vincular cada fallo con el control de la [matriz de agentes](../001-simulacion-clinica/contracts/agentes.md) correspondiente. Informar por separado exploración y aceptación. |

### Capacidad y resistencia

**6 GiB de servicios y 2 GiB de margen** es el presupuesto comparativo de aceptación. Si el anfitrión no es apto, conservar el motivo, las revisiones y el contraste pendiente. Para cualquier presupuesto seleccionado, incluidos 8, 10, 12, 14, 16, 18, 20 GiB o superiores, documentar cuotas solicitadas y efectivas, memoria, margen, swap, temperatura, alimentación y decisión. Registrar por separado las series adicionales que puedan hacerse con seguridad. Una opción sin ensayo queda pendiente. Un descarte fundamentado no es una medición. No extrapolar de la RAM a estudiantes.

- **U, D y R.** Un estudiante y regresión por paciente, dos activos de LR y Dan con pausas de 35 y 50 s durante 15 min, y ráfagas de tres por agente y en mezcla. Informar cortes de 15, 30 y 60 min según el perfil y la duración efectivamente completada.
- **P, C y M.** Distinguir la oferta programada de tres, el corpus reservado y la coexistencia de entrevistas y evaluación. Medir duración de servicio y espera por clase, incluyendo vencimientos.
- **F y S.** Para cinco estudiantes conservar el piloto 2 LR, 2 Dan Sparks y 1 Nannu en ráfaga, llegadas programadas y pausas según el [guion F](contracts/validacion.md#guion-f). Separar el estrés de cinco solicitudes simultáneas que necesitan IA. Identificar la única inferencia activa y las dos entrevistas pendientes compartidas, además de la cola persistente del Evaluador.
- **B y X.** Identificar las dos ráfagas de cien lecturas autenticadas. Registrar por separado el escalón exploratorio de cuatro, 20 activos, cien sesiones mixtas y cien preguntas simultáneas.

Por intervalo separar identidades conectadas, sesiones abiertas, estudiantes activos, operaciones ofrecidas, pendientes por cola e inferencias efectivas. Registrar por paciente la tasa de turnos útiles en plazo y por Evaluador la de entregas resueltas, además de demanda y margen de servicio. Para capacidad global usar las mediciones conjuntas con su mezcla, frecuencia y duración. No sumar capacidades aisladas ni acreditar un cupo sostenido por una ráfaga.

### Comparaciones y dictamen

Para cada par publicar referencia, candidato y diferencia firmada `después − antes` en la unidad original. Para la banda de ruido usar la magnitud absoluta de las diferencias A/A. Si la referencia es positiva y la escala admite cocientes, publicar también `100 × (después − antes) / antes`. Para tasas expresadas en porcentaje dar la diferencia en puntos porcentuales. Si el valor inicial es cero, informar ambos recuentos y diferencia firmada, con porcentaje no aplicable. Ante un dato ausente usar `null` y motivo. Nunca convertirlo en cero. Identificar como no comparables los pares con distinto trabajo, estado inicial o régimen de recursos no controlado.

Aplicar [muestras y cálculo del contrato](contracts/validacion.md#comparador-y-control-de-variación) sin cambiar perfiles ni umbrales. Para P y C conservar cinco pares A/A independientes por perfil y seis pares A/B en orden AB, BA, BA, AB, AB, BA con sus semillas. Identificar ambos miembros incluso en A/A. En I1 se conserva la calibración previa. En I8 se verifica su aplicabilidad al candidato congelado, incluyendo la campaña completa de C bajo reserva, y se repite la referencia si cambian las condiciones. En I1 usar material de calibración separado de las familias finales. La calibración preliminar de C no sustituye sus cinco pares A/A de I8 sobre el corpus común reservado.

Para SC-15 presentar cada par, mediana, rango, intervalo intercuartílico y banda de ruido fijada con A/A. Exigir sentido favorable en los seis pares y magnitud de la mediana favorable superior a la banda en cada indicador. Deben bajar la RAM media conjunta en P durante 900 s, el p95 de entrevistas confirmadas en P y las inferencias por turno útil en C. Deben subir los turnos útiles en plazo por minuto en P. Mostrar también pico simultáneo, p95 total, CPU, tokens y los demás indicadores. Sin turnos útiles en algún brazo no se acredita ahorro. Menos oferta, más rechazos o peor calidad invalidan la atribución.

El dictamen de cada control distingue **cumple**, **incumple**, **sin demostrar** y **no aplica con motivo**. Esta última categoría solo corresponde a controles fuera del perfil. No exime criterios obligatorios para la entrega. Una réplica interrumpida permanece en el índice. Dejar constancia de la decisión de avanzar técnicamente y de los criterios abiertos por separado.

## Archivo y trazabilidad

Crear el expediente desde el [índice persistente](evidencias/README.md). Los nombres siguientes definen destinos y formatos para las futuras mediciones. No crear registros de resultados antes de ejecutar los controles.

```text
evidencias/
├── README.md
├── matriz.csv
├── linea-base/<campaña>/
├── I1/<campaña>/ … I7/<campaña>/
└── I8/
    ├── <campaña>/
    └── consolidado/<candidato>/informe-final.md
```

Usar identificadores de campaña únicos con fecha UTC, incremento y revisión corta. Dentro de cada campaña distinguir `serie/presupuesto/modalidad/par/miembro/replica`. En A/A usar miembros A1 y A2. Vincular los expedientes de antes y después mediante ID de comparación sin reescribir el manifiesto inicial para añadir un SHA futuro. El entorno real, el doble y los antecedentes históricos requieren etiquetas separadas. Referenciar la línea base desde cada incremento sin duplicar archivos. Cada repetición recibe un ID nuevo con enlace al intento previo.

| Destino relativo | Contenido y granularidad |
|---|---|
| `matriz.csv` en la raíz | Una fila por vínculo verificado entre EV, incremento, problema, requisito, SC, control y campaña. Incluir ID de réplica o comparación, estado, informe, referencia de archivo y fecha. Permite recorrer SC → control → par → datos → commit y en sentido inverso. |
| `informe.md`, `manifiesto.json` | Informe de nueve apartados y manifiesto congelado antes de medir. Registrar desviaciones posteriores en el informe sin reescribir lo previsto. |
| `pruebas/resultados.json` | Por prueba, identificador, comando reproducible, oráculo, observado, estado, duración, entorno real o doble e incidencia enlazada. |
| `datos/metricas.csv`, `datos/pares.csv` | Resúmenes por serie, agente, ruta, clase, réplica y ventana. Métrica, unidad, n, numerador, denominador, valor y motivo de ausencia. Parejas con ambos IDs, valores, diferencias, dispersión, banda y dictamen. |
| `graficas/` | SVG o PNG con unidades, tamaño de muestra, versión, periodo, réplicas y límites. Indicar archivo fuente, filtros, cálculo y comando o herramienta versionada para regenerar cada figura. Para un control binario basta la tabla de pruebas. |
| `archivos.csv` y `SHA256SUMS` | Inventario de archivos locales y externos con ID, ruta relativa o alias de depósito, clasificación, tamaño en bytes y SHA-256. El listado de sumas cubre el inventario y los archivos locales, excluye su propio contenido. |
| Depósito privado bajo la misma campaña | Originales aprobados de `bruto/operaciones.jsonl`, `bruto/recursos.csv`, perfiles de memoria, capturas y trazas restringidas que sean necesarias. Conservar únicamente datos ficticios autorizados y referencias de recuperación seguras. |

**Manifiesto.** Incluir versión de formato, ID, fecha UTC, responsable, incrementos y controles, hipótesis y umbrales. Por brazo registrar SHA Git completo, árbol y estado de cambios locales, revisión del ejecutor y de la instrumentación, versiones de contratos, casos, catálogo, rúbrica, corpus y huellas de entradas y oráculos. Para cada optimización asociar SHA anterior, SHA de M01 original, SHA instrumentado de referencia y SHA del candidato exacto. Congelar la configuración y vincular por ID las mediciones previas y posteriores, pruebas, evidencia y dictamen. Si el árbol medido difiere del commit, registrar la desviación, excluir la réplica de la acreditación y repetir sobre revisión limpia identificada. Registrar equipo, SO, Docker, imágenes y digest, motor, modelo, cuantización, ventanas, cachés, hilos, límites efectivos, guardas, energía, estado de volúmenes, calentamiento, oferta, orden, semilla, duración, muestra, réplicas, relojes, unidades, exclusiones y destinos. Usar UTF-8, instantes UTC y duraciones monotónicas con unidad explícita.

### Custodia y cierre

1. Usar un área temporal privada distinta del archivo definitivo. Excluir credenciales, cookies, claves, variables secretas, identificadores personales y material clínico innecesario. No copiar el área completa. Preparar una lista explícita de archivos autorizados y revisar metadatos e imágenes. Los identificadores de correlación no otorgan acceso.
2. Conservar en Git solo informes, índices, manifiestos saneados, tablas y figuras pequeñas aptas para revisión. Mantener datos voluminosos o restringidos fuera del repositorio en almacenamiento local persistente con acceso limitado y copia de respaldo independiente. El alias `archivo-m02/<campaña>/<ruta>` se resuelve mediante un registro privado custodiado por Joaquín. Nunca usar una ruta temporal como destino definitivo.
3. Al cerrar cada campaña calcular las huellas de los bytes conservados, verificar la copia de destino y su respaldo y comprobar que las referencias resuelven. Conservar el SHA del candidato medido en el manifiesto. Una vez creado el commit documental con los resultados, registrar su SHA en el índice en una revisión posterior o en el registro final de custodia, sin autorreferencias.
4. Conservar versiones cerradas sin sobrescribirlas. Registrar rectificaciones como nuevas revisiones con motivo y origen. Verificar acceso y SHA-256 al recuperar y antes de consolidar. Si falta un archivo o la huella difiere, suspender la conclusión afectada hasta recuperar el original verificado o repetir con nuevo ID. Mantener los materiales necesarios para reproducir el dictamen mientras sustenten resultados del proyecto. Registrar cualquier traslado o retiro autorizado y su impacto en la reproducibilidad.

## Informe final consolidado

Joaquín prepara `evidencias/I8/consolidado/<candidato>/informe-final.md` para la demostración y entrega al profesor Andrés Santos. Incluir la experiencia del estudiante y los resultados funcionales. Si se ejecutó la campaña, adjuntar la comparación M01–M02 a 6 GiB con las cuatro métricas primarias y gráficas por perfil, calidad clínica, garantías de M01 y decisiones de I1–I8. Presentar SC-01–SC-16 con esperado, observado, evidencia y dictamen, los resultados de cada agente y del conjunto, el piloto 2–2–1, estrés, resistencia y perfiles descartados. Cerrar con limitaciones, regresiones justificadas o pendientes, cupo acreditado por modalidad y duración si procede, y enlaces a comparaciones reproducibles. Mostrar únicamente material apto para la presentación. La revisión académica final conserva la autonomía técnica definida en la Constitución. Mostrar también las campañas interrumpidas y los perfiles descartados con causa y efecto en el dictamen.

## Criterios para atribuir mejoras secundarias

Antes de medir, fijar en el manifiesto hipótesis, dirección, unidad, población, referencia anterior reproducible, pares, instrumento y resolución. Comparar la misma operación y estado por etapa, incluyendo fallos y coste de observar ambos brazos. Para afirmar una mejora local cuantitativa exigir dirección favorable en todos los pares previstos y magnitud de la mediana superior a la banda de ruido obtenida con la misma carga según [el contrato](contracts/validacion.md#L13). Si la muestra, la atribución o la equivalencia no bastan, registrar indicio o «sin demostrar». Ninguna de estas métricas sustituye las cuatro de SC-15.

- **I3 · EV04–EV06.** Contrastar bytes asignados y clonados por operación y propietario, objetos vivos al drenar, consultas evitables por operación, bytes y tokens por turno útil, coste de prefijos y CPU. Conservar también tiempo de escritura y mantenimiento de índices, revalidaciones necesarias e impacto del contador. Si falta instrumentación por propietario o cambia su coste sin control comparable, guardar `null` con causa y limitar la conclusión al nivel medible. Una reducción del total no identifica al propietario.
- **I7 · EV13.** Comparar con el mismo perfil de 6 GiB, imágenes, pesos y estado de volúmenes de la referencia en cada régimen. Usar el inicio de Compose como origen. Registrar primera vista operativa con API disponible, primera verificación satisfactoria del motor tras carga y primera respuesta completa a la misma consulta contextual. Cronometrar la carga desde su petición hasta la confirmación del motor. Solo atribuir reducción al intervalo declarado de antemano, separando red y construcción y manteniendo las garantías de arranque y recuperación.
