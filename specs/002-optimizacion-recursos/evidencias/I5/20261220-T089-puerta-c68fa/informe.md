# T089 · puerta funcional I5

## Revisión fijada

La revisión de código usada por esta puerta es `c68fa1768dcefddbd309e5c18034e1e06c346670` (`feature/prototipo`). Los cambios posteriores hasta `0abbe27976555e1c7e16df6856155589e996d75d` integran documentación y evidencias I5; no alteran las fuentes funcionales del planificador ni los guiones T088. La verificación de T088 conserva su revisión de ejecución `ff970e0a82f99035e1c86167a6f5930fd3fb6a8d`; el informe T088 coteja las fuentes ejecutadas con el candidato integrado y registra los hashes.

Antes de esta puerta, `python tools/flujo_m02.py estado` informó 91/129 tareas funcionales marcadas, T089 como única fila elegible y custodia C activa. Tras marcar T089, el estado esperado es 92/129 y T090 queda elegible. El corte histórico 90/129 en los manifiestos T088 y T081–T087 corresponde a la preparación anterior al cierre integrado de T088, no al corte actual.

## Criterios cotejados

| Criterio | Evidencia vigente | Resultado |
|---|---|---|
| Controles funcionales T087 | [Informe T081–T087](../20261220-T081-T087-dirigido-ff970e0a/informe.md), [log I5](../20261220-T081-T087-dirigido-ff970e0a/pruebas/I5-rerun-ff970e0a-cargo.log), logs de planificador y recuperación E22 | Suite I5 52/52, pruebas del planificador 14/14, build ordinario PASS; renovación de toma >30 s, toma perdida, reinicio incierto y fin acreditado cubiertos con dobles. Los 31 hashes de fuente de la ejecución fueron cotejados en ese expediente. |
| Dos guiones adaptados y verificados | [Informe T088](../20261220-T088-rerun-ff970e0a/informe.md), [log navegador](../20261220-T088-rerun-ff970e0a/pruebas/T088-navegador.log), [pares](../20261220-T088-rerun-ff970e0a/datos/pares.csv), manifiesto y `SHA256SUMS` del expediente | Test integrado 1/1 PASS. Chat rápido/contextual: exactamente un despacho autorizado en un intento y lectura estudiantil de traza 403. Recorrido docente: dos despachos esperados, uno LR y uno Evaluador, con entrega y publicación. Cada guion usó su propia SQLite temporal. |
| Máximo de un turno por intento | Aserciones de llamadas esperadas en `backend/tests/navegador_m02.rs` y resultados JSON de ambos guiones T088 | Cada intento produjo solo las llamadas autorizadas para ese guion; no se reutilizó una autorización. |
| Máximo de dos pendientes totales | Controles `las_dos_plazas_pendientes_suman_entrevistas_y_evaluacion_durable` y `la_proteccion_precede_a_la_saturacion_con_dos_pendientes` en la suite integrada | La espera compartida de entrevista y evaluación tiene dos plazas; bajo protección el rechazo 503 precede al 429 por cola llena. |
| Una inferencia global | `el_evaluador_usa_el_unico_permiso_sin_perder_la_entrevista_admitida`; trazas de permiso de los dos guiones T088 | El coordinador entrega un permiso global; una ejecución incierta retiene la barrera. Las trazas de T088 terminan con fin confirmado antes de liberar. |
| Orden de autorización y barrera | [T080](../20261219-T080/informe.md), controles de revalidación, consumo de reto, EOF y recuperación en T081–T087 | Permiso global antes de toma condicional; revalidación y contexto antes de persistir barrera; autorización IPC de un uso después de la barrera; fin acreditado antes de liberar. Revalidación fallida, EOF o estado incierto no produce envío ni liberación anticipada. |
| Progreso y ausencia de duplicación | T082, T084, T085 y T087 en la suite 52/52; test de drenaje 1/1; guiones T088 | Cancelación/EOF no duplica POST; al apagar o recuperar se conserva el activo hasta su resolución; no se reenvía automáticamente tras incertidumbre. Lecturas y respuestas rápidas permitidas mantienen sus rutas. |
| Preparación segura para el motor | Control de preparación sin generación de T083, prueba de guarda y ruta rápida/protegida descritas en el informe T081–T087 | La preparación comprueba carga sin emitir texto ni habilitar agentes. La puerta no habilita IA real: costes físicos, perfil y calibración siguen sujetos a T087/T121 y al expediente I7 correspondiente. |
| Ordenación transitoria | [T078](../20261219-T078/informe.md) | Queda identificada la precedencia heredada `creado_en, entrega_id` y la primera llegada observada para nuevas entregas. T094–T095 la sustituyen con la serie M y el orden durable. |

## Dictamen de alcance

T089 queda cerrada para integración funcional con dobles: EV09–EV11 y el tramo funcional de EV13 quedan enlazados en la matriz, este informe y el índice. No se presentan los costes del doble como mediciones del servicio real. Qwen real, carga física, SC-15, cupo y mejoras comparativas siguen sin acreditar; la configuración de ensayo mantiene bloqueada la inferencia real hasta cumplir su calibración y preflight. I6 continúa por sus rutas ordinarias con dobles.

La matriz registra separadamente EV09, EV10, EV11 y EV13 para que los siguientes controles I6/I7/I8 puedan ampliar esas dimensiones sin reinterpretar esta puerta. El detalle de controles, oráculos, resultados y dependencias está en [resultados.json](resultados.json); las huellas del paquete están en [SHA256SUMS](SHA256SUMS).
