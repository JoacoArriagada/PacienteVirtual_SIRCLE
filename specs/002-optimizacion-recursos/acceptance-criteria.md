# Criterios de aceptación experimental del Módulo 02

Los CA-01 a CA-45 consolidan la propuesta de aceptación experimental aportada por Joaquín. Su aplicación se rige por la [Constitución](../../.specify/memory/constitution.md), la [especificación](spec.md#resultados-medibles), el [plan](plan.md), las [dependencias](tasks.md), el [plan de evidencias](evidence-plan.md) y los contratos de [clínica](contracts/clinica.md), [planificación](contracts/planificacion.md), [recursos](contracts/recursos.md) y [validación](contracts/validacion.md). Los vínculos FR, NFR y SC identifican dónde se define el comportamiento exigido. Los CA complementan esos documentos y mantienen sus condiciones, umbrales y alcance. T146 conserva su dictamen funcional independiente.

El [diseño V1–V6](../../Validaci%C3%B3n%20de%20los%20seis%20problemas%20del%20M%C3%B3dulo%2002.md) y la [ejecución anterior](../../Ejecuci%C3%B3n%20experimental%20del%20M%C3%B3dulo%2002.md) aportan antecedentes. Al comparar se usa el perfil contractual de 6 GiB de servicios con margen de 2 GiB, un brazo a la vez, bajo controles activos. Se fijan las revisiones, el modelo, la plantilla, el estado inicial, la oferta, la observación, los perfiles y el régimen antes de medir. Toda generación en B requiere permiso del planificador. La calibración de ensayo individual y el despacho ordinario se registran por separado.

## Entrevista contextual con Qwen real

| ID | Criterio | Umbral y verificación | FR y NFR relacionados | SC |
|---|---|---|---|---|
| CA-01 | Qwen real mediante planificador ordinario | 100 % de los controles reales exigidos con modo ordinario y trazas de permiso, revalidación, contexto y fin vinculadas a un motor y modelo verificados. Identificar aparte los ensayos restringidos. | FR-009, FR-016, FR-017, FR-025, FR-026, FR-028, NFR-007 | SC-04, SC-06 |
| CA-02 | Latencia p95 de entrevista | ≤40 s extremo a extremo con espera. Publicar la cota superior del total y de las confirmadas por réplica, contabilizando operaciones censuradas según contrato. | FR-014, FR-015, FR-029, NFR-003, NFR-006 | SC-07 |
| CA-03 | Recuperación de antecedentes indispensables | 100 % de los elementos etiquetados fuera de los tres últimos turnos en L, con negación, temporalidad, voz y procedencia. En el control real cotejar los antecedentes del contexto definitivo. | FR-010, FR-012, FR-017, NFR-001, NFR-006 | SC-03 |
| CA-04 | Respaldo de afirmaciones clínicas | 100 % de las afirmaciones visibles con fuente vigente y autorizada, en las rutas y perfiles pertinentes. Cotejar voz, negación, fase y cronología. | FR-012, FR-013, FR-025, NFR-008 | SC-04, SC-05 |
| CA-05 | Selección correcta | ≥95 % de los controles etiquetados completos, incluidas aclaraciones y abstenciones esperadas. Informar denominador, voz, clase y ruta. | FR-007, FR-008, FR-009, FR-012, NFR-008 | SC-04, SC-05 |
| CA-06 | Recortes silenciosos de contexto | Cero, incluyendo fronteras de entrada y salida. Registrar ventana efectiva, presupuesto y tokens previstos y reales. El exceso se informa antes de una inferencia incompleta. | FR-010, FR-011, FR-017, NFR-006 | SC-03 |
| CA-07 | Filtraciones entre sesiones | Cero. Buscar marcadores ajenos en entrada, salida, traza y registros, incluso tras reconexión, cambio de voz y reinicio. | FR-005, FR-010, FR-012, FR-026, NFR-001 | SC-01 |
| CA-08 | Persistencia de turnos confirmados | 100 % con turno, traza y acuse vinculados. Recuperar por reenvío o reinicio y cotejar contra el efecto original. | FR-005, FR-028, NFR-002 | SC-02, SC-11 |
| CA-09 | Agotamiento de memoria en entrevista | Cero OOM durante las corridas de entrevista válidas. Verificar cgroups, eventos, swap, sensores y configuración efectiva. | FR-025, FR-027, NFR-004, NFR-006 | SC-12, SC-13 |
| CA-10 | Muestras de calibración | ≥10 servicios completos por clase, banda y condición fría o residente para cada régimen aplicable. Conservar incertidumbre y vigencia por host, modelo, plantilla y perfil. | FR-011, FR-014, FR-019, FR-025, FR-026, NFR-003, NFR-006, NFR-007 | SC-03, SC-06, SC-07, SC-10 |

## Evaluador con Qwen real

| ID | Criterio | Umbral y verificación | FR y NFR relacionados | SC |
|---|---|---|---|---|
| CA-11 | Ventana efectiva del Evaluador | 4096 tokens verificados en la secuencia efectiva. Registrar entrada, plantilla, margen y reserva de 1400 tokens de salida según contrato. | FR-011, FR-025, NFR-006 | SC-03 |
| CA-12 | Borrador visible al docente | ≤240 s desde la primera recepción de la entrega hasta la recepción íntegra del primer positivo de lista y detalle. Observar en rondas fijas cada segundo desde t0 + 1 s. | FR-018, FR-019, FR-022, NFR-003, NFR-006 | SC-10 |
| CA-13 | Persistencia de evaluaciones | 100 % de las exigidas, conciliando evaluación, entrega, snapshot y versión de rúbrica. | FR-018, FR-020, FR-021, NFR-002 | SC-02, SC-10, SC-11 |
| CA-14 | Citas respaldadas por evidencias del intento | 100 %, con criterio, tipo de evidencia y pertenencia verificados. Evitar juicios evaluables sin fundamento propio. | FR-021, FR-028, NFR-001, NFR-008 | SC-01, SC-10 |
| CA-15 | Evaluaciones duplicadas | Cero, incluso ante reenvío o recuperación, conservando las revisiones docentes legítimas. | FR-018, FR-020, FR-022, NFR-002 | SC-02, SC-10, SC-11 |
| CA-16 | Entregas confirmadas perdidas | Cero, incluidos reinicio, restauración y fallo de inferencia. Conciliar snapshot y acuse. | FR-018, FR-020, NFR-002 | SC-02, SC-11 |
| CA-17 | Acceso no autorizado a evaluaciones | Cero, incluyendo docente ajeno, titular antes de publicación y órdenes de visibilidad del post. | FR-022, FR-024, NFR-001 | SC-01, SC-09, SC-10 |
| CA-18 | Recuperación de trabajos pendientes tras reinicio | 100 %, conciliados por entrega y toma. Conservar la barrera de fin físico y la unicidad del resultado. | FR-020, FR-026, NFR-002 | SC-02, SC-11 |
| CA-19 | Casos de referencia E12 | 2/2 con Qwen real. A obtiene tres aciertos y una brecha. B obtiene un acierto y tres brechas, con prioridad a la contradicción del ECG. | FR-021, FR-023, NFR-008 | SC-10 |
| CA-20 | Plazos simultáneos de ambas clases | Obligatorio en convivencia real. Aplicar SC-06, SC-07 y SC-10 conjuntamente en cada réplica pertinente, manteniendo el único permiso global. | FR-014, FR-016, FR-017, FR-019, NFR-003 | SC-06, SC-07, SC-10 |

## Optimización comparativa M01 frente a M02

| ID | Criterio | Umbral y verificación | FR y NFR relacionados | SC |
|---|---|---|---|---|
| CA-21 | RAM media conjunta | M02 inferior a M01 en P. Sumar cgroups disjuntos simultáneos sobre los mismos 900 s. Publicar pico simultáneo como dato adicional. | FR-027, FR-029, NFR-004, NFR-006 | SC-12, SC-13, SC-15 |
| CA-22 | p95 de entrevistas confirmadas | M02 inferior a M01 en P. Usar latencia desde la primera llegada y respuesta completa observada, con censura e incertidumbre declaradas. | FR-014, FR-028, FR-029, NFR-003, NFR-006 | SC-07, SC-15 |
| CA-23 | Inferencias por turno útil | M02 inferior a M01 en C. Incluir las llamadas fallidas en el numerador y exigir denominador útil positivo en ambos brazos. | FR-007, FR-008, FR-009, FR-029, NFR-006, NFR-008 | SC-05, SC-15 |
| CA-24 | Turnos útiles en plazo por minuto | M02 superior a M01 en P, sobre la misma oferta. Contar turnos confirmados, pertinentes, propios y dentro de plazo. | FR-014, FR-019, FR-029, NFR-003, NFR-006 | SC-06, SC-07, SC-15 |
| CA-25 | Operaciones válidas confirmadas | ≥95 % por réplica aplicable, con la población completa que requiere confirmación y desglose por clase. | FR-005, FR-014, FR-018, FR-028, NFR-002, NFR-003 | SC-02, SC-07 |
| CA-26 | Corpus independiente | 50–100 intenciones comunes autorizadas. Por intención, una referencia, dos paráfrasis inéditas de familias separadas y dos contrastes, más 80 controles del protocolo, 20 por voz. | FR-007, FR-012, FR-029, NFR-008 | SC-04, SC-05, SC-15 |
| CA-27 | Pares A/A | Cinco pares independientes por cada población primaria aplicable, previos a la evaluación A/B. Semillas 01–05. | FR-029, NFR-006, NFR-007 | SC-15 |
| CA-28 | Pares A/B | Seis pares independientes por cada población primaria aplicable. Semillas 01–06 y orden AB, BA, BA, AB, AB, BA. | FR-029, NFR-006, NFR-007 | SC-15 |
| CA-29 | Dirección de la mejora | 6/6 pares favorables por cada uno de los cuatro indicadores primarios. | FR-029, NFR-003, NFR-006, NFR-007 | SC-15 |
| CA-30 | Magnitud mediana de la mejora | Superior a la banda de ruido experimental en los cuatro indicadores. La banda se fija con el máximo entre desviación absoluta A/A y resolución, con la regla contractual de recuentos invariantes. | FR-029, NFR-006, NFR-007 | SC-15 |

## Estabilidad y escalabilidad

| ID | Criterio | Umbral y verificación | FR y NFR relacionados | SC |
|---|---|---|---|---|
| CA-31 | Concurrencia inicial | Cubrir 1, 2, 3 y 5 estudiantes en los guiones aplicables. Separar continuado, ráfaga, carga mixta y exploración. | FR-014, FR-016, FR-019, FR-029, NFR-003, NFR-007 | SC-06, SC-07, SC-10, SC-13–SC-15 |
| CA-32 | Piloto multiusuario objetivo | Cinco estudiantes en el piloto F conforme a sus modalidades, y plazos, calidad, confirmación y estabilidad simultáneos. Cualquier cupo se limita al perfil y duración acreditados. | FR-014, FR-016, FR-019, FR-029, NFR-003, NFR-007 | SC-06, SC-07, SC-10, SC-12, SC-13, SC-15 |
| CA-33 | Resistencia | Medir a 15, 30 y 60 min según el perfil y sus cortes, con carga, exposición, drenaje y guardas documentados. | FR-025, FR-027, FR-029, NFR-004, NFR-006 | SC-12, SC-13 |
| CA-34 | Aislamiento entre estudiantes | 100 % de los controles. Ejecutar 20/20 denegaciones cruzadas y buscar marcadores en los destinos protegidos. | FR-005, FR-010, FR-021, FR-022, NFR-001 | SC-01, SC-13 |
| CA-35 | Pérdida de operaciones confirmadas | Cero a través de drenaje, presión, reinicio o restauración, con reconciliación de efectos y acuses. | FR-005, FR-018, FR-020, NFR-002 | SC-02, SC-11–SC-13 |
| CA-36 | Caídas por agotamiento de memoria | Cero en las réplicas. Comprobar eventos y estado de los servicios, incluidos los detenidos. | FR-025, FR-027, NFR-004, NFR-006 | SC-12, SC-13 |
| CA-37 | Paradas preventivas en réplica de aceptación | Cero. Toda intervención invalida la réplica afectada y se archiva con motivo y alcance. Las pruebas de protección se identifican por separado. | FR-026, FR-027, NFR-003, NFR-006 | SC-12, SC-13, SC-15 |
| CA-38 | Retorno de memoria tras actividad | Dentro de la banda de reposo a igual residencia, con techo y variación fijados mediante cinco ventanas base y retorno en cada ciclo contractual. | FR-027, FR-029, NFR-004, NFR-006 | SC-13, SC-15 |
| CA-39 | Conciliación de oferta y resultados | 100 % de operaciones ofrecidas conciliadas, con desenlace o estado verificable al corte. Publicar oferta, admisión, rechazos, ejecución, confirmaciones y pendientes. | FR-005, FR-028, FR-029, NFR-002, NFR-006 | SC-02, SC-07, SC-15 |

## Mejoramiento supervisado

| ID | Criterio | Umbral y verificación | FR y NFR relacionados | SC |
|---|---|---|---|---|
| CA-40 | Trazabilidad de cambios aprobados | 100 % de los cambios reutilizables con diagnóstico, fuente, decisión motivada, versión y comparación inédita. | FR-028, FR-030, NFR-007, NFR-008 | SC-16 |
| CA-41 | Alteraciones retrospectivas | Cero en sesiones previas. Cotejar vínculos, versiones y fundamentos antes y después de la activación y la reversión. | FR-022, FR-030, NFR-002, NFR-008 | SC-02, SC-16 |
| CA-42 | Cambios automáticos sin supervisión | Cero a partir de conversaciones, errores o rectificaciones individuales. Revisar la frontera de activación. | FR-022, FR-030, NFR-008 | SC-16 |
| CA-43 | Reversión correcta de versiones | 100 % de los controles. Verificar efecto en altas nuevas e invariancia de intentos existentes. | FR-030, NFR-002, NFR-008 | SC-16 |
| CA-44 | Mejora ante variantes inéditas | V2 superior a V1 para el objetivo corregido, con control ciego sobre familias inéditas y trazabilidad al diagnóstico. V1 y V2 identifican aquí revisiones del comportamiento. | FR-007, FR-028, FR-030, NFR-008 | SC-04, SC-16 |
| CA-45 | Regresiones clínicas injustificadas | Cero en la comparación y la revisión supervisada. Conservar fidelidad, calidad, autorización y controles previos y registrar todo cambio clínico con su fuente. | FR-012, FR-013, FR-021, FR-029, FR-030, NFR-005, NFR-008 | SC-04, SC-05, SC-10, SC-15, SC-16 |

## Registro y decisión

En la [matriz de ejecución](evidencias/orquestacion-experimental/matriz-ca.csv), cada criterio conserva prueba y comando, revisión, configuración efectiva, oráculo, resultado observado, evidencia y dictamen. Cuando hay controles con alcance distinto se consigna cuál se ejecutó y cuál queda por demostrar.

- **APROBADO**. Evidencia del alcance exigido en la revisión y configuración declaradas, con criterio satisfecho.
- **FALLIDO**. Un control válido observó un incumplimiento concreto dentro de su alcance.
- **BLOQUEADO**. Una dependencia o guarda impidió ejecutar el control de aceptación.
- **NO CONCLUYENTE**. Existe observación, pero sus muestras, alcance, equivalencia o instrumentación no permiten verificar el criterio completo.

Una prueba preparada, ignorada o ejecutada con un doble no acredita un CA que requiere Qwen real. El dictamen de entrevista combina CA-01–CA-10 con la repetición del control real. El de Evaluador abarca CA-11–CA-20 con Qwen real. La optimización exige los cuatro indicadores de CA-21–CA-24 y las condiciones de CA-25–CA-30, con la integridad, calidad, aislamiento y estabilidad exigidos por CA-31–CA-45 y la especificación. Una diferencia de RAM o latencia debe superar la banda experimental establecida. No se fija otro porcentaje mínimo de mejora.
