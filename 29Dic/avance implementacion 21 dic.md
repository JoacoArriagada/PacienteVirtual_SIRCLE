# Avance de implementación del módulo 02 · 21 dic 2026

**Corte en `feature/prototipo`, revisión `de5436e193d1d2aaf1ce0f07b023db7e3408afac`.** El flujo reconoce 94 de 129 tareas funcionales marcadas (72,9 %). Quedan 35 abiertas. T090 es la única elegible para cierre en el grafo y su evidencia es parcial. Las otras 34 esperan dependencias. T146 también requiere el dictamen de Joaquín sobre el candidato final.

El recuento proviene de [tasks.md](../specs/002-optimizacion-recursos/tasks.md) y `python3 tools/flujo_m02.py estado`. El diagnóstico cruza esos registros con [spec.md](../specs/002-optimizacion-recursos/spec.md), [plan.md](../specs/002-optimizacion-recursos/plan.md), [data-model.md](../specs/002-optimizacion-recursos/data-model.md), el [contrato de validación](../specs/002-optimizacion-recursos/contracts/validacion.md), el [plan de evidencias](../specs/002-optimizacion-recursos/evidence-plan.md), la [Constitución 2.2.0](../.specify/memory/constitution.md) y los expedientes disponibles. Se verificaron archivos y huellas. Las ejecuciones citadas corresponden a sus expedientes o a resultados previos de la sesión. Las marcas son el avance registrado y no representan una nueva ejecución de cada prueba.

## Inventario de avance

| Incremento | Funcionales marcadas | Funcionales abiertas | Hitos opcionales abiertos |
|---|---:|---:|---|
| I1 · Preparación y observación | 14/14 · T001–T004, T006–T015 | 0 | T005 |
| I2 · Continuidad y recorrido LR | 24/24 · T016–T039 | 0 | — |
| I3 · RAM, contexto y consultas | 16/16 · T040–T055 | 0 | — |
| I4 · Intenciones y enrutamiento | 14/14 · T056–T069 | 0 | — |
| I5 · Admisión y planificación | 20/20 · T070–T089 | 0 | — |
| I6 · Evaluación y revisión docente | 0/15 | T090–T104 | — |
| I7 · Recursos y protección | 0/11 | T105–T114, T116 | T115 |
| I8 · Validación, corrección y entrega | 6/15 · T117–T120, T128, T137 | T138–T146 | T121–T127, T129–T136 |
| **Total** | **94/129** | **35** | **17** |

**Revisión de requisitos.** `requirements.md` tiene 16/16 y `calidad-tecnica.md` tiene 106/106. T068 y T069 constan marcadas, el flujo reconoce la custodia de la revisión ciega y no reporta marcas con dependencias abiertas. El total de 146 IDs incluye los 17 hitos que quedan fuera del cierre funcional.

**Cómo leer los estados.** «Parcial» significa que se encontró un control, código o expediente que aporta evidencia concreta a la fila. «Pendiente» significa que falta el entregable propio de la fila en el estado auditado, aunque existan insumos de otras tareas. La clasificación técnica y la elegibilidad del flujo son dimensiones distintas: T090 es parcial y elegible. Las demás filas de la tabla están bloqueadas por precedencias, incluso cuando su preparación puede avanzar en copias aisladas.

### Tareas funcionales abiertas

