# Índice de evidencias · Módulo 02

**Actualización integrada · 27 dic.** Candidato técnico limpio `e1a233bddfdba77163c3f9fc501b329845bdeb68` (árbol `8778f6dcf9154daac7a7cb7ab1e0b46a083d582c`), con 6 GiB de servicios y 2 GiB de margen. La [revalidación focal de T116](I9/20261227-T116-recheck-e1a233bd/README.md) pasó 68 pruebas Rust, 12 Node y Compose estático; la [repetición de T128](I9/20261227-T128-e1a233bd/README.md) completó 200/200 lecturas, 100 propias y 100 denegaciones ajenas, sin inferencias. La [verificación offline T049](I9/20261227-T049-tokenizer-e1a233bd/README.md) confirmó plantilla GGUF y BPE; T051 aún carece de vector y permiso de ensayo ligado a una solicitud concreta. El [reporte T145 actualizado](I9/20261227-T145-refresh-e1a233bd/informe.md) conserva como base el informe b87 y documenta el delta de recursos. La [preparación T146](I9/20261227-T146-preparacion-e1a233bd/registro.md) está lista, pero mantiene pendiente el dictamen explícito de Joaquín sobre este SHA. La [reanudación Qwen](I9/20261227-r4-qwen-reanudacion-e1a233bd/README.md) confirmó digest y carga sin generación; el despacho quedó cerrado por calibración pendiente. El intento rápido nuevo fue determinista. No se acreditan aceptación contextual Qwen, E12, T005/T115 ni SC-15; T090 y sus evidencias anteriores no se tocaron. El checkout principal sigue con cambios locales y no es el producto a dictaminar.

**T090 · referencia M del 23 dic.** [Expediente de cierre](I6/20261223-T090-cierre/informe.md) y [CSV de cobertura](../../specs/002-optimizacion-recursos/evidencias/I6/20261223-T090-cierre/datos/metricas.csv). Se midió la serie íntegra con doble local sobre el candidato de instrumentación, con 75/75 operaciones conciliadas y tres devoluciones detectadas por el docente. T091–T093 quedan listas para cotejar sus controles.

**Actualización del perfil · 24 dic.** El perfil vigente limita servicios a 6 GiB y reserva 2 GiB para el anfitrión (preflight mínimo 8 GiB disponibles antes de cargar). El [expediente integrado T005/T115](I9/20261224-integracion-6g-b87a49e2/T005-T115-recursos-qwen/informe.md) registra preflights aprobados, A0 con modelo contractual, y B con cuotas efectivas/swap cero. T005 permanece preliminar por oferta/calendario incompletos; T115 es load-only/idle y no acredita rendimiento bajo inferencia. A0 y B están detenidos con sus volúmenes preservados; no se ejecutó entrevista/evaluación ordinaria Qwen.

**T093 · recorrido docente del 24 dic.** [Informe y capturas](I9/20261224-T093/informe.md): lista/detalle, rectificación, publicación tras post, acceso ajeno y reenvío/ciclo pasan en Compose aislado sin inferencia.

**Estado de tareas al 24 dic.** `python3 tools/flujo_m02.py estado` informa 128/129 tareas funcionales marcadas. T146 queda como la única puerta funcional; su paquete está preparado para el producto limpio `b87a49e2` y requiere el dictamen de Joaquín sobre ese SHA y su huella de evidencia ([registro](I9/20261224-T146-preparacion-b87a49e2/registro.md), [inventario SHA-256](../../specs/002-optimizacion-recursos/evidencias/I9/20261224-T146-preparacion-b87a49e2/evidence-shas.txt)). T140/T141 están cotejadas con `b87a49e2`; la rectificación cubre una operación aislada (1/1). T142/T143 se repitieron en el candidato con E22, navegador, teclado, restauración, permisos, CHK090 y escaneo público. T144 audita 94 filas y verifica R4; T145 entrega el informe funcional para Andrés e integra T005/T115 parciales sin atribuir mejoras. La [auditoría de catálogo](I9/20261224-T121-catalogo-sc15-preparacion/informe.md) verificó 61 candidatos/líneas fuente, 43 objetivos preliminares y 26 anclas únicas; solo cuatro objetivos tienen comparación activa, y C registra cero objetivos validados y cero pares completos. Si sobreviven los 43, faltan al menos siete objetivos con respaldo clínico inequívoco. P todavía requiere T005/A0, T115 y aceptación Qwen antes de T121. El [mapa P/C](I9/20261224-b87a49e2-mapa-P-C.md) conserva C sellado. El dictamen de T146 del 22 dic sobre otro SHA es antecedente y no sustituye una decisión sobre el candidato integrado actual. La auditoría de huellas de ese corte está en [huellas históricas](I8/20261222-auditoria-huellas-historicas/informe.md).

