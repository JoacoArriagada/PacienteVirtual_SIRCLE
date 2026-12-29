# Informe funcional consolidado M02 · Andrés Santos · 22 dic 2026

## Dictamen de alcance

La revisión de producto validada es `7774fc8fe3e386bf955eb730e66d44507e214cba`. Las evidencias funcionales enlazadas corresponden a este candidato o identifican expresamente una fixture/copia o una revisión histórica. El recorrido docente, la repetición M, la lectura autenticada B, E12/E22, la regresión transversal, CHK090 y la auditoría de matriz tienen resultados comprobables.

La evidencia permite presentar a Joaquín una **aprobación funcional acotada**. No se interpreta como aceptación técnica con Qwen real, Compose activo, estabilidad física, capacidad de cinco estudiantes, reducción de recursos ni cumplimiento de SC-15. Esos resultados siguen separados en el plan. El dictamen T146 debe quedar vinculado al SHA limpio que se registre.

## Revisión y recorrido integrado

El candidato de producto quedó fijado en SHA `7774fc8fe3e386bf955eb730e66d44507e214cba`. El árbol de ejecución del candidato estuvo limpio antes y después de las pruebas de código. La suite de backend terminó con 39 suites, 214 aprobadas, 0 fallidas y 11 ignoradas; las pruebas frontend pasaron 8/8. Las once ignoradas dependen de motor real, históricos reservados o controles experimentales y no cuentan como aprobadas.

El E2E de Chromium pasó 1/1 con bases independientes, permisos de un solo uso y doble local. Recorrió rápido/contextual, pre, registro, entrega, evaluación y publicación docente. Hubo tres despachos autorizados; la revisión 2 se publicó con 100/100. El control de teclado pasó 4/4 acciones con foco visible, una entrada local de historial y cero llamadas al API. Las capturas y salidas saneadas tienen huellas en el paquete T142.

## I6 · serie M, evaluación y recuperación

La serie M del 21 dic se conserva intacta: 940,76 s, 75/75 operaciones, 72 entrevistas útiles y tres entregas visibles. La repetición posterior a T102 se ejecutó sobre el candidato actual:

| Serie | Duración | Operaciones | Útiles | Entregas visibles | Visibilidad desde acuse |
|---|---:|---:|---:|---:|---|
| 21 dic | 940,76 s | 75/75 | 72 | 3/3 | 1.028,038 / 1.019,338 / 1.023,849 ms |
| 22 dic, SHA 7774fc8 | 940,54 s | 75/75 | 72 | 3/3 | 1.021,433 / 1.017,774 / 1.021,844 ms |

La serie actual correlaciona 81 solicitudes HTTP, 810 observaciones de servidor y 941 muestras de recursos. Conserva `user_version=29`, 78 objetos y el digest lógico de oferta fijado. CPU SQLite se atribuye a 75/75 filas: 1.195.899 µs acumulados, mínimo 4.345 y máximo 48.620 µs. Esa métrica cubre solo las clausuras SQLite síncronas, no CPU total de operación. `copias_bytes` y `sondeos_internos_sqlite` permanecen vacíos en las 75 filas: el contrato no expone clonaciones/asignaciones exhaustivas ni el contador nativo del callback `busy_timeout`. No se imputan esos valores.

T091–T102 se consolidaron por dependencias con pruebas dirigidas y reuso explícito del recorrido docente cuando su SHA y entorno están identificados. La migración v28→v29, repetición y restauración de copia v28 conservaron integridad y compatibilidad del binario anterior. Los controles dirigidos cubren llegada y orden durables, FIFO, reintentos, resultados tardíos, barreras, revisión/publicación e idempotencia. E22 pasó 23/23 en la revisión funcional actual. El recorrido docente de rectificación/publicación reutilizado identifica su SHA `2fd3586`; no se atribuye a `7774fc8` como navegador. En el candidato actual, E12 A observó 3 aciertos y 1 omisión (9.000/10.000); E12 B, 1 acierto, 2 errores y 1 omisión (7.000/10.000). Las ocho citas cotejadas por clase remiten a registros del propio intento. La contradicción ECG tuvo prioridad. Los controles usan dobles; Qwen real no fue invocado.

## I7 · perfiles, protección, degradación y restauración

El candidato cubre configuración por defecto y siete perfiles adicionales, 8/8 controles; los repartos, guardas, degradación, recuperación, restauración en copia y retorno se ejercitaron con entradas controladas y dobles. El recorrido T114 incluye lectura/rápida, medición, ficha, apunte, entrega y post durante degradación, cero evaluaciones mientras el motor está caído y una sola evaluación al retornar el doble. La transición manual del caso integrado se prepara en SQLite de ensayo; no demuestra disparo automático por tiempo.

El preflight físico requirió 10 GiB disponibles para el perfil de 8 GiB más margen y observó 9,82 GiB. Docker/cgroups y disco no quedaron verificados. No se inició Compose, no se cargó el modelo y no se midieron cuotas efectivas, arranque físico ni respuesta contextual. T115 queda como hito futuro opcional, no como parte de este informe funcional.