| Tarea | Estado | Evidencia disponible y condición para cerrar |
|---|---|---|
| T090 | Parcial, elegible | Serie M completa con doble y expediente verificable. Faltan observables de instrumentación y fijar la condición de referencia para repetir en T103. |
| T091 | Parcial | La suite E22 pasó en la sesión previa y tiene expediente dirigido. Cotejar, asociado a T090, empates, llegada, reinicios, fallos, ciclos y resultado tardío. |
| T092 | Parcial | Hay pruebas del Evaluador y de versión de rúbrica. Verificar las expectativas E12 A/B, citas, anomalías y exclusión de encuestas con evidencia enlazada. |
| T093 | Parcial | Recorrido docente documentado sobre `c68fa` y pruebas de visibilidad. Repetir con el candidato, la oferta y los roles fijados. |
| T094 | Parcial | Migración 0020 registrada y prueba de v28→29, orden e integridad en copia. Validar el expediente del candidato tras T091–T093, incluidos respaldo, repetición y reversión. |
| T095 | Parcial | Llegada y secuencia durables verificadas en controles dirigidos. Documentar orden invertido, reloj incierto, consulta de respaldo y reinicio con el candidato. |
| T096 | Parcial | Hay controles de renovación y espera de 15/30 s. Acreditar toma y permiso nuevos, pérdida de renovación y ausencia de repetición incierta. |
| T097 | Parcial | Preparación dirigida de demora y recuperación. Consolidar 240/480 s, ciclo reactivado, barrera y resultado tardío válido. |
| T098 | Parcial | Control dirigido de entrega sin criterios aplicables. Consolidar procedencia, exclusiones, rúbrica congelada y clasificación de incidencias con el oráculo de T092. |
| T099 | Parcial | Controles dirigidos de citas y perfil. Conservar el resultado del presupuesto y del exceso indispensable sin emitir un juicio parcial. |
| T100 | Parcial | Controles dirigidos de persistencia y citas. Verificar rollback, toma vencida, revisión inicial, traza y finalización atómica. |
| T101 | Parcial | Pruebas de recuperación y recorrido por ciclo. Confirmar salida positiva, conflicto, titularidad, acuse y conservación de t0 en el candidato. |
| T102 | Parcial | Hay recorrido de rectificación y publicación docente con post pendiente. Repetir la secuencia con el candidato y la versión visible al titular. |
| T103 | Pendiente | Existe el banco M y hay casos E12/E22. Falta la repetición integrada tras T102, con pares de campaña, detección, servicio, consultas y créditos. |
| T104 | Pendiente | Falta el dictamen cruzado EV06, EV11 y EV12 tras T103, con versión 29, integridad, unicidad, créditos y progreso de ambas clases. |
| T105 | Pendiente | Hay protocolo general en la guía. Tras T104, fijar la revisión y el protocolo de arranque específicamente para I7. La medición comparativa queda en T115. |
| T106 | Parcial | Hay controles de recursos y preflight. Consolidar los siete repartos, variante superior, orígenes y casos adversos sobre la revisión fijada. |
| T107 | Parcial | Hay pruebas dirigidas de preparación y enrutador. Completar arranque sin observador, fallos de sensores/digest, precedencia 503/429, barrera y recuperación. |
| T108 | Parcial | Compose tiene perfiles y existe una verificación estática histórica. Repetir y adjuntar sus límites, sumas y puerto publicado. |
| T109 | Parcial | Hay controles de carga vacía y fallo de preparación con doble. Consolidar digest, límites de intentos y red interna. Registrar el perfil efectivo al activarlo. |
| T110 | Parcial | Existen preflight y controles de rechazo por cuota o falta de RAM. Verificar margen, disco, Docker/VM y degradación en la copia funcional. |
| T111 | Parcial | Hay rutas de sensores y controles de origen. Verificar identidad y bytes de los montajes, fuentes ausentes o parciales y ausencia de exposición pública. |
| T112 | Parcial | Hay pruebas de muestras válidas e inválidas y guardas. Consolidar actualizaciones a 1 s, 503 con cola llena, barrera, conciliación y reapertura. |
| T113 | Parcial | Código y prueba de estado público con despacho autorizado. Completar vista, continuidad segura y retorno en el candidato. |
| T114 | Parcial | Hay preparaciones de guardas, regresiones de navegador y restauración en expedientes previos. Falta la ejecución conjunta en clon limpio, con los tres escenarios, 4/4/6 fuentes, degradación y un único resultado tras recuperar. |
| T116 | Pendiente | Falta cerrar EV13 y EV15 con el despliegue protegido, degradación, retorno, restauración y cuotas comprobados en T114. |
| T138 | Parcial | Pruebas previas de rúbricas y actividad formal. Repetir y enlazar tras T102 para acreditar rectificación particular, autorización y ausencia de aprendizaje automático. |
| T139 | Parcial | Hay 17 referencias opacas y metadatos, pero solo diez claves diagnósticas distintas. Recuperar la correspondencia custodiada con las trazas originales o producir evidencia nueva trazable de la campaña de ensayo. Una repetición genera identificadores nuevos y no reconstruye los antiguos. |
| T140 | Parcial | Pruebas previas de catálogo, regresiones clínicas y reversión. Falta encadenarlas con el diagnóstico T139 y la decisión T069 sobre una copia. |
| T141 | Parcial | Hay seis filas de pares y control de rectificación. Falta la conciliación del conjunto aplicable, motivos por caso y dictamen EV08/SC-16. |
| T142 | Parcial | Hay comprobaciones de sintaxis y regresiones dispersas. Falta repetir y consolidar E22, LR/M01, E12, navegador, restauración, permisos y carreras en el candidato. |
| T143 | Parcial | El escaneo de un paquete público previo dio cero coincidencias de los ocho testigos sintéticos. Falta CHK090 completo, incluido backend, en el candidato de T142. |
| T144 | Pendiente | Falta la auditoría final A01–A23, E01–E24, R4 T01–T15 y las 32 responsabilidades con revisionado, oráculos, resultados y huellas. |
| T145 | Pendiente | Falta consolidar el informe funcional para Andrés Santos con resultados, desviaciones y referencias. |
| T146 | Pendiente | Requiere T145, T128 y T116, revisión limpia, evidencias completas y decisión registrada de Joaquín para el SHA específico. |