La [actualización de T144](I8/20261222-T144-auditoria-actualizada/informe.md) registra las 159 filas de matriz y el estado de los controles tras retirar marcas. El [control de vigilancia de T114](I7/t114-vigilante-integrado.md) ejercita vencimiento automático y retorno de una entrega en el árbol de trabajo. El [estudio del escritor](I6/t090-sondeos-estudio.md) documenta la contención con el temporizador nativo y la medición de sondeos que falta.

**Alcance vigente.** T146 decide la entrega funcional según la Constitución 2.3.0. Los expedientes históricos preservan el alcance de sus pruebas. Las pruebas controladas de perfiles acreditan su configuración. La aceptación con motor real y la campaña comparativa tienen sus propios resultados pendientes.

**Cierre funcional · 22 dic 2026.** T128 se revalidó sobre `7774fc8` con 200/200 lecturas propias, cero inferencias y autorización propia/ajena 100/100. T145 consolida I6–I8 para Andrés Santos. T146 registra la aprobación funcional de Joaquín sobre el snapshot limpio `4f5377`; las limitaciones de Qwen real, Compose, perfil físico y SC-15 permanecen explícitas.

**Estado actual.** I1 tiene una referencia A0 verificada y controles previos registrados. La referencia física debe repetirse con 6 GiB para servicios más 2 GiB de margen. El [ajuste de presupuestos](../informe-ajuste-presupuestos-ram.md) separa ese contraste del avance técnico. Los resultados históricos de [Semana 17](../../specs/002-optimizacion-recursos/research.md#evidencia-que-condiciona-el-diseño) corresponden a M01.

**Reanudación 24 dic 2026.** [Resumen de implementación, SHA de coordinación y candidato, cierres, dependencias bloqueadas y condición de reanudación](I9/20261224-resumen-implementacion.md). T139 se cerró mediante replay aislado repetido en ca18f78e: 17 referencias opacas, 17 operaciones nuevas únicas, sin exportación conversacional ni correlación histórica inventada. La conclusión de preflight de 10 GiB pertenece al umbral anterior 8+2 y queda histórica; el perfil vigente es 6+2. Los ensayos reales recientes no habilitaron despacho ordinario y no acreditan SC-15.

I9 · [Preflight del perfil 6+2 tras detener la pila anterior](I9/20261224-preflight-6g-post-stop-2903c13f/informe.md). Comprobación con `causas=[]`; las cuotas y el régimen batería/pausado se validan en Compose. La instancia aún no existe y despacho no está autorizado.

[Plan de evidencias](../../specs/002-optimizacion-recursos/evidence-plan.md) · [Matriz EV01–EV16](../../specs/002-optimizacion-recursos/evidence-plan.md#matriz-de-evidencias) · [Protocolo de aceptación](../../specs/002-optimizacion-recursos/contracts/validacion.md) · [Guía de ejecución](../../specs/002-optimizacion-recursos/quickstart.md)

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

Por cada campaña, incluso interrumpida, añadir una fila con enlaces relativos al informe, manifiesto e inventario verificado. Mantener `matriz.csv` con los controles efectivamente ejecutados según el [formato de archivo](../../specs/002-optimizacion-recursos/evidence-plan.md#archivo-y-trazabilidad). Registrar `sin demostrar` si falta evidencia necesaria.

| Campaña y fecha UTC | Incremento y EV | Revisiones Git comparadas | Serie, perfil y entorno | Informe y manifiesto | Inventario y huellas | Dictamen y revisión documental |
|---|---|---|---|---|---|---|
| 20261217T124202Z-I1-1501dea0 · 2026-12-17 | I1 · EV01 parcial | A0 `ee733de7`, base documental `1501dea0` | Comprobación previa, 8 GiB declarados, sin carga | [Informe de I1](I1/20261217T124202Z-I1-1501dea0/informe.md) · [Manifiesto de referencia](../../specs/002-optimizacion-recursos/evidencias/linea-base/20261217T124202Z-I1-1501dea0/manifiesto.json) | [Inventario](../../specs/002-optimizacion-recursos/evidencias/I1/20261217T124202Z-I1-1501dea0/archivos.csv) · [Huellas](../../specs/002-optimizacion-recursos/evidencias/I1/20261217T124202Z-I1-1501dea0/SHA256SUMS) | T001–T003 verificados. T004 sigue abierto por margen insuficiente. La medición T005 queda pendiente. |
| 20261217T130123Z-I1-a71a68b1 · 2026-12-17 | I1 · EV01 parcial | A0 y A `ee733de7`, B documental `a71a68b1` | Verificación previa de 8 GiB en disco persistente | [Informe](I1/20261217T130123Z-I1-a71a68b1/informe.md) · [Lecturas](../../specs/002-optimizacion-recursos/evidencias/I1/20261217T130123Z-I1-a71a68b1/preflight.json) | [Huellas](../../specs/002-optimizacion-recursos/evidencias/I1/20261217T130123Z-I1-a71a68b1/SHA256SUMS) | Margen insuficiente en los tres brazos. T004 abierta. |
| 20261217T131908Z-I1-T004 · 2026-12-17 | I1 · EV01 parcial | A0 y A `ee733de7`, B documental `a71a68b1` | Compose estático y guardas con entradas controladas | [Informe](I1/20261217T131908Z-I1-T004/informe.md) · [Resultados](../../specs/002-optimizacion-recursos/evidencias/I1/20261217T131908Z-I1-T004/pruebas/resultados.json) | [Huellas](../../specs/002-optimizacion-recursos/evidencias/I1/20261217T131908Z-I1-T004/SHA256SUMS) | T004 cerrada técnicamente. T005 pendiente. |
| 20261217T133202Z-I1-observacion · 2026-12-17 | I1 · EV01 parcial | Base `dcd638d3` | Pruebas funcionales y dobles | [Informe](I1/20261217T133202Z-I1-observacion/informe.md) · [Resultados](../../specs/002-optimizacion-recursos/evidencias/I1/20261217T133202Z-I1-observacion/pruebas/resultados.json) | [Huellas](../../specs/002-optimizacion-recursos/evidencias/I1/20261217T133202Z-I1-observacion/SHA256SUMS) | T006–T009 verificadas. Sobrecoste físico pendiente. |

Los datos brutos quedan en el depósito privado identificado en el inventario. Comprobar la [custodia](../../specs/002-optimizacion-recursos/evidence-plan.md#custodia-y-cierre) antes de dar por cerrado un expediente. Enlazar aquí el [informe consolidado](../../specs/002-optimizacion-recursos/evidence-plan.md#informe-final-consolidado) cuando exista.

[Estado de la ejecución y criterios SC-01–SC-16](estado-implementacion.md) · [Matriz de controles ejercitados](../../specs/002-optimizacion-recursos/evidencias/matriz.csv)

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

I9 · [T005 · preparación de la referencia física A0](I9/20261224-T005-Qwen-campana-preparacion/informe.md). El protocolo está fijado. El anfitrión no pasó el preflight y la medición física permanece abierta.

I9 · [T107 · guardas de preparación y router](I9/20261224-T107-preparacion-67c5/informe.md). Ambas suites focales pasan 6/6 en `67c5e244`; falta añadir/verificar la cobertura específica de sensor, cola saturada y reapertura exigida por la tarea.

I9 · [T128 · lectura autenticada en `ca18f78e`](I9/20261224-T128-ca18f78e/informe.md). 200/200 lecturas propias, p95 de 347/311 ms, 100 accesos ajenos denegados y cero inferencias. Perfil físico y R permanecen pendientes.

I9 · [T116 · puerta funcional I7](I9/20261224-T116-ca18f78e/informe.md). Guardas, restauración y retorno quedan acreditados con dobles; el despliegue efectivo anterior se conserva como referencia y T115 físico permanece pendiente.

I9 · [T114 · retorno con vigilante y regresión backend](I9/20261224-T114-f05de19e/informe.md). El control de retorno pasó 1/1 y la regresión completa del backend 216/216, con 11 controles ignorados que requieren navegador o campaña explícita. T115 sigue pendiente.

I9 · [T108 · validación estática de siete perfiles](I9/20261224-T108-67c5e244/informe.md). Los siete perfiles pasaron `docker compose config --quiet`; no se iniciaron contenedores.

I9 · [T105 y T106 · protocolo histórico 8+2 y pruebas de perfiles](I9/20261224-T105-67c5e244/informe.md). Se fijó 67c5e244 como referencia de arranque; T106 pasó 10/10 en el checkout limpio 2903c13f. El preflight de esa fecha usó el umbral antiguo 8+2 y no cierra la serie vigente 6+2.

I8 · [T120 · recorridos aislados sobre T119 y control histórico A0](I8/20261220-T120-fd41f4e/informe.md). Los dos guiones pasaron con doble; T037/A0 permanece separado. Qwen real y el perfil físico quedan pendientes de sus controles.

I8 · [T128 · lectura B autenticada sobre T119](I8/20261220-T128-fd41f4e/informe.md). Evidencia histórica preservada: 200/200 lecturas propias en dos rondas (p95 402/386 ms), cero inferencias, 100 historiales propios y 100 accesos ajenos denegados.

I8 · [T128 · repetición sobre el candidato 7774fc8](I8/20261222-T128-candidato-7774fc8/informe.md). 200/200 lecturas propias, p95 323/311 ms, 100 historiales propios, 100 accesos ajenos denegados y cero inferencias; la campaña R y el perfil físico quedan diferidos.

I8 · [T138 · preparación de autorización formal y actividad secundaria](I8/20261219-T138-preparacion/informe.md). Cinco controles dirigidos pasan; cierre condicionado a T102.

I9 · [T138 · revalidación focal en `2903c13f`](I9/20261224-T138-2903c13f/informe.md). 5/5 controles de actividad formal y rúbricas pasan; dos suites de regresión pasan además. Evidencia ligada al SHA de producto probado.

I9 · [T139 · cierre funcional en candidato ca18f78e](I9/20261224-T139-cierre-ca18f78e/informe.md). Repetición del replay 17/17; no se reclama una correlación con IDs históricos ausentes. La auditoría de alcance y custodia está en [este informe](I9/20261224-T139-auditoria-2903c13f/informe.md).

I9 · [Revalidación focal T140/T141 en ca18f78e](I9/20261224-rechecks-T140-T141-ca18f78e/informe.md). Activación/reversión y rectificación motivada pasaron 1/1 cada una con SQLite temporal y dobles. Evidencia de prueba repetida, todavía no se marca el cierre integrado.

I9 · [Preparación de recursos, Qwen y catálogo](I9/20261224-recursos-qwen-2903c13f/informe.md). Preflight histórico bajo 8+2 en `2903c13f`: 8,56/8,58 GB disponibles frente a 10 GiB. El informe integrado de T005/T115 arriba registra la comprobación posterior bajo 6+2; no se habilitó despacho por falta de calibración vigente.

I9 · [Inventario de catálogo y bloqueo SC-15](I9/20261224-T121-catalogo-sc15-preparacion/informe.md). Confirma 61 candidatos y 43 objetivos preliminares. Cinco reglas respaldadas cubren cuatro objetivos comparables; 56 candidatos siguen sin habilitar y C permanece sellado. No se fabrican intenciones para alcanzar 50–100.

I8 · [T139 · preparación de diagnóstico sanitizada](I8/20261219-T139-preparacion/informe.md). Referencias opacas sin contenido conversacional; falta vincular operaciones a las trazas del candidato.

I8 · [T140/T141 · preparación de reversión y rectificación](I8/20261220-T140-T141-preparacion-0610e8d2/informe.md). Catálogo versionado 1/1, regresiones 6/6 y rectificación 1/1; cierre espera T139/T140.

I8 · [T142/T143 · preparación de regresión transversal y escaneo público](I8/20261220-T142-T143-preparacion-0d2091a8/audit.md). Guiones `node --check` 3/3 y escaneo del frontend 86/86 sin testigos; recuperación, navegador y CHK090 backend se repetirán tras T141.

I8 · [T142/T143 · control del candidato 7774fc8](I8/20261222-T142-T143-control-independiente/informe.md). Suite limpia 39/214/0/11, CHK090 1/1 y build/escaneo público 86 archivos, ocho testigos y cero coincidencias. T120 se conserva como antecedente de `fd41f4e`, pero no se reutiliza tras cambios en 27 fuentes de producto; no hay Chromium local para repetir el navegador sobre 7774fc8. T142 permanece abierta y T143 espera esa dependencia.

I8 · [T142 · regresión transversal en 7774fc8](I8/20261222-T142-candidato-7774fc8/informe.md). Chromium 156 ejecutó los dos guiones integrados en bases separadas (1/1, tres despachos autorizados), el control de teclado verificó 4/4 acciones y cuatro capturas; la suite frontend pasó 8/8. Se enlazan suite Rust 214/214, E22 23/23, E12, restauración y CHK090/escaneo sin duplicar. Los resultados están saneados y sus huellas pasan. Qwen real, Compose y SC-15 siguen sin demostrarse.

I8 · [T143 · CHK090 y paquete público en 7774fc8](I8/20261222-T142-T143-control-independiente/informe.md). CHK090 1/1 con ocho testigos sintéticos y cero coincidencias no autorizadas; el escaneo del paquete público registró 86 archivos, cero coincidencias y cero archivos prohibidos. T143 se cierra tras T142; la auditoría física EV16 no aplica porque no se activó campaña.

I8 · [T144 · auditoría por control y responsabilidad](I8/20261222-T144-auditoria/informe.md). Crosswalk de 62 controles A/E/R4 y 32 responsabilidades con oráculo, observado, alcance, revisión, fuente de prueba, huellas y reanudación. Dos controles pasan funcionalmente con doble; 9 esperan campaña; 36 quedan parciales y 15 R4 no son comparables sin la fuente local. A/B siguen pendientes en las 32 responsabilidades.

I8 · [T145 · informe funcional para Andrés Santos](I8/20261222-T145-informe-funcional-andres-santos/informe.md). Consolida recorrido, fidelidad, aislamiento, integridad, restauración, colas, degradación y configuración; adjunta las series y sus ausencias, enlazando la matriz auditada. T146 conserva su dictamen humano separado.

I8 · [T146 · dictamen funcional de Joaquín](I8/20261222-T146-dictamen/registro.md). Aprueba el alcance funcional para el snapshot limpio `4f53776338ae112b41a41275a708e50cec4e13c2`, con producto `7774fc8`; Qwen real, capacidad y SC-15 continúan fuera de esta aceptación.

I6 · [T090 · serie M original del 21 dic](I6/20261221-T090/informe.md). 940,67 s, 75/75 operaciones, 72 entrevistas útiles y tres entregas visibles. Se preservó el resultado y se saneó el manifiesto público; el original quedó en custodia privada por hash.

I6 · [T090 · revalidación M completa en SHA limpio](I6/20261221-T090-revalidacion-clean-2fd/informe.md). 940,76 s, 75/75, 72 útiles y tres entregas visibles; CPU SQLite atribuible en 75 filas, `user_version=29`, 78 objetos y oferta fijada. Copias, sondeos internos y CPU total por operación constan como `null` con causa. Doble local; no acredita Qwen real ni SC-15.

I6 · [T090 · repetición completa M del 22 dic](I6/20261222-candidato-7774fc8/T090-completa/informe.md). 940,54 s en `7774fc8`, 75/75, 72 útiles y tres entregas visibles; 81 HTTP correlacionadas y 810 observaciones. Esquema 29/78 y oferta lógica coinciden con el 21 dic. Manifiesto, CSV saneado e informe tienen huellas verificadas; CPU SQLite atribuible en 75/75; copias y sondeos siguen vacíos con causa.

I6 · [T103 · cotejo posterior a T102 de M/E12/E22](I6/20261222-T103-candidato-7774fc8/informe.md). Se preserva la M anterior y se repite en el candidato limpio; E12 A queda en tres aciertos y una omisión, B en un acierto, dos errores y una omisión, con contradicción ECG priorizada; puntajes 9.000/10.000 y 7.000/10.000, ocho criterios con cita propia por clase; E22 23/23. El motor real no se ejecutó.

I6 · [T090 · preflight corto del harness saneado](I6/20261221-T090-preflight-harness/informe.md). 47,55 s, mismo digest lógico de oferta, CPU en 75/75 filas y aserciones que impiden exportar prompts, respuestas, identidades o IDs.

I6 · [Recheck de controles dirigidos T091–T102 del 21 dic](I6/20261221-recheck-current/informe.md). E22 22/22, Evaluador 18 aprobadas y dos Qwen ignoradas, rúbrica 1/1 y visibilidad backend 1/1. Preparación sobre la revisión actual, pendiente de encadenar con T090 y repetir recorrido docente.

I6 · [Auditoría complementaria T091–T104](I6/20261221-auditoria-complementaria/informe.md). Añade restauración v28 con binario anterior, bordes CHK046 480/240 s, control de no copia profunda y exceso de presupuesto; recorrido Playwright docente 2fd aprobado sin inferencia.

I7 · [Revalidación preparatoria I7 del 21 dic](I7/20261221-revalidacion/informe.md). Recursos/preflight 2/2, preparación 3/3, router 3/3 y configuración de siete perfiles. No inicia contenedores ni modelo.

I7 · [Auditoría funcional I7 y CHK090](I7/20261221-auditoria/informe.md). Guardas, preparación/restauración, router y perfil estático con dobles; el preflight físico rechazó el host por Docker/disco/RAM. T114 y T143 esperan su cierre integrado en candidato limpio.

I7 · [Puerta funcional T105–T116 en candidato 7774fc8](I7/20261222-candidato-7774fc8/informe.md). Se fijó entonces el protocolo histórico de 8 GiB de servicios; no rige las series vigentes 6+2. Se cerraron perfiles, configuración, protección, degradación, restauración y retorno con entradas controladas. La sonda T114 cubre rápida, lectura, medición, registro en ficha, apunte, entrega y post durante caída, y una sola evaluación al reactivar. No se inició Compose ni Qwen; T115 conserva el contraste físico opcional pendiente.

I8 · [Revalidación preparatoria I8 del 21 dic](I8/20261221-revalidacion/informe.md). Build frontend, sintaxis de tres guiones y 12/12 huellas de T120. No sustituye recorrido de navegador ni regresión en clon limpio.

I8 · [T139 · replay trazable de 17 referencias opacas](I8/20261221-T139-replay/informe.md). 17 IDs nuevos únicos en copia, diez selecciones con hash cotejado en traza y siete rechazos sin despacho; el expediente no afirma correlación histórica.

I8 · [CHK090 · búsqueda ampliada en backend](I8/20261221-CHK090-completo-preparacion/informe.md). Ocho testigos sintéticos en una entrada no autorizada; cero coincidencias en salidas, trazas denegadas y 55 eventos, con solo el testigo autorizado en la traza docente. Espera T142 para T143.
I5 · [T088 · recorridos, A08–A10/A14 y pares con doble](I5/20261220-T088-rerun-ff970e0a/informe.md). Dos guiones de navegador 1/1; S focal T013 y T070 pasan con métricas sintéticas. La puerta T089 se registra a continuación.
I5 · [T089 · puerta funcional integrada](I5/20261220-T089-puerta-c68fa/informe.md). EV09–EV11 y EV13 cotejadas con la suite T087 y los dos guiones T088; inferencia real y mediciones físicas siguen bloqueadas hasta calibración.

I9 · [T102 · publicación y devolución tras post](I9/20261224-T102.md). Revisión 2→3 con motivo preservado, publicación docente 201, titular bloqueado mientras el post estaba pendiente y visibilidad de la revisión publicada tras omitirlo; reactivación manual contrastada con T101. El replay visual usa fixture y no se presenta como persistencia backend.

I9 · [T103 · repetición M/E12/E22 en 67c5e244](I9/20261224-T103-67c5e244.md). M 75/75, 72 entrevistas útiles, 3 entregas visibles; E22 23/23 y control E12 filtrado aprobado. Todo con doble. Qwen quedó cargado y verificado, pero despacho cerrado por calibración pendiente.

I9 · [T104 · puerta funcional I6 sobre 67c5e244](I9/20261224-T104-67c5e244.md). Se conserva cierre funcional EV06/EV11/EV12 con dobles y revisión de vigencia sobre candidato exacto. SC-07 física, aceptación Qwen y SC-15 no acreditadas.
