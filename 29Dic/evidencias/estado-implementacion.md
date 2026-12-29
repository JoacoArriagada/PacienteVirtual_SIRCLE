# Estado de implementación del Módulo 02

**Corte UTC del 18 de diciembre de 2026.** La rama es `feature/prototipo` y hay 70 de 146 tareas marcadas en Tasks. Los incrementos con pruebas parciales conservan sus puertas abiertas. La puerta técnica de I1 quedó satisfecha mediante equivalencia focal con doble. La referencia física T005 sigue pendiente. [Lista de tareas](../../specs/002-optimizacion-recursos/tasks.md) · [Cierre de I1](I1/20261217T135500Z-I1-T014-T015/informe.md)

Un control posterior corrigió la admisión de llegadas resueltas fuera de orden, el rechazo de muestras de recursos ambiguas y la conciliación de errores 5xx. Se probó en navegador la ruta contextual y la evaluación con doble autorizado; también se verificaron el modo protegido, la paridad visual y de teclado y la reserva pública. El ejecutor prepara calendarios y ráfagas M, F, R y S y contrasta condiciones de SC-15 con datos sintéticos. Las 70 marcas se conservan: estas pruebas parciales no completan las filas ni reemplazan las campañas reales. [I5](I5/20261218-avance-seguro/informe.md) · [I7](I7/20261218-sensores-incompletos/informe.md) · [I8](I8/20261218-ejecutor-parcial/informe.md)

I2 verificó la matriz de autorización, las carreras y el recorrido de migración en copia. La conciliación HTTP distingue el rechazo previo por revisión obsoleta de una respuesta incierta. Una toma sin renovación pierde el derecho a confirmar y conserva la exclusión hasta resolver su estado. [Controles T017–T020](I2/20261217T145827Z-I2-T017-T020/informe.md) · [Controles T021–T024](I2/20261217T150456Z-I2-T021-T024/informe.md)

La confirmación de entrevista conserva el desenlace junto al turno, la traza y el acuse. Al entregar, el backend invalida la toma competidora dentro del mismo commit. La API de entrevistas permite consultar el historial por páginas y autorizar una sola recuperación tras un fin comprobado. [Controles T025–T027](I2/20261217T151456Z-I2-T025-T027/informe.md)

US1 pasó el control T030. Se verificaron la revisión en el navegador, la recuperación explícita tras reabrir, 20 denegaciones entre los cinco titulares y el aislamiento hasta la entrada del doble. [Controles T028–T030](I2/20261217T152220Z-I2-T028-T030/informe.md)

Los oráculos iniciales de US4 verificaron la reanudación de encuestas y el teclado del brazalete. Quedaron reproducidos el fallo de revisión en la primera consulta de ECG y la diferencia histórica de altura del chat. [Controles T031–T033](I2/20261217T153058Z-I2-T031-T033/informe.md)

La primera lectura de ECG usa revisión y un acuse único. Razonamiento conserva los vínculos al reabrir y las encuestas rechazan revisiones obsoletas antes de cerrar una decisión nueva. [Controles T034–T036](I2/20261217T153710Z-I2-T034-T036/informe.md)

La puerta técnica de I2 quedó satisfecha con el recorrido completo de LR, la comparación visual corregida y los efectos de presión y encuestas cotejados con A0. La constatación se limita a los guiones probados con doble. [Recorrido T037](I2/20261217T154228Z-I2-T037/informe.md) · [Puerta técnica T039](I2/20261217T154430Z-I2-T038-T039/informe.md)

I3 pasó su puerta funcional de contexto. El prefijo GGUF fijado permitió identificar el alfabeto completo de byte y el marco de chat para una cota preliminar. Sigue pendiente el contraste efectivo de ambas ventanas con Ollama. I4 conserva la respuesta rápida de ensayo con procedencia. El inventario tiene cuatro objetivos comparables verificados y la insuficiencia del catálogo deja abiertos SC-05 y SC-15. [Tokenizador](I3/20261218-tokenizador/informe.md) · [Catálogo](I4/revision-T057-T063/informe.md)

I5 comprobó una entrevista contextual autorizada y una invocación por ejecución con doble. Los dos recorridos de Chromium dieron 503 bajo protección y conservaron la ruta rápida, la sesión y la entrega. I6 introdujo el orden durable y la recuperación docente. En el doble controlado, la toma renovada de más de 30 s produjo un borrador. La toma perdida conservó una sola llamada y ningún borrador. La reactivación competida produjo un único ciclo. [IPC y navegador](I5/despacho-y-navegador/informe.md) · [Evaluador](I6/cola-y-recuperacion/informe.md)