**Balance de las 35 abiertas:** 28 parciales y 7 pendientes de su entregable específico (T103–T105, T116 y T144–T146).

Fuentes de esta clasificación: [auditoría histórica de integración](evidencias/candidato-integrado.md), [controles I6 T091–T100](evidencias/I6/20261220-T091-T100-dirigidos-68d2e69e/informe.md), [recorrido docente](evidencias/I6/20261220-T093-recorrido-navegador-c68fa/informe.md), [recuperación y migración](evidencias/I6/cola-y-recuperacion/informe.md), [perfiles y protección](evidencias/I7/perfiles-y-proteccion/informe.md) y [auditoría de preparación T138–T143](evidencias/I8/20261220-T142-T143-preparacion-0d2091a8/audit.md).

## T090 · qué demostró la campaña M

La prueba con doble local pasó en 940,67 s, con 75/75 operaciones confirmadas (72 entrevistas útiles y tres entregas), tres ventanas y 941 muestras de recursos. El expediente declara 81 solicitudes HTTP correlacionadas. El CSV tiene latencia del cliente, bytes de cuerpo HTTP y espera de SQLite para 75 operaciones. Incluye bytes y duración de IPC para 12 entrevistas contextuales y tres evaluaciones, y tamaño de instantánea para tres entregas.

**Corrección del balance anterior.** Las tres filas de entrega sí contienen visibilidad desde el acuse y cotas desde el commit de aproximadamente 1.040, 1.028 y 1.026 ms, respectivamente. Son resultados del doble local, con detección por sondeo docente. El expediente no acredita el plazo real de SC-10 ni una mejora de capacidad.

El CSV deja vacías las columnas `copias_bytes`, `sondeos_internos_sqlite` y `cpu_atribuible_usec` en las 75 filas. El resumen contiene CPU agregada del cgroup compartido y el CSV contiene aperturas `BEGIN IMMEDIATE` observadas. Esas señales no identifican CPU por operación ni el número interno de sondeos del escritor. El banco crea SQLite nueva con la preparación vigente y el manifiesto no registra `user_version` ni una huella de la instantánea por entrega. Conviene fijar esos datos y confirmar si la referencia exige v28 y su orden legado antes de usarla como par de T103.

Se verificaron las cuatro huellas de [SHA256SUMS](../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090/SHA256SUMS). El expediente saneado existe en el árbol de trabajo y al corte todavía no está registrado en Git ni enlazado desde la matriz. Los originales están en un directorio temporal local. Preservarlos según el plan de custodia antes de limpiar el entorno, sin incorporar sesiones, credenciales ni material reservado. [Informe de T090](evidencias/I6/20261221-T090/informe.md) · [Manifiesto](../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090/manifiesto.json) · [CSV](../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090/datos/metricas.csv) · [Resumen](../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090/datos/resumen.json)

## Consistencia entre especificación, plan y ejecución

