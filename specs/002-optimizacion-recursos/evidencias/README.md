# Índice de evidencias · Módulo 02

**T090 · referencia M del 23 dic.** [Expediente de cierre](I6/20261223-T090-cierre/informe.md) y [CSV de cobertura](I6/20261223-T090-cierre/datos/metricas.csv). Se midió la serie íntegra con doble local sobre el candidato de instrumentación, con 75/75 operaciones conciliadas y tres devoluciones detectadas por el docente. T091–T093 quedan listas para cotejar sus controles.

**Alcance vigente.** T146 decide la entrega funcional según la Constitución 2.2.0. Los expedientes históricos preservan el alcance de sus pruebas. Las pruebas controladas de perfiles acreditan su configuración. La aceptación con motor real y la campaña comparativa tienen sus propios resultados pendientes.

**Estado actual.** I1 tiene una referencia A0 verificada y controles previos registrados. El perfil de 8 GiB sigue pendiente de validación efectiva. Los asientos siguientes conservan las decisiones de sus fechas. El [ajuste de presupuestos](../informe-ajuste-presupuestos-ram.md) separa ese contraste del avance técnico. Los resultados históricos de [Semana 17](../research.md#evidencia-que-condiciona-el-diseño) corresponden a M01.

[Plan de evidencias](../evidence-plan.md) · [Matriz EV01–EV16](../evidence-plan.md#matriz-de-evidencias) · [Protocolo de aceptación](../contracts/validacion.md) · [Guía de ejecución](../quickstart.md)

## Destinos previstos

Crear cada carpeta cuando se disponga del primer expediente. La línea base contiene los datos de referencia compartidos. Los informes de incremento apuntan a esas referencias.

| Destino | Qué localizar | Evidencias |
|---|---|---|
| `linea-base/` | M01 fijado, fuentes históricas separadas, configuración reproducida y calibración | EV01 |
| `I1/` | Instrumentación y control de variación | EV01 |
| `I2/` | Integridad, aislamiento y continuidad | EV02, EV03, EV06, EV14 |
| `I3/` | RAM, contexto, cachés y consultas | EV04–EV06 |
| `I4/` | Intenciones, versiones y ahorro de inferencias | EV07–EV09 |
| `I5/` | Admisión, FIFO, permisos y recuperación | EV09–EV11, EV13 |
| `I6/` | Evaluación concurrente y revisión docente | EV06, EV11, EV12 |
| `I7/` | Recursos, arranque, guardas y resistencia | EV13, EV15 |
| `I8/` | Aceptación comparativa, regresiones e informe final | EV08, EV09, EV14–EV16 |

## Registro de campañas

Por cada campaña, incluso interrumpida, añadir una fila con enlaces relativos al informe, manifiesto e inventario verificado. Mantener `matriz.csv` con los controles efectivamente ejecutados según el [formato de archivo](../evidence-plan.md#archivo-y-trazabilidad). Registrar `sin demostrar` si falta evidencia necesaria.

| Campaña y fecha UTC | Incremento y EV | Revisiones Git comparadas | Serie, perfil y entorno | Informe y manifiesto | Inventario y huellas | Dictamen y revisión documental |
|---|---|---|---|---|---|---|
| 20261217T124202Z-I1-1501dea0 · 2026-12-17 | I1 · EV01 parcial | A0 `ee733de7`, base documental `1501dea0` | Comprobación previa, 8 GiB declarados, sin carga | [Informe de I1](I1/20261217T124202Z-I1-1501dea0/informe.md) · [Manifiesto de referencia](linea-base/20261217T124202Z-I1-1501dea0/manifiesto.json) | [Inventario](I1/20261217T124202Z-I1-1501dea0/archivos.csv) · [Huellas](I1/20261217T124202Z-I1-1501dea0/SHA256SUMS) | T001–T003 verificados. T004 sigue abierto por margen insuficiente. La medición T005 queda pendiente. |
| 20261217T130123Z-I1-a71a68b1 · 2026-12-17 | I1 · EV01 parcial | A0 y A `ee733de7`, B documental `a71a68b1` | Verificación previa de 8 GiB en disco persistente | [Informe](I1/20261217T130123Z-I1-a71a68b1/informe.md) · [Lecturas](I1/20261217T130123Z-I1-a71a68b1/preflight.json) | [Huellas](I1/20261217T130123Z-I1-a71a68b1/SHA256SUMS) | Margen insuficiente en los tres brazos. T004 abierta. |
| 20261217T131908Z-I1-T004 · 2026-12-17 | I1 · EV01 parcial | A0 y A `ee733de7`, B documental `a71a68b1` | Compose estático y guardas con entradas controladas | [Informe](I1/20261217T131908Z-I1-T004/informe.md) · [Resultados](I1/20261217T131908Z-I1-T004/pruebas/resultados.json) | [Huellas](I1/20261217T131908Z-I1-T004/SHA256SUMS) | T004 cerrada técnicamente. T005 pendiente. |
| 20261217T133202Z-I1-observacion · 2026-12-17 | I1 · EV01 parcial | Base `dcd638d3` | Pruebas funcionales y dobles | [Informe](I1/20261217T133202Z-I1-observacion/informe.md) · [Resultados](I1/20261217T133202Z-I1-observacion/pruebas/resultados.json) | [Huellas](I1/20261217T133202Z-I1-observacion/SHA256SUMS) | T006–T009 verificadas. Sobrecoste físico pendiente. |

Los datos brutos quedan en el depósito privado identificado en el inventario. Comprobar la [custodia](../evidence-plan.md#custodia-y-cierre) antes de dar por cerrado un expediente. Enlazar aquí el [informe consolidado](../evidence-plan.md#informe-final-consolidado) cuando exista.

[Estado de la ejecución y criterios SC-01–SC-16](estado-implementacion.md) · [Matriz de controles ejercitados](matriz.csv)

[Auditoría del candidato integrado y condiciones de reanudación por ID](candidato-integrado.md).

T010 · [Visibilidad docente con dobles](I1/20261217T134500Z-I1-T010/informe.md).

T011 · [Captura de recursos con entradas simuladas](I1/20261217T140000Z-I1-T011/informe.md).

T012–T013 · [Ejecutor focal y conciliación con dobles](I1/20261217T134809Z-I1-T012-T013/informe.md).

T014–T015 · [Equivalencia focal y cierre técnico de I1](I1/20261217T135500Z-I1-T014-T015/informe.md).

T016 · [Referencia funcional de sesiones y concurrencia](I2/referencia-T016/informe.md).

T017–T020 · [Controles de acceso, carreras, navegador y restauración](I2/20261217T145827Z-I2-T017-T020/informe.md).

T021–T024 · [Migración, autorización y vigencia de la reserva](I2/20261217T150456Z-I2-T021-T024/informe.md).

T025–T027 · [Confirmación, entrega y conciliación por API](I2/20261217T151456Z-I2-T025-T027/informe.md).

T028–T030 · [Reanudación del cliente y controles de US1](I2/20261217T152220Z-I2-T028-T030/informe.md).

T031–T033 · [Oráculos de valoración, encuestas y recorrido visual](I2/20261217T153058Z-I2-T031-T033/informe.md).

T034–T036 · [Revisión de valoración, razonamiento y encuestas](I2/20261217T153710Z-I2-T034-T036/informe.md).

T037 · [Recorrido clínico de LR con doble](I2/20261217T154228Z-I2-T037/informe.md).

T038–T039 · [Comparación funcional y puerta técnica de I2](I2/20261217T154430Z-I2-T038-T039/informe.md).

T043 · [Frontera IPC en solicitudes y respuestas](I3/encuadre-T043/informe.md).

T040–T041 · [Referencia aislada y oráculo de contexto con 30, 50 y 100 turnos](I3/referencia-T040/informe.md).

T042 · [Presupuesto y fronteras con contador aislado](I3/fronteras-T042/informe.md).

T044–T047 · [Migración contextual, conexiones y procedencia](I3/sqlite-T044-T047/informe.md).

T048 · [Proyección selectiva y persistencia de referencias](I3/proyeccion-T048/informe.md).

T050 · [Límites HTTP e IPC y control independiente de tokens](I3/transporte-T050/informe.md).

T049 pendiente y T051 aislada · [Cotejo de presupuesto y motivo de calibración pendiente](I3/contraste-T049-T051/informe.md).

T049 · [Inspección reproducible del vocabulario y la plantilla GGUF](I3/20261218-tokenizador/informe.md).

T052 parcial, T053 y T054 · [Contexto prolongado, retención y atribución](I3/residencia-T052-T054/informe.md).

T055 · [Puerta técnica de I3 y pendientes experimentales](I3/puerta-T055/informe.md).

I4 · [Catálogo curado y enrutamiento probado en aislamiento](I4/catalogo-T057-T064/informe.md).

I4 · [Revisión de reglas, inventario y cobertura del subconjunto](I4/revision-T057-T063/informe.md).

I5 · [Ingreso, autorización IPC y recuperación del Evaluador](I5/barrera-y-canales/informe.md).

I5 · [Despacho controlado y recorridos de navegador protegidos](I5/despacho-y-navegador/informe.md).

I6 · [Orden durable, plazos y recuperación docente](I6/cola-y-recuperacion/informe.md).

I7 · [Presupuestos configurables y protección en pruebas focalizadas](I7/perfiles-y-proteccion/informe.md).

I8 · [Ensayo focal de lectura autenticada con 100 sesiones](I8/20261218-b-lectura/informe.md).

I8 · [Reversión de catálogo y aislamiento de rectificaciones](I8/reversion-catalogo/informe.md).

I5 · [Admisión y recorridos integrados con doble](I5/20261218-avance-seguro/informe.md). Controles parciales de T067, T071 y T088.

I7 · [Lecturas ambiguas en la protección de recursos](I7/20261218-sensores-incompletos/informe.md). Controles parciales de T106, T107 y T112.

I8 · [Calendarios, ráfagas, conciliación y dictamen de SC-15 con datos sintéticos](I8/20261218-ejecutor-parcial/informe.md). T117–T119 continúan abiertas.

I3 · [Renderizado y ventanas del motor real sin generación](I3/20261218-render-ollama/informe.md). El contraste autorizado de servicio continúa pendiente.

I3 · [Reconciliación de T049, T052 y T055 y preflight de T005](I3/20261219T012710Z-I3-reconciliacion/informe.md).

I3 · [T052 y revalidación de la puerta funcional T055](I3/20261219T013000Z-I3-T052-T055/informe.md).

I4 · [Revalidación funcional y comprobación de perfiles](I4/20261219-revalidacion-funcional/informe.md).

I4 · [Contraste local de variantes en catálogo legado y de ensayo](I4/20261219-variantes-legado/informe.md).

I4 · [Cierre del literal legado y regresión funcional](I4/20261219-literal-doble/informe.md).

I4 · T068 y T069 · [Revisión ciega sellada, cotejo y puerta técnica del catálogo de ensayo](I4/20261219-validacion-fuera-de-c/informe.md).

I4 · [Reconciliación de once marcas heredadas](I4/20261219-validacion-fuera-de-c/dependencias.md).

I5 · [Preparación de los controles de planificación y recuperación](I5/20261219-preparacion-controles/informe.md).

I5 · [T070 · competencia con doble, reloj y oferta fijada](I5/20261219-t070-planificador-doble/informe.md). La referencia real M01 queda separada para T121.
I5 · [T071–T074 · admisión, IPC, protección y recuperación](I5/20261219-07630839-T071-T074/informe.md). Resultados dirigidos con dobles y SQLite aislado; sin tráfico real.
I5 · [T075 · llegada, época y primera recepción durable](I5/20261219-e99af798-T075/informe.md). Cota no bloqueante, reloj regresivo y conservación de llegada tras reenvío/reinicio.
I5 · [T076 · coordinación FIFO y transiciones observables](I5/20261219-3a48c5d8-T076/informe.md). Tres colas, dos pendientes y permiso único.
I5 · [T077 · cotas, evaluación urgente y recuperación expresa](I5/20261219-1d3b1fde-T077/informe.md). Plazos proyectados en ambos órdenes, rechazo protegido y recuperación de un solo uso tras 40 s.
I5 · [T078 · llegada durable, última salida y evaluación tardía](I5/20261219-T078/informe.md). Orden legado, llegada observada, límite sin reinicio, inviabilidad registrada y activo protegido.

I5 · [T079 · coordinador Tokio integrado](I5/20261219-T079/informe.md). Un coordinador compartido, permiso global y despertar por notificación o temporizador verificados con dobles.

I5 · [T080 · preparación de permiso y proyección](I5/20261219-T080-preparacion/informe.md). Preparación anterior a la aclaración del orden; véase el cierre vigente abajo.

I5 · [T080 · permiso, toma y proyección contextual](I5/20261219-T080/informe.md). Secuencia alineada con contrato, rechazo antes del POST y proyección única con doble.

I5 · [T085 · preparación de drenaje protegido](I5/20261220-T085-preparacion-0b6705cd/informe.md). El cierre de admisión y espera de fin acreditado pasa 1/1; T085 conserva dependencia abierta en T084.

I5 · [T081–T087 · permisos, recuperación, FIFO y guardas](I5/20261220-T081-T087-dirigido-ff970e0a/informe.md). Suite dirigida 52/52; filas T081–T087 integradas con hashes de 31 fuentes. T088 navegador y puerta T089 siguen abiertas.

I6 · [Preparación de controles dirigidos T097–T098](I6/20261219-preparacion-T097-T098/informe.md). Cuatro bordes funcionales con dobles sobre `b3f42dc6`; las dependencias y la campaña M siguen abiertas.

I7 · [Guardas, recursos y restauración con dobles](I7/20261219-guardas-copia/informe.md). Preparación; T105–T116 siguen abiertas por dependencias y controles posteriores.

I7 · [Addenda de integración de preflight y estado público](I7/20261219-guardas-c0400289/informe.md). Candidato `1385bfc7`; pruebas dirigidas aprobadas, sin afirmar despliegue ni restauración.

I7 · [T107 · preparación de preflight y recuperación](I7/20261220-T107-preparacion-0b6705cd/informe.md). 14/14 controles dirigidos con dobles; cierre condicionado a T105.

I7 · [T106 · lecturas, presión y guardas de recursos](I7/20261220-T106-preparacion-6bbcdc45/informe.md). El preflight rechaza lecturas futuras/vencidas; pruebas dirigidas Rust 10/10 y Node 10/10. Cierre condicionado a T105.

I7 · [T108 · perfiles y límites Compose](I7/20261220-T108-preparacion-6bbcdc45/informe.md). Los ocho perfiles configuran cuotas, memswap y exposición esperadas; verificación estática 8/8. Cierre condicionado a T106 y T107.

I8 · [Controles aislados de T117, T118 y T137](I8/20261219-controles-aislados/informe.md).

I8 · [Candidato limpio del ejecutor y oráculos T119](I8/20261219-ejecutor-oraculos/informe.md).

I8 · [Preparación de navegador con doble para T120](I8/20261219-preparacion-navegador/informe.md).

I8 · [T120 · recorridos aislados sobre T119 y control histórico A0](I8/20261220-T120-fd41f4e/informe.md). Los dos guiones pasaron con doble; T037/A0 permanece separado. Qwen real y el perfil físico quedan pendientes de sus controles.

I8 · [T128 · lectura B autenticada sobre T119](I8/20261220-T128-fd41f4e/informe.md). 200/200 lecturas propias en dos rondas (p95 402/386 ms), cero inferencias, 100 historiales propios y 100 accesos ajenos denegados; R y el perfil físico quedan diferidos.

I8 · [T138 · preparación de autorización formal y actividad secundaria](I8/20261219-T138-preparacion/informe.md). Cinco controles dirigidos pasan; cierre condicionado a T102.

I8 · [T139 · preparación de diagnóstico sanitizada](I8/20261219-T139-preparacion/informe.md). Referencias opacas sin contenido conversacional; falta vincular operaciones a las trazas del candidato.

I8 · [T140/T141 · preparación de reversión y rectificación](I8/20261220-T140-T141-preparacion-0610e8d2/informe.md). Catálogo versionado 1/1, regresiones 6/6 y rectificación 1/1; cierre espera T139/T140.

I8 · [T142/T143 · preparación de regresión transversal y escaneo público](I8/20261220-T142-T143-preparacion-0d2091a8/audit.md). Guiones `node --check` 3/3 y escaneo del frontend 86/86 sin testigos; recuperación, navegador y CHK090 backend se repetirán tras T141.
I5 · [T088 · recorridos, A08–A10/A14 y pares con doble](I5/20261220-T088-rerun-ff970e0a/informe.md). Dos guiones de navegador 1/1; S focal T013 y T070 pasan con métricas sintéticas. La puerta T089 se registra a continuación.
I5 · [T089 · puerta funcional integrada](I5/20261220-T089-puerta-c68fa/informe.md). EV09–EV11 y EV13 cotejadas con la suite T087 y los dos guiones T088; inferencia real y mediciones físicas siguen bloqueadas hasta calibración.