## I8 · lectura B, regresión, privacidad y catálogo

T128 se repitió ahora en `7774fc8`: 200/200 lecturas propias en dos rondas; p95 323/311 ms frente a referencias históricas 438/384 ms; 100 historiales propios, 100 accesos ajenos denegados, cero cruces, cero duplicados y cero intervalos de inferencia. Las diferencias de latencia son descriptivas, sin conclusión de mejora o hardware. Node pasó 28/28 pruebas de perfil/comparación y Rust pasó 5/5 pruebas de autorización tras reanudar el primer intento bloqueado por bind de loopback en sandbox.

T138 pasó 5/5 controles de rúbrica/actividad formal; T139 genera 17 referencias opacas nuevas en una copia: 10 selecciones cotejadas con hashes de fuente en trazas nuevas y 7 rechazos sin despacho. No se recuperó una relación histórica referencia→ID de operación: el replay no afirma esa equivalencia. T140 verifica activación para altas nuevas y reversión sin alterar intentos/entrega anteriores; T141 verifica una rectificación aceptada con motivo, autorización, evidencia propia y segunda revisión. Las pruebas de T138–T141 se documentan en las revisiones/fixtures que sus informes identifican.

T142 pasó navegador, teclado y regresión transversal; T143 pasó CHK090 con ocho testigos sintéticos y cero coincidencias, además del escaneo del paquete público (86 archivos, cero testigos y cero archivos prohibidos). T144 revisa 62 controles A/E/R4 y 32 responsabilidades. Su CSV distingue 2 controles funcionales con doble, 36 parciales, 9 pendientes de campaña y 15 R4 no comparables porque la fuente R4 no está disponible. Las 32 responsabilidades A/B quedan pendientes como resultados individuales; 30 pruebas verdes históricas de T003 pertenecen solo a A0 y dos responsabilidades de A0 seguían pendientes.

## Evidencias principales

- [T090 · repetición M, CPU y ausencias](../../I6/20261222-candidato-7774fc8/T090-completa/informe.md) · [T103 · M/E12/E22](../../I6/20261222-T103-candidato-7774fc8/informe.md)
- [T091–T104 · suite del candidato](../../I6/20261222-candidato-7774fc8/informe.md) · [auditoría complementaria](../../I6/20261221-auditoria-complementaria/informe.md)
- [T105–T116 · perfiles, protección y restauración](../../I7/20261222-candidato-7774fc8/informe.md)
- [T120/T142 · navegador y regresión transversal](../20261222-T142-candidato-7774fc8/informe.md) · [T128 · lecturas B actuales](../20261222-T128-candidato-7774fc8/informe.md)
- [T139 · replay trazable nuevo](../20261221-T139-replay/informe.md) · [T138/T140/T141 · auditoría y complemento](../20261221-auditoria-138-141/informe.md)
- [T143 · CHK090/escaneo público](../20261222-T142-T143-control-independiente/informe.md) · [T144 · auditoría de controles](../20261222-T144-auditoria/informe.md)
- [Matriz EV01–EV16](../../../../specs/002-optimizacion-recursos/evidencias/matriz.csv) · [índice](../../README.md)

## Desviaciones y condición de continuidad

| Elemento no demostrado | Estado documentado | Condición para reanudarlo |
|---|---|---|
| Qwen real y aceptación técnica real | No ejecutados; los dobles no se equiparan al motor | Anfitrión apto, perfil y guardas verificados, calibración y controles físicos requeridos por T087–T089 |
| T115, Compose/cgroups y perfil físico | No ejecutados por margen/visibilidad insuficientes del host | Host con Docker/cgroups legibles, disco verificado y margen de memoria exigido |
| SC-15, mejoras, cupo y estabilidad/capacidad | Sin demostrar; las series físicas opcionales no se sustituyeron | Decidir/activar la campaña y completar sus hitos elegibles en orden |
| T090 copias/sondeos internos | Ausentes según contrato; no hay contador exhaustivo | Añadir instrumentación que observe esas magnitudes sin inferirlas de proxies |
| Correlación histórica de IDs opacos de T139 | No recuperada; evidencia actual relaciona IDs nuevos y trazas nuevas | Obtener una traza original custodio-aprobada con IDs correlacionables o repetir una evidencia trazable en copia |
| Referencias normativas R4 | 15 no comparables; documento fuente ausente del workspace | Incorporar la fuente autorizada y repetir la comparación sin inventar equivalencias |

Los 17 hitos futuros opcionales permanecen abiertos: T005, T115, T121–T127 y T129–T136. La entrega funcional no depende de sus marcas. C sellado y los originales permanecen bajo custodia; sus ausencias no se convierten en aprobaciones.

## Preparación para T146

Este informe consolida evidencia funcional para que Joaquín dicte sobre el candidato limpio identificado. La decisión propuesta para T146 es **aprobar la entrega funcional con las desviaciones anteriores explícitas**. La aceptación con Qwen real, el perfil físico y SC-15 conservan su estado independiente. El dictamen registrado debe guardar responsable, SHA limpio, decisión, referencia a este informe y su huella.