| ID | Categoría | Severidad | Ubicación | Hallazgo y acción |
|---|---|---|---|---|
| B1 | Ambigüedad de medición | Alta | [T090](../specs/002-optimizacion-recursos/tasks.md#L201), [contrato de validación](../specs/002-optimizacion-recursos/contracts/validacion.md#L58) | T090 pide CPU, copias, sondeos, bytes y coste, pero su fila no precisa unidades, fuente ni nivel de atribución de cada señal. Acordar denominadores, ventanas y tratamiento del solapamiento. Instrumentar la señal requerida y declarar la resolución y ausencias. |
| C1 | Evidencia insuficiente | Alta | [T090](../specs/002-optimizacion-recursos/tasks.md#L201), [resumen de campaña](../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090/datos/resumen.json) | Hay métricas funcionales de flujo y visibilidad, pero faltan observables exigidos. Completar el observador, probarlo en una serie corta y repetir M únicamente cuando la captura y su correlación estén verificadas. |
| F1 | Referencia y orden de ejecución | Alta | [T078](../specs/002-optimizacion-recursos/tasks.md#L180), [T090 y T094](../specs/002-optimizacion-recursos/tasks.md#L201), [banco M](../backend/tests/m_observado.rs#L74) | La secuencia del plan caracteriza el orden transitorio antes de migrar, mientras el banco usa el backend integrado. Verificar y documentar la revisión, esquema y regla de orden realmente medidos. Si la referencia requiere el comportamiento previo, fijar una copia reproducible de esa revisión. |
| E1 | Trazabilidad de evidencia | Media | [Índice](evidencias/README.md), [matriz](../specs/002-optimizacion-recursos/evidencias/matriz.csv), [auditoría histórica](evidencias/candidato-integrado.md) | La campaña reciente de T090 todavía no está registrada en el índice o matriz. El expediente histórico conserva un recuento anterior válido para su propia revisión. Añadir una entrada actual con estado parcial, revisión y huellas. |
| E2 | Correlación de diagnóstico | Alta | [T139](../specs/002-optimizacion-recursos/tasks.md#L271), [auditoría I8](evidencias/I8/20261220-T142-T143-preparacion-0d2091a8/audit.md) | La evidencia preparada no identifica inequívocamente las trazas originales. Resolver la correlación con custodia y conservar la procedencia al cerrar T139–T141. |

### Cobertura y restricciones

La [tabla de trazabilidad](../specs/002-optimizacion-recursos/tasks.md#L365) proporciona asociaciones explícitas para los 30 FR, los 8 NFR y los 16 SC del [inventario de especificación](../specs/002-optimizacion-recursos/spec.md#requisitos). Un barrido de rangos de esa tabla enlaza los 146 IDs de tarea. La cobertura documental es 54/54 (100 %); una asociación documentada no establece el cumplimiento del criterio. FR-019–FR-022 y SC-06/07/10 dependen, entre otras, de la cadena de evaluación de I6. FR-025–FR-027 y SC-11–SC-13 requieren las comprobaciones de I7. FR-030 y SC-16 consumen T138–T141. SC-05, SC-15, las mejoras y el cupo siguen sujetos a la suficiencia del corpus independiente y a los controles o campañas aplicables.

| Campos canónicos con identidad explícita | Definición | Tareas que citan el modelo | Resultado del cruce |
|---|---|---|---|
| `Sesion.huella`, `Sesion.vence` | [Modelo](../specs/002-optimizacion-recursos/data-model.md#L31) | T022 | Cita explícita. |
| `Intento.revision`, `Operacion.clave`, `Operacion.huella`, `Operacion.respuesta` | [Modelo](../specs/002-optimizacion-recursos/data-model.md#L32) | T023 | Cita explícita. |
| `Reserva.toma_id`, `Reserva.vence` | [Modelo](../specs/002-optimizacion-recursos/data-model.md#L34) | T024 | Cita explícita. |
| `Ejecucion.id` | [Modelo](../specs/002-optimizacion-recursos/data-model.md#L35) | T021, T080 | Cita explícita. |
| `Catalogo.version`, `Intencion.id` | [Modelo](../specs/002-optimizacion-recursos/data-model.md#L37) | T045, T061 | Cita explícita en definición compartida. |
| `Trabajo.intentos`, `Trabajo.manual`, `Trabajo.llegada_ms`, `Trabajo.secuencia` | [Modelo](../specs/002-optimizacion-recursos/data-model.md#L41) | T094 | Cita explícita. El texto distingue la llegada histórica estimada de la recepción verificada. |

No se detectaron contradicciones en las restricciones de los 15 campos denominados explícitamente ni conflictos críticos con la Constitución en el cruce realizado. Los principios de protección del anfitrión, persistencia e integridad, planificación global y trazabilidad siguen aplicando al ejecutar los controles. El modelo también contiene invariantes descritos en prosa, como la unicidad de entrega y la publicación tras cerrar post. Esos invariantes se verifican por los controles citados en el plan, sin asignarles nombres de campo que el modelo no define. La revisión identificó una ambigüedad de medición (B1) y ninguna duplicación normativa material.

## Revalidaciones ejecutadas después del corte inicial

Sobre `de5436e193d1d2aaf1ce0f07b023db7e3408afac`, las suites de I6 pasaron con E22 22/22, Evaluador 18 aprobadas y dos pruebas que requieren Qwen ignoradas, versión de rúbrica 1/1 y visibilidad backend 1/1. Se repitieron recursos y preflight (2/2), preparación (3/3), router (3/3), siete configuraciones Compose y rúbricas/actividad formal (5/5). En I8 pasaron el build, la sintaxis de tres guiones y las 12 huellas de T120. Estos resultados de preparación están en [recheck I6](evidencias/I6/20261221-recheck-current/informe.md), [revalidación I7](evidencias/I7/20261221-revalidacion/informe.md) y [revalidación I8](evidencias/I8/20261221-revalidacion/informe.md). No alteran la elegibilidad, que sigue siendo T090.

Al registrar esas evidencias en la matriz se añadió una fila por recheck con alcance explícito. El fallo de preparación inicial durante compilación paralela quedó documentado, y su repetición aislada pasó 3/3. Los perfiles Compose se validaron como configuración sin iniciar servicios. T090 sigue parcial porque su CSV de la campaña de 940 s no incluye CPU SQLite capturada, bytes de copias o sondeos internos. No trasladar resultados de código modificado a esa campaña sin volver a ejecutarla.

## Secuencia recomendada

1. **T090.** Validar el oráculo y el origen de cada métrica. Enlazar la campaña parcial y completar los observables faltantes con pruebas cortas antes de repetir la serie completa. Fijar la revisión, esquema y oferta de referencia que se reutilizarán en T103.
2. **T091–T104.** Ejecutar T091–T093 en paralelo si sus archivos y recursos son independientes. Verificar la migración y sus consumidores T094–T102. Repetir M/E12/E22 y dictaminar I6. Los resultados dirigidos previos, incluidos los 28 controles de calendarios y comparación aprobados en la sesión, sirven para identificar regresiones y preparar los expedientes.
3. **T105–T116 y T138–T143.** Avanzar I7 cuando cierre I6. Tras T102, T138 abre una rama independiente. Resolver el origen de las trazas de T139 antes de cerrar la campaña de reversión. Repetir los recorridos protegidos, restauración y auditoría en el candidato. Usar Node 24 y Chromium compatible cuando corresponda al navegador.
4. **T144–T146.** Auditar la matriz, preparar el informe funcional y el borrador del dictamen con el SHA exacto. Incorporar la decisión de Joaquín cuando el candidato sea revisable. Reportar los controles físicos pendientes como tales. Recalcular `python3 tools/flujo_m02.py estado` después de cada cierre.

## Prompt para continuar

> $speckit-implement Retoma M02 en `specs/002-optimizacion-recursos/`. Lee «avance implementacion 21 dic.md», `tasks.md` y `quickstart.md`. Consulta `python3 tools/flujo_m02.py estado`. Completa las 129 tareas funcionales hasta T146. Usa subagentes para controles independientes y centraliza las marcas y las evidencias.
>
> Empieza por T090. Conserva la serie M del 21 dic (75/75 operaciones y tres entregas visibles). Revisa la revisión, el esquema y la oferta que deben servir de referencia a T103. Completa CPU con atribución verificable, copias y sondeos del escritor según el contrato. Comprueba la correlación y los contadores en un ensayo corto antes de repetir los 940 s. Publica manifiesto, CSV e informe saneados con huellas y enlázalos desde la matriz. Conserva las ausencias como tales y documenta su causa.
>
> Cierra T091–T104 por dependencias. Reutiliza pruebas dirigidas y el recorrido docente cuando puedas comprobar su vigencia. Cubre migración 28→29, reversión, llegada y orden durables, reintentos, créditos E12, recuperación E22, publicación y repetición de M. Ejecuta T105–T116 en el alcance funcional con perfiles, restauración, degradación y retorno controlados. Tras T102, avanza T138–T143 en paralelo cuando proceda. Coteja referencias opacas con las trazas originales de T139 o genera evidencia nueva trazable en una copia. Prueba activación, reversión, rectificación, regresión transversal y CHK090.
>
> Recalcula elegibilidad tras cada cierre. Marca cada tarea únicamente con dependencias satisfechas y evidencia del criterio completo. Si un control falla, registra comando, expectativa, resultado, causa y condición de reanudación, corrígelo y continúa el trabajo independiente. Preserva C sellado y la custodia de los originales. En T144–T145 entrega la matriz auditada y el informe consolidado. Prepara el dictamen para el SHA limpio y registra la decisión de Joaquín para T146. Mantén los 17 hitos físicos, Qwen real y las conclusiones de capacidad en el alcance que les asigna el plan.