I7 verificó estáticamente los siete perfiles y los montajes de solo lectura. I8 ejecutó dos ráfagas de cien lecturas autenticadas, con cien respuestas correctas en cada una y p95 de 467 y 437 ms. No hubo cruces ni filas de ejecución, ni se deduce de esa prueba el cupo de entrevistas. También se verificó la reversión del catálogo para altas futuras y el aislamiento de una rectificación a su actividad. [Recursos](I7/perfiles-y-proteccion/informe.md) · [Lecturas](I8/20261218-b-lectura/informe.md) · [Reversión](I8/reversion-catalogo/informe.md)

## Referencia y pruebas

Se fijó A0 en `ee733de7a03083c3c1492aba041c21ed16ab37de`. La base preparada a partir de ese árbol contiene tres escenarios, 14 fuentes y cinco hechos. Las regresiones de A0 pasaron 71 pruebas Rust, ocho pruebas de frontend con Chromium y un control del ejecutor histórico con doble. Ocho pruebas Rust quedaron omitidas por su configuración. De los dos controles visuales ejecutados aparte, reserva pública pasó y paridad de Semana 5 falló por diferencia de altura del chat en A0. La comparación histórica se preserva como referencia para T033, T037 y T120. El informe registra los resultados y las huellas disponibles. [Expediente EV01](I1/20261217T124202Z-I1-1501dea0/informe.md)

## Bloqueo y capacidad

El Docker rootless aislado importó la imagen fijada de Ollama. El control previo a su arranque del 18 de diciembre midió 10.032.772 KiB disponibles frente a los 10.485.760 KiB requeridos para 8 GiB y el margen. Un control posterior registró una VM Docker de 4.152.561.664 bytes y 2.959.624 KiB libres en Windows. No se cargó Qwen en este perfil. Las campañas comparativas A/A y A/B, la capacidad individual y global de inferencia y el piloto 2–2–1 siguen pendientes. [Contrato de recursos](../../specs/002-optimizacion-recursos/contracts/recursos.md#protección-del-anfitrión) · [Control posterior](I7/20261218-sensores-incompletos/informe.md)

EV01 tiene evidencia de preparación. EV02–EV16 requieren los incrementos y campañas correspondientes. R01 se verifica antes de T087 con renovación condicional del Evaluador, ejecución superior a 30 s y pérdida de renovación. R02 rige desde I1 y reserva las inferencias de B para su planificador autorizado. [Plan de evidencias](../../specs/002-optimizacion-recursos/evidence-plan.md)

## Criterios individuales

| Criterio | Estado para M02 | Verificación pendiente |
| --- | --- | --- |
| SC-01 | Sin demostrar | Cinco marcadores, 20 denegaciones y cero cruces en todos los canales. |
| SC-02 | Sin demostrar | Recuperación, carreras, idempotencia y conciliación de todos los acuses. |
| SC-03 | Sin demostrar | Corpus L, referencias indispensables, presupuesto y ausencia de recortes silenciosos. |
| SC-04 | Sin demostrar | Selecciones respaldadas, voz, evidencia, tiempo, polaridad y validación del recorrido real. |
| SC-05 | Sin demostrar | 50–100 intenciones comunes verificadas, controles ciegos y resolución sin falsos positivos. La reserva actual es parcial. |
| SC-06 | Sin demostrar | Límites globales, orden y autorización IPC. Probar progreso, fin acreditado y no duplicación. |
| SC-07 | Sin demostrar | Ambos p95 lógicos y confirmación agregada por réplica de aceptación. |
| SC-08 | Sin demostrar | Recorrido clínico integral y paridad visual y por teclado en M02, con la diferencia histórica identificada. |
| SC-09 | Sin demostrar | Pre/post, formas opuestas, omisiones, reanudación y autonomía de la evaluación clínica. |
| SC-10 | Sin demostrar | Visibilidad docente inicial por entrega, E12 y créditos respaldados. |
| SC-11 | Sin demostrar | Arranques y restauración independientes, práctica durante caída y una sola evaluación al recuperar. |
| SC-12 | Sin demostrar | Cuotas y guardas efectivas, presión controlada sin pérdida y reducción de RAM. |
| SC-13 | Sin demostrar | Resistencia, retorno al techo de reposo, integridad y drenaje. |
| SC-14 | Umbral cumplido en un ensayo local | 200/200 lecturas propias, p95 de 467 y 437 ms y cero ejecuciones. Quedan las réplicas bajo las condiciones de aceptación. |
| SC-15 | Sin demostrar | Menos RAM, latencia e inferencias por turno útil y más capacidad en los pares equivalentes, sin regresiones de calidad o integridad. |
| SC-16 | Sin demostrar | Cambios versionados, controles inéditos y reversión sin impacto retrospectivo. |

El perfil estático de laboratorio queda preparado para la revisión técnica de T004. La línea base experimental sigue pendiente de verificar el perfil efectivo en un anfitrión apto. [Ajuste de presupuestos](../informe-ajuste-presupuestos-ram.md) [Lista de tareas](../../specs/002-optimizacion-recursos/tasks.md)
