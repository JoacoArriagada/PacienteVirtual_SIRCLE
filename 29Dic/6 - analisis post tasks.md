# Análisis transversal posterior a Tasks · Módulo 02

**Paciente Virtual SIRCLE** · `002-optimizacion-recursos` · 17 de diciembre de 2026  
**Constitución vigente** 2.1.1 · **Rama revisada** `feature/prototipo` · **Etapa** `$speckit-analyze`  
**Responsable técnico** Joaquín Arriagada · **Supervisor académico** Andrés Santos

## 1. Dictamen ejecutivo

**Preparado con correcciones focalizadas pendientes.** Se puede comenzar la preparación de I1. Conviene resolver los seis hallazgos de severidad alta antes de ejecutar las 146 tareas de forma autónoma de principio a fin. Ninguno exige abandonar la arquitectura, alterar la Constitución o regenerar el plan completo.

El primer riesgo afecta a la comparación con M01. Hay que separar las métricas comunes de las exclusivas del nuevo sistema y medir el coste añadido por la instrumentación. El segundo afecta al avance técnico. Si las fuentes disponibles sustentan menos de 50 intenciones, la planificación debe permitir continuar las optimizaciones independientes y mantener abiertos SC-05 y SC-15.

| Severidad | Cantidad | Efecto sobre el avance |
|---|---:|---|
| CRITICAL · Crítica | 0 | No se identificaron incompatibilidades directas con obligaciones constitucionales. |
| HIGH · Alta | 6 | Resolver antes de ejecutar la actividad afectada o emitir el dictamen que depende de ella. |
| MEDIUM · Media | 4 | Resolver durante la implementación controlada del incremento correspondiente. |
| LOW · Baja | 0 | Sin observaciones puramente editoriales relevantes. |
| **Total** | **10** | **Seis correcciones prioritarias y cuatro precisiones de ejecución.** |

La revisión fue documental y estática. Los resultados describen la planificación y los puntos relevantes de la versión existente. Las 146 tareas estaban pendientes. No se implementó código, no se ejecutaron benchmarks, no se generaron evidencias experimentales ni se realizaron commits. Las políticas y correcciones propuestas en este informe siguen pendientes de incorporación.

### Guía de lectura

- [Expediente y métricas](#2-expediente-y-métricas)
- [Hallazgos de severidad alta](#3-hallazgos-de-severidad-alta)
- [Hallazgos de severidad media](#4-hallazgos-de-severidad-media)
- [Siete tareas prioritarias](#5-siete-tareas-prioritarias)
- [Cobertura y trazabilidad](#6-cobertura-y-trazabilidad)
- [Modelo de datos](#7-modelo-de-datos)
- [Arquitectura e ingeniería](#8-arquitectura-e-ingeniería)
- [Evidencia experimental y capacidad](#9-evidencia-experimental-y-capacidad)
- [Investigación sobre commits locales](#10-investigación-sobre-commits-locales)
- [Preparación por incremento](#11-preparación-por-incremento)
- [Recomendación final](#12-recomendación-final)

## 2. Expediente y métricas

### Fuentes revisadas

Los siguientes 17 documentos constituyen el expediente de referencia. Los enlaces apuntan a la ubicación de cada archivo desde la raíz del proyecto. Los números de línea corresponden al estado revisado.

| Documento | Objeto de la comprobación |
|---|---|
| [Constitución 2.1.1](../.specify/memory/constitution.md) | Principios I–XIV, ingeniería, arquitectura, restricciones y gobernanza. |
| [Especificación](../specs/002-optimizacion-recursos/spec.md) | Ocho historias, 23 escenarios, casos extremos, 30 FR, ocho NFR y 16 SC. |
| [Plan](../specs/002-optimizacion-recursos/plan.md) | Dependencias, componentes, incrementos, riesgos, reversión y trazabilidad. |
| [Investigación](../specs/002-optimizacion-recursos/research.md) | Decisiones D1–D8 y límites de la evidencia histórica de Semana 17. |
| [Modelo de datos](../specs/002-optimizacion-recursos/data-model.md) | Campos, transacciones, estados, migraciones y recuperación. |
| [Contrato API](../specs/002-optimizacion-recursos/contracts/api.md) | Autorización, conciliación, códigos HTTP y cliente. |
| [Contrato clínico](../specs/002-optimizacion-recursos/contracts/clinica.md) | Intenciones, voces, contexto, presupuesto y control de versiones. |
| [Contrato IPC](../specs/002-optimizacion-recursos/contracts/ipc.md) | Canales, autorización por ejecución y fin comprobado. |
| [Contrato de planificación](../specs/002-optimizacion-recursos/contracts/planificacion.md) | Admisión, FIFO, prioridades, costes, vencimientos y recuperación. |
| [Contrato de recursos](../specs/002-optimizacion-recursos/contracts/recursos.md) | Presupuestos, guardas, telemetría y memoria. |
| [Contrato de validación](../specs/002-optimizacion-recursos/contracts/validacion.md) | Perfiles, réplicas, oráculos y dictamen. |
| [Guía de ejecución](../specs/002-optimizacion-recursos/quickstart.md) | Arranque, recorridos, restauración y campañas. |
| [Plan de evidencias](../specs/002-optimizacion-recursos/evidence-plan.md) | Comparación, matriz EV, informes, conservación y atribución. |
| [Índice de evidencias](evidencias/README.md) | Destinos persistentes y estado inicial del registro. |
| [Checklist de requisitos](../specs/002-optimizacion-recursos/checklists/requirements.md) | Alcance y revisión de los requisitos. |
| [Checklist de calidad técnica](../specs/002-optimizacion-recursos/checklists/calidad-tecnica.md) | Cierre individual de las 106 observaciones y pruebas diferidas. |
| [Tareas](../specs/002-optimizacion-recursos/tasks.md) | T001–T146, historias, archivos, dependencias, pruebas y puertas de validación. |

Se contrastaron además los puntos pertinentes del código heredado y de los procedimientos locales de [análisis](../.agents/skills/speckit-analyze/SKILL.md) e [implementación](../.agents/skills/speckit-implement/SKILL.md). El control de prerrequisitos de Spec Kit identificó la funcionalidad activa correcta.

### Método y resultados

Se cotejaron identificadores, relaciones y restricciones entre documentos. Se recorrieron las dependencias y se compararon los archivos declarados dentro de cada grupo paralelo. Para cada requisito se distinguió el trabajo de implementación de sus controles. La revisión de las pruebas considera su orden, el oráculo, las poblaciones de medición y la evidencia que debe conservarse.

| Elemento | Resultado |
|---|---:|
| Requisitos funcionales | 30/30 |
| Requisitos no funcionales | 8/8 |
| Criterios de éxito | 16/16 |
| Historias de usuario | 8/8 |
| Problemáticas | 6/6 |
| Incrementos | 8/8 |
| Grupos de evidencias | 16/16 |
| Relaciones requisito–SC | 83/83 |
| Campos con restricciones explícitas | 15/15 |
| Tareas con trazabilidad | 146/146 |
| Tareas sin asociación documental | 0 |
| Dependencias inexistentes | 0 |
| Dependencias circulares | 0 |
| Conflictos de archivos declarados dentro de grupos paralelos | 0 |
| Ambigüedades relevantes | 4 |
| Duplicaciones funcionales injustificadas | 0 |

**Los 38 requisitos tienen al menos una tarea asociada, una cobertura documental del 100 %.** Las 83 relaciones requisito–SC coinciden entre especificación, plan y tareas y encuentran cobertura en la matriz de evidencias. La suficiencia de la ejecución sigue condicionada a los hallazgos de este informe.

### Estado de los checklists

| Checklist | Total | Revisados | Pendientes |
|---|---:|---:|---:|
| Requisitos | 16 | 16 | 0 |
| Calidad técnica | 106 | 106 | 0 |
| **Total** | **122** | **122** | **0** |

Los dos checklists superan la comprobación de casillas de `speckit-implement`. Las marcas acreditan la revisión documental de los requisitos. Las tareas se generaron después de ese cierre y su interacción con los contratos introduce riesgos adicionales.

Se mantienen las seis resoluciones prioritarias del [cierre técnico](../specs/002-optimizacion-recursos/checklists/calidad-tecnica.md#L260-L296).

| Control | Regla que debe verificarse en ejecución |
|---|---|
| CHK030 | La indisponibilidad técnica o protección activa produce 503 con precedencia sobre 429. La saturación del servicio operativo produce 429. |
| CHK039 | La reapertura sin clave permite conciliar operaciones propias mediante su identificador público en modo de lectura. Prohibido usar el ID para reejecutar. |
| CHK046 | La indisponibilidad prolongada tiene salida manual, la demora original permanece registrada y una ejecución incierta mantiene su barrera. |
| CHK048 | El plazo docente termina al recibir el primer borrador íntegro y accesible, incluida la demora de observación. |
| CHK069 | Los dos p95 lógicos se distinguen del tráfico físico y la confirmación se calcula en el agregado de cada réplica con desglose por clase. |
| CHK090 | EV16 enlaza NFR-001 con SC-15 y comprueba privacidad por brazo y material publicable. |

## 3. Hallazgos de severidad alta

### H01. Una insuficiencia del catálogo puede detener todo el desarrollo

**Categoría** — Inconsistencia de dependencias.  
**Fuentes** — [T002](../specs/002-optimizacion-recursos/tasks.md#L33), [T060–T069](../specs/002-optimizacion-recursos/tasks.md#L116-L125), [T070](../specs/002-optimizacion-recursos/tasks.md#L131), [reglas del corpus común](../specs/002-optimizacion-recursos/contracts/validacion.md#L9-L10) y [reserva de C](../specs/002-optimizacion-recursos/contracts/validacion.md#L98).

M01 incluye cinco hechos iniciales, dos de [LR](../backend/tests/fixtures/lr/hechos_iniciales.json), dos de [Nannu](../backend/tests/fixtures/nannu/hechos_iniciales.json) y uno de [Dan Sparks](../backend/tests/fixtures/dan_sparks/hechos_iniciales.json). Son el conjunto inicial de ensayo. La cantidad de objetivos semánticos distintos que permiten fundamentar los guiones completos queda por comprobar.

T060 permite registrar un déficit y mantener abiertos SC-05 y SC-15. T069 exige un catálogo sustentado. T070 depende de T069 y el [procedimiento de implementación](../.agents/skills/speckit-implement/SKILL.md#L166-L173) detiene la ejecución al fallar una tarea secuencial. T002 también condiciona tempranamente a T004. Si se interpreta la imposibilidad de alcanzar 50 intenciones como el fracaso de toda la actividad, podrían quedar bloqueadas la instrumentación, las colas, el Evaluador y las guardas de recursos.

**Corrección propuesta.** Separar explícitamente el resultado del inventario clínico, la habilitación de reglas y la acreditación del módulo. Documentar el conjunto disponible, el déficit y sus fuentes. Mantener cerrada cualquier versión insuficientemente validada. Permitir el trabajo independiente con controles de ensayo sustentados y preservar la reserva final de prueba.

| Decisión | Condición |
|---|---|
| Avance técnico | El componente funciona con el conjunto respaldado, se preservan las garantías y se registran las limitaciones. |
| Activación de reglas | Solo se habilitan reglas con fuente, versión, visibilidad y validación suficientes para su uso. |
| Aceptación final | Se acreditan las 50–100 intenciones distintas, el corpus común suficiente, SC-05 y SC-15 completos. |

```mermaid
flowchart TD
    A[T060 · Verificar catálogo] --> B{¿Hay al menos 50 intenciones sustentadas?}
    B -->|Sí| C[Validar I4 con el conjunto completo]
    B -->|No| D[Registrar déficit clínico]
    D --> E[Conservar solo reglas verificadas]
    E --> F[Continuar optimizaciones independientes]
    C --> F
    F --> G[I5 · Planificación]
    G --> H[I6 · Evaluador]
    H --> I[I7 · Recursos]
    I --> J[I8 · Validación]
    D -.-> K[SC-05 y SC-15 abiertos]
    K -.-> L[Aceptación final bloqueada hasta resolver el déficit]
```

**Bloqueo real.** Afecta a la ejecución automática completa y a la aceptación final. Un déficit clínico por sí solo carece de fundamento para paralizar trabajo independiente. Una invención, un cruce de intentos o una divulgación indebida sí impiden habilitar la ruta afectada.

### H02. La calibración del presupuesto de tokens presenta una dependencia circular potencial

**Categoría** — Ambigüedad técnica.  
**Fuentes** — [T048–T051](../specs/002-optimizacion-recursos/tasks.md#L101-L104), [T087](../specs/002-optimizacion-recursos/tasks.md#L148), [presupuesto clínico](../specs/002-optimizacion-recursos/contracts/clinica.md#L35-L48) y [calibración del planificador](../specs/002-optimizacion-recursos/contracts/planificacion.md#L14-L17).

| Clase | Ventana solicitada | Salida reservada | Entrada máxima teórica antes de margen |
|---|---:|---:|---:|
| Entrevista | 2.048 | 72 | 1.976 |
| Evaluación | 4.096 | 1.400 | 2.696 |

La condición efectiva de cada envío es

**Entrada prevista + margen de seguridad + salida reservada ≤ mínimo entre ventana solicitada y ventana efectiva verificada.**

Se debe comprobar por separado el límite de transporte. El tamaño de entrada incluye la plantilla exacta del digest, instrucciones, roles, separadores, tokens especiales, pregunta, candidatos, memoria y los elementos del esquema que realmente formen parte del texto. Los bytes de JSON o IPC y los tokens de generación se registran por separado. El prefill parcial con prefijos reutilizados no demuestra el tamaño total.

T049 bloquea un despacho sin cota segura. T051 difiere la comprobación con motor real hasta I5. T087 necesita despachos autorizados para calibrar. Falta concretar cómo se establece la primera referencia segura sin aceptar una llamada cuyo tamaño aún no está acreditado.

**Corrección propuesta.**

1. Preparar una calibración preliminar con vocabulario, segmentación, plantilla y controles independientes del modelo fijado. Identificar por versión las fuentes del recuento y el error por defecto observado.
2. Usar solicitudes mínimas de ensayo previamente acotadas con fundamento verificable. Cada llamada de un agente pasa por el planificador, con permiso y revalidación individual. Conservar la suspensión si ni siquiera puede acreditarse una cota preliminar.
3. Contrastar español, símbolos, Unicode, ambas clases y prefijos reutilizados o fríos. Ensayar un token antes, en y después del límite y sobres IPC de 1.048.575, 1.048.576 y 1.048.577 bytes incluido LF.
4. Habilitar el despacho ordinario únicamente con contador acreditado o una cota UTF-8 conservadora previamente verificada. Descartar recortes o desviaciones fuera del margen y bloquear la combinación de plantilla y ventana hasta recalibrar.
5. Separar esa calibración de la estimación de servicio de T087. Para esta última se requieren al menos diez controles por clase, régimen y banda aplicable, incluidos cambio de ventana, persistencia y observación docente cuando corresponda. Ninguna de estas series sustituye la campaña final.

Si un antecedente indispensable no cabe, pedir reformulación o declarar el límite. En evaluación, conservar las citas y derivar el exceso irreducible a revisión sin emitir un juicio parcial.

**Bloqueo real.** Primera habilitación de inferencia real de M02 en I5. Las pruebas aisladas del constructor y de las fronteras pueden avanzar.

### H03. La protección de recursos depende parcialmente de herramientas experimentales

**Categoría** — Cobertura insuficiente del despliegue ordinario.  
**Fuentes** — [T110–T116](../specs/002-optimizacion-recursos/tasks.md#L181-L187), [contrato de recursos](../specs/002-optimizacion-recursos/contracts/recursos.md#L5-L25), [principio VIII](../.specify/memory/constitution.md#L211-L230) y [guía de arranque](../specs/002-optimizacion-recursos/quickstart.md#L45-L60).

T110 y T111 asignan parte de las verificaciones a `pruebas/capacidad/recursos.ts`. El arranque normal debe conservar `docker compose up --build`. Falta determinar quién proporciona las lecturas fiables y cómo se comprueban cuando el usuario inicia la demostración sin ejecutar el observador de benchmarks.

| Componente | Responsabilidad que debe quedar explícita |
|---|---|
| Docker Compose | Aplicar cuotas y restricciones de intercambio por servicio. |
| Preparación local | Contrastar presupuesto, margen del host y de la VM, disco, otras cargas y compatibilidad antes del despliegue. |
| Backend | Comprobar la vigencia de los datos y aplicar guardas en admisión y despacho durante el funcionamiento ordinario. |
| Observador experimental | Contrastar mediciones externas, resolución, coste propio y conservación de evidencia. |

**Corrección propuesta.** Definir el comportamiento del arranque con y sin observador de campaña. Mantener el acceso de solo lectura a fuentes concretas. Verificar las lecturas internas sin caché y, si corresponde, la procedencia y hora real de la instantánea local. Mantener el arranque degradado y la práctica segura sin IA si faltan sensores fiables. Evitar servicios adicionales, privilegios, el socket Docker y el montaje general del sistema anfitrión.

La prueba debe cubrir la ejecución normal, la pérdida de sensores durante actividad, la protección simultánea con cola llena y la recuperación. A cadencia de 1 s, exigir antigüedad de 0 a 2 s desde la adquisición real, origen y secuencia verificables. Reabrir solo después de conciliar la causa y obtener dos muestras sucesivas válidas.

**Bloqueo real.** Habilitación segura de los perfiles, arranque con IA y aceptación de SC-12. La ausencia de datos fiables mantiene el perfil fuera de aceptación.

### H04. T114 requiere una adaptación de navegador programada para T120

**Categoría** — Inconsistencia de orden de ejecución.  
**Fuentes** — [T037](../specs/002-optimizacion-recursos/tasks.md#L83), [T114](../specs/002-optimizacion-recursos/tasks.md#L185), [T120](../specs/002-optimizacion-recursos/tasks.md#L198), [guía de navegador](../specs/002-optimizacion-recursos/quickstart.md#L80-L86) y [comprobación heredada](../frontend/scripts/verificar-recorrido-modulo01.mjs#L148-L150).

T114 ejecuta las secciones 3–5 de la guía. La sección 4 requiere el recorrido de navegador adaptado al enrutamiento híbrido. T037 revisa el recorrido de LR, pero la adaptación explícita de los dos caminos está programada en T120, dentro de I8. El script heredado comprueba la invocación del modelo para la pregunta de inicio. Una respuesta determinista correcta podría aparecer como una regresión.

**Corrección propuesta.** Adelantar la adaptación a I5 después de integrar ambas rutas o convertirla en prerrequisito expreso de T114. Verificar una pregunta rápida sin invocación y otra inequívocamente contextual con Qwen real, digest y traza docente. Conservar la regresión del comparador original. Reservar T120 para repetir el recorrido sobre el candidato congelado.

**Bloqueo real.** Ejecución reproducible de la puerta de I7.

### H05. El ejecutor heredado de capacidad contiene reenvíos incompatibles con M02

**Categoría** — Inconsistencia contractual.  
**Fuentes** — [T119](../specs/002-optimizacion-recursos/tasks.md#L197), [T132](../specs/002-optimizacion-recursos/tasks.md#L210), [contrato REST](../specs/002-optimizacion-recursos/contracts/api.md#L18-L25), [recuperación en ráfaga](../pruebas/capacidad/perfiles.ts#L169-L181) y [funciones recuperable e idTurno](../pruebas/capacidad/perfiles.ts#L395-L422).

El perfil de ráfaga heredado intenta reenviar solicitudes automáticamente. La función `recuperable` incluye pendientes, ausencia de respuesta y códigos 429, 500, 502, 503 y 504. El ejecutor también deriva localmente el identificador esperado de la operación. Su reutilización literal en M02 podría alterar la demanda, falsear el recuento de duplicados o rechazar un identificador público opaco válido.

| Estado observado | Conducta requerida en el ensayo de M02 |
|---|---|
| 202 | Consultar por GET dentro del plazo de observación. La respuesta intermedia no cierra el turno. |
| 409 | Conciliar el conflicto y conservar la revisión y el contenido originales. |
| 429 | Respetar el intervalo comunicado y permitir exclusivamente el reintento expreso previsto en el guion. |
| 503 | Verificar recuperación de la causa antes de considerar otro intento. Tiene prioridad si coinciden indisponibilidad y falta de cupo. |
| Resultado incierto | Bloquear nueva ejecución hasta comprobar fin físico y conciliar el efecto. Aplicar las condiciones de recuperación de toma. |
| Pérdida de clave | Recuperar el estado propio mediante la vista autorizada y el ID opaco, exclusivamente en modo de consulta. |

**Corrección propuesta.** T119 debe adaptar la recuperación del ejecutor antes de T132. Conservar la modalidad histórica para reproducir M01 y distinguirla de la modalidad compatible con M02. Mantener la misma demanda lógica, relacionar las respuestas con la identidad de operación asignada por el servidor y registrar por separado cada envío físico. Las diferencias de protocolo deben quedar declaradas en el manifiesto.

**Bloqueo real.** Validez de S, X, E23–E24 y cualquier comparación que reutilice el comportamiento heredado.

### H06. La equivalencia experimental de la instrumentación requiere mayor precisión

**Categoría** — Ambigüedad metodológica.  
**Fuentes** — [T009](../specs/002-optimizacion-recursos/tasks.md#L45), [T014](../specs/002-optimizacion-recursos/tasks.md#L50), [T121](../specs/002-optimizacion-recursos/tasks.md#L199), [EV01](../specs/002-optimizacion-recursos/evidence-plan.md#L30) y [comparador y variación](../specs/002-optimizacion-recursos/contracts/validacion.md#L7-L13).

T009 reúne HTTP, SQL, IPC, Ollama, generación, tokens, bytes y trazabilidad. Los permisos del planificador global y las colas lógicas nuevas carecen de equivalencia directa en M01. La captura de esas etapas también puede introducir trabajo adicional.

| Categoría | Tratamiento |
|---|---|
| Métricas comunes | Comparar los mismos acontecimientos con fronteras, relojes, unidades y observación equivalentes. |
| Métricas exclusivas de M02 | Utilizarlas para diagnóstico y verificación arquitectónica. |
| Métricas ausentes en M01 | Registrar `null` y motivo. Evitar asignar cero o atribuir un ahorro ficticio. |
| Instrumentación intrusiva | Medir separadamente su sobrecoste con y sin observador. |
| Antecedentes de Semana 17 | Conservarlos como contexto cuando falte equivalencia experimental. |

**Corrección propuesta.** Identificar M01 original, M01 instrumentado y M02 instrumentado con revisiones, árboles y diferencias reproducibles. Congelar el subconjunto comparable y sus reglas de exclusión antes de medir. Acreditar que el parche de observación conserva la lógica de A. Conservar el coste de cada instrumento y limitar la atribución cuando falten contadores por propietario.

**Bloqueo real.** Acreditación de resultados comparativos. Resolver durante la preparación de I1 y antes de consolidar EV01.

## 4. Hallazgos de severidad media

Los códigos M01–M04 de esta sección identifican hallazgos de severidad media. En el resto del informe, cuando se comparan versiones del producto, M01 y M02 designan los módulos 01 y 02.

| ID | Referencias | Hallazgo | Recomendación |
|---|---|---|---|
| M01 | [T048–T055](../specs/002-optimizacion-recursos/tasks.md#L101-L108), [T080](../specs/002-optimizacion-recursos/tasks.md#L141) | La concesión de prueba de I3 podría confundirse con una autorización de producción. | Aislar la concesión en las pruebas del constructor. En I5 exigir prueba negativa de que esa vía carece de acceso al motor y prueba positiva con permiso real. |
| M02 | [T081–T082](../specs/002-optimizacion-recursos/tasks.md#L142-L143), [IPC](../specs/002-optimizacion-recursos/contracts/ipc.md#L11-L16) | La autorización no clonable en Rust necesita una interpretación explícita al atravesar procesos independientes. | Distinguir el permiso interno del planificador de la autorización correlacionada que el trabajador valida y consume una vez. Probar copia, caducidad, cambio de generación y repetición. |
| M03 | [T078](../specs/002-optimizacion-recursos/tasks.md#L139), [T094–T095](../specs/002-optimizacion-recursos/tasks.md#L160-L161), [migración heredada](../backend/migrations/0011_entregas.sql#L14-L18) | I5 requiere antigüedad y orden antes de incorporar los campos definitivos del Evaluador en I6. | Explicitar la transición desde `creado_en` y el desempate heredado por ID hacia llegada original y secuencia persistidas. No atribuir precisión histórica inexistente. |
| M04 | [T009](../specs/002-optimizacion-recursos/tasks.md#L45), [T048](../specs/002-optimizacion-recursos/tasks.md#L101), [T087](../specs/002-optimizacion-recursos/tasks.md#L148), [T132](../specs/002-optimizacion-recursos/tasks.md#L210) | Algunas tareas concentran verificaciones con resultados independientes. | Incorporar criterios internos de terminación y puntos de revisión Git. Conservar los identificadores actuales cuando sea posible. |

Los cuatro hallazgos pueden resolverse en los incrementos correspondientes. Una prueba fallida debe conservar su diagnóstico y mantener abierto el criterio que dependa de ella.

## 5. Siete tareas prioritarias

| Tarea | Severidad principal | Decisión recomendada |
|---|---|---|
| T009 | Alta · H06 | Separar instrumentación común, específica y experimental. Medir el efecto del observador. |
| T048 | Media · M01 | Probar la recuperación contextual en aislamiento y excluir cualquier vía de inferencia ordinaria por concesión de prueba. |
| T060 | Alta · H01 | Documentar la suficiencia o déficit de fuentes sin inventar intenciones ni bloquear trabajo independiente. |
| T069 | Alta · H01 | Separar cierre técnico de I4 y aceptación definitiva del catálogo. |
| T082 | Media · M02 | Precisar cómo la autorización vinculada al permiso se representa y consume al cruzar IPC. |
| T087 | Alta · H02 | Acreditar el primer presupuesto seguro y separar las calibraciones de tokens y costes de la campaña final. |
| T132 | Alta · H05 | Adaptar el ejecutor, distinguir escalones y conservar reintentos, interrupciones y límites de interpretación. |

## 6. Cobertura y trazabilidad

La matriz amplía la [trazabilidad de Tasks](../specs/002-optimizacion-recursos/tasks.md#L283-L325) con las observaciones de este informe. «Cubierto» significa que existen tareas y controles asociados. Los códigos de hallazgo señalan condiciones de ejecución pendientes. El resultado experimental sigue abierto para todos los requisitos.

### 6.1. Requisitos funcionales

| Requisito | Problemas | Criterios | Realización | Controles y medición | Observación |
|---|---|---|---|---|---|
| FR-001 | P03 | SC-01 | T022, T027 | T017, T030, T143 | Cubierto |
| FR-002 | P01, P03 | SC-01, SC-02 | T027–T029 | T019, T030 | Cubierto |
| FR-003 | P03, P05 | SC-02 | T023, T024, T034 | T016, T018, T030, T038 | Cubierto |
| FR-004 | P03, P05 | SC-02, SC-06 | T021, T023–T025 | T018, T030, T088 | Cubierto |
| FR-005 | P03 | SC-02 | T024, T025, T048 | T018, T030 | Cubierto |
| FR-006 | P03, P05 | SC-05 | T064 | T057, T067, T068 | Cubierto |
| FR-007 | P04, P05, P06 | SC-04, SC-05 | T060–T063 | T056, T057–T059, T069, T125, T126 | H01 |
| FR-008 | P03, P04, P05 | SC-02, SC-05 | T064, T065 | T067, T068, T131 | Cubierto |
| FR-009 | P01, P04, P05 | SC-03–SC-05 | T048, T063–T065 | T057, T068, T122, T126 | Cubierto |
| FR-010 | P01, P02, P03 | SC-01, SC-03 | T045–T048 | T040, T041, T052, T122 | M01 |
| FR-011 | P01, P04 | SC-03, SC-10 | T049–T051, T099 | T042, T043, T055, T087, T122 | H02 |
| FR-012 | P01, P04 | SC-04 | T065, T066 | T058, T068, T126 | Cubierto |
| FR-013 | P03, P04 | SC-04, SC-08 | T034, T066 | T031, T058, T142 | Cubierto |
| FR-014 | P01, P02, P03, P05 | SC-06, SC-07 | T075–T077, T086, T112 | T071, T073, T088, T131 | Cubierto |
| FR-015 | P03, P05 | SC-06 | T075, T076, T079 | T071, T088, T131 | Cubierto |
| FR-016 | P02, P05 | SC-06 | T079–T085 | T070, T072, T074, T088, T089 | M02 |
| FR-017 | P01, P03, P05 | SC-03, SC-06 | T048, T080, T081 | T071, T088, T122 | M01 |
| FR-018 | P03, P05 | SC-09, SC-10 | T026, T095 | T018, T030, T038, T103 | Cubierto |
| FR-019 | P02, P03, P05 | SC-06, SC-07, SC-10 | T078–T080, T095, T096 | T071, T088, T090, T103, T104, T129 | M03 |
| FR-020 | P03, P05 | SC-10, SC-11 | T095–T097, T101 | T091, T093, T103, T114 | Cubierto |
| FR-021 | P03, P04 | SC-10 | T098–T100 | T092, T103, T142 | Cubierto |
| FR-022 | P03, P06 | SC-01, SC-10 | T101, T102 | T093, T103, T142 | Cubierto |
| FR-023 | P03, P04 | SC-08 | T034, T035, T037, T120 | T031, T033, T038, T142 | H04 |
| FR-024 | P03, P04 | SC-09 | T036, T037 | T032, T038, T142 | Cubierto |
| FR-025 | P02, P03, P04 | SC-11 | T082, T083, T109, T113 | T072, T107, T114 | Cubierto |
| FR-026 | P03, P05 | SC-02, SC-11 | T064, T085, T086, T097, T113 | T073, T088, T114 | Cubierto |
| FR-027 | P02 | SC-12, SC-13 | T108–T112 | T105, T106, T107, T115, T116, T133 | H03 |
| FR-028 | P01, P03, P04, P06 | SC-01, SC-15 | T003, T009–T012, T025, T065, T100 | T007, T014, T143, T144 | H06 |
| FR-029 | P01, P02, P03, P04, P05 | SC-03, SC-05, SC-07, SC-12–SC-15 | T011–T013, T119 | T005, T015, T117, T118, T123–T136, T145, T146 | H05, H06 |
| FR-030 | P04, P06 | SC-16 | T061, T062, T139, T140 | T059, T068, T137, T138, T141 | Cubierto |

### 6.2. Requisitos no funcionales

| Requisito | Problemas | Criterios | Realización | Controles y medición | Observación |
|---|---|---|---|---|---|
| NFR-001 | P01, P03 | SC-01, SC-15 | T022, T027, T048, T065, T080 | T017, T030, T143 | Cubierto |
| NFR-002 | P03 | SC-02, SC-11 | T021, T024–T026, T045, T094–T097 | T020, T030, T039, T044, T103, T114 | Cubierto |
| NFR-003 | P02, P03, P04, P05 | SC-04–SC-07, SC-10, SC-15 | T076–T080, T095–T097, T112 | T126–T131, T134–T136 | H02, H05 |
| NFR-004 | P01, P02, P03, P05 | SC-03, SC-12, SC-13, SC-15 | T046–T051, T054, T076, T099, T108 | T052, T053, T115, T133, T135 | H03 |
| NFR-005 | P03, P04 | SC-08 | T028, T029, T037, T066, T120 | T033, T038, T142 | H04 |
| NFR-006 | P01, P02, P03, P05 | SC-03, SC-05–SC-07, SC-12, SC-13, SC-15 | T009–T013, T065, T079, T119 | T006–T008, T052, T088, T103, T134, T135 | H06 |
| NFR-007 | P01, P02, P03, P04, P05, P06 | SC-11, SC-14, SC-15 | T001–T004, T013, T119, T121 | T014, T114, T128, T132, T144 | H05, H06 |
| NFR-008 | P04, P05, P06 | SC-04, SC-05, SC-16 | T002, T060–T063, T140 | T057–T059, T068, T125, T126, T141 | H01 |

Los NFR cubren respectivamente aislamiento, persistencia, rendimiento, memoria, paridad visual, observabilidad, reproducibilidad y calidad lingüística con evolución reversible.

### 6.3. Criterios de éxito

| Criterio | Comprobación principal | Tareas |
|---|---|---|
| SC-01 | Cinco marcadores, 20/20 accesos cruzados denegados y cero filtraciones. | T017, T030, T143 |
| SC-02 | Recuperación del 100 % de confirmaciones y vínculos, cero duplicaciones y un cálculo por revisión competida. | T018, T030, T038, T103 |
| SC-03 | Recuperación íntegra de antecedentes indispensables, presupuestos efectivos y ausencia de recortes silenciosos. | T042, T052, T087, T122 |
| SC-04 | Al menos 95 % de selección esperada, 100 % de afirmaciones respaldadas y control contextual real. | T058, T068, T126 |
| SC-05 | De 50 a 100 intenciones, referencia y dos paráfrasis inéditas por intención sin IA, cero falsos positivos en contrastes y menor coste de inferencia. | T060, T068, T125–T126 |
| SC-06 | Permiso, revalidación, contexto y despacho en orden. Concurrencia limitada y progreso de ambas clases. | T071–T074, T088–T089 |
| SC-07 | Ambos p95 lógicos ≤40 s y confirmación agregada ≥95 % en cada réplica de aceptación aplicable. | T129, T134 |
| SC-08 | Recorrido completo de LR, instrumentos, teclado, ECG, hipótesis y alternativa trazables. | T037–T038, T142 |
| SC-09 | Tres invitados, dos pre, dos post y un par completo. Serie adicional de formas opuestas y separación de la nota. | T032, T038, T142 |
| SC-10 | Un único resultado persistido visible al docente en ≤240 s por entrega. Créditos con evidencia propia y dos calibraciones E12. | T010, T103–T104, T129 |
| SC-11 | Dos arranques y restauración independiente, tres escenarios, 14 fuentes y una evaluación tras la recuperación. | T114–T116 |
| SC-12 | Seis presupuestos verificados o descartados por causa, guardas efectivas, cero excesos en aceptación y reducción comparativa de RAM. | T115, T133, T135 |
| SC-13 | Resistencia por cortes, drenaje sin vencidos, estabilidad de RAM y ausencia de fugas comprobadas abiertas. | T053–T055, T127, T133 |
| SC-14 | Dos ráfagas con 200/200 lecturas correctas, cero inferencias y p95 ≤1 s en cada una. Estrés y exploración separados. | T128, T132 |
| SC-15 | Cuatro mejoras simultáneas, 100 % de operaciones conciliables, 32 responsabilidades y ausencia de regresiones injustificadas. | T123–T136, T143–T146 |
| SC-16 | Registro motivado del 100 % de cambios reutilizables. Activación y reversión sin alterar intentos anteriores. | T137–T141 |

Los [criterios completos](../specs/002-optimizacion-recursos/spec.md#L205-L226) y los [oráculos de validación](../specs/002-optimizacion-recursos/contracts/validacion.md#L35-L52) rigen el dictamen definitivo.

### 6.4. Problemáticas P01–P06

| Problema | Mecanismos previstos | Evidencia representativa |
|---|---|---|
| P01 · Contexto | Recuperación selectiva, referencias confirmadas, deduplicación, presupuesto por clase. | EV05, EV06, EV07, EV10 |
| P02 · RAM | Propiedad y vida útil de datos, límites, drenaje, cuotas, guardas y observación por componente. | EV04, EV05, EV13, EV15 |
| P03 · Sesiones y persistencia | Autorización, reservas, revisiones, idempotencia, entrega y recuperación. | EV02, EV03, EV06, EV10–EV14 |
| P04 · Calidad clínica | Validación común, voz, cronología, procedencia, abstención, citas y revisión. | EV05, EV07, EV08, EV12, EV14 |
| P05 · Inferencias y espera | Ruta determinista, admisión, FIFO, planificación única, convivencia y costes por turno útil. | EV06, EV09–EV11, EV15 |
| P06 · Aprendizaje supervisado | Diagnóstico, ejemplos revisados, familias inéditas, versiones y reversión. | EV07, EV08, EV12 |

EV01 y EV16 atraviesan los seis problemas. Sus códigos identifican problemas de investigación. En contratos históricos del Módulo 01 también existen códigos P01–P03 para pacientes, que se identifican aquí por nombre.

### 6.5. Matriz de evidencias EV01–EV16

Se conserva el detalle de la [matriz de evidencias](../specs/002-optimizacion-recursos/evidence-plan.md#L25-L45) para que pueda consultarse junto con las tareas. La asignación por incremento coincide en el plan de evidencias, el índice, el checklist técnico y Tasks.

| Grupo | Incrementos | Problemas | Requisitos | Criterios | Comparación y evidencia mínima prevista |
|---|---|---|---|---|---|
| EV01 | I1 | P01, P02, P03, P04, P05, P06 | FR-028, FR-029, NFR-006, NFR-007 | SC-01, SC-03, SC-05, SC-06, SC-07, SC-11, SC-12, SC-13, SC-14, SC-15 | Fijar M01, medir con y sin observador y conservar pares A/A, dispersión, resolución, sobrecoste, oferta y conciliación. Inventario de regresiones y 32 responsabilidades. |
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
| EV13 | I5, I7 | P02, P03, P04, P05 | FR-025, FR-026, FR-027, NFR-002, NFR-004 | SC-02, SC-11, SC-12, SC-13 | A17–A19. Comparar despliegue limpio, segundo arranque, carga, cuotas, guardas, fallo de motor y restauración. Conservar dictamen individual de los seis presupuestos. |
| EV14 | I2, I8 | P03, P04 | FR-023, FR-024, NFR-005 | SC-08, SC-09 | Reproducir LR, teclado, paridad visual, instrumentos, ficha, ECG, hipótesis, pre/post y devolución. Capturas comparables y recuentos educativos separados de la nota. |
| EV15 | I7, I8 | P01, P02, P03, P04, P05 | FR-027, FR-029, NFR-003, NFR-004, NFR-006 | SC-04, SC-06, SC-07, SC-10, SC-12, SC-13, SC-14, SC-15 | U, D, R, F, S, B y X. Curvas por agente y conjunto, cortes de resistencia, máximos de espera, carga ofrecida, turnos útiles y guardas. Separar aceptación, piloto, estrés y exploración. |
| EV16 | I8 | P01, P02, P03, P04, P05, P06 | FR-028, FR-029, FR-030, NFR-001, NFR-003, NFR-006, NFR-007, NFR-008 | SC-01–SC-14, SC-15, SC-16 | Consolidar EV01–EV15, A01–A23, E01–E24, R4 T01–T15 y las 32 verificaciones. Para NFR-001 y SC-15 comprobar en cada brazo de P y C cero marcadores ajenos en entradas, salidas, trazas y registros, y cero material reservado en salidas públicas, informes publicables y telemetría ordinaria. Enlazar controles de EV02, EV07 y EV10 a los pares y registrar el vínculo y dictamen en `matriz.csv`. Publicar pares saneados, banda y dictamen por criterio. |

Cada fila expresa una obligación futura de conservación. La matriz de ejecución debe incorporar únicamente vínculos ejercitados con su estado y referencias verificables.

## 7. Modelo de datos

Se contrastaron los campos de [data-model.md](../specs/002-optimizacion-recursos/data-model.md#L31-L42) con las citas en las tareas que los implementan. Una referencia exclusivamente en una prueba no bastaría para acreditar cobertura.

| Campo | Fuente | Tareas de implementación |
|---|---|---|
| `Sesion.huella` | [L31](../specs/002-optimizacion-recursos/data-model.md#L31) | T022 |
| `Sesion.vence` | [L31](../specs/002-optimizacion-recursos/data-model.md#L31) | T022 |
| `Intento.revision` | [L32](../specs/002-optimizacion-recursos/data-model.md#L32) | T023 |
| `Operacion.clave` | [L33](../specs/002-optimizacion-recursos/data-model.md#L33) | T023 |
| `Operacion.huella` | [L33](../specs/002-optimizacion-recursos/data-model.md#L33) | T023 |
| `Operacion.respuesta` | [L33](../specs/002-optimizacion-recursos/data-model.md#L33) | T023 |
| `Reserva.toma_id` | [L34](../specs/002-optimizacion-recursos/data-model.md#L34) | T024 |
| `Reserva.vence` | [L34](../specs/002-optimizacion-recursos/data-model.md#L34) | T024 |
| `Ejecucion.id` | [L35](../specs/002-optimizacion-recursos/data-model.md#L35) | T021, T080 |
| `Catalogo.version` | [L37](../specs/002-optimizacion-recursos/data-model.md#L37) | T045, T061 |
| `Intencion.id` | [L37](../specs/002-optimizacion-recursos/data-model.md#L37) | T045, T061 |
| `Trabajo.intentos` | [L41](../specs/002-optimizacion-recursos/data-model.md#L41) | T094 |
| `Trabajo.manual` | [L41](../specs/002-optimizacion-recursos/data-model.md#L41) | T094 |
| `Trabajo.llegada_ms` | [L41](../specs/002-optimizacion-recursos/data-model.md#L41) | T094 |
| `Trabajo.secuencia` | [L41](../specs/002-optimizacion-recursos/data-model.md#L41) | T094 |

**Resultado.** Los 15 campos tienen citas explícitas que resuelven a su definición. No se identificaron restricciones contradictorias ni referencias sin definición.

| Evolución de SQLite | Tarea | Responsabilidad |
|---|---|---|
| 26 → 27 · `0018_ejecuciones.sql` | T021 | Exclusión por intento, ejecución durable y barrera. |
| 27 → 28 · `0019_contexto.sql` | T045 | Catálogos, versiones fijadas y referencias de turno. |
| 28 → 29 · `0020_evaluacion.sql` | T094 | Orden, llegada original, ciclos y recuperación del Evaluador. |

El [modelo de reversión](../specs/002-optimizacion-recursos/data-model.md#L79-L84) exige drenaje previo, respaldo en destino nuevo, verificación de integridad y claves foráneas y pruebas sobre copia independiente. Con escrituras posteriores se debe conservar el estado actual y utilizar un lector compatible. Una copia antigua no puede sustituir confirmaciones nuevas. Una barrera sin resolver o un trabajo manual incompatible impide descender de versión sin conciliación.

## 8. Arquitectura e ingeniería

### 8.1. Coherencia con la Constitución

El diseño conserva frontend y backend independientes, HTML/CSS/TypeScript, Rust/Axum, SQLite como única fuente autoritativa, cuatro trabajadores con identidad y canal propios y un motor local Ollama con Qwen 3.5 4B. Los agentes comparten capacidad y reciben únicamente el material autorizado de cada intento. Carecen de acceso directo a SQLite y de memoria conversacional global.

Se mantienen la autonomía técnica de Joaquín Arriagada y la supervisión académica de Andrés Santos. El docente asignado conserva en la plataforma la aprobación formal de contenidos y rúbricas, resolución de incidencias, rectificación motivada y publicación de la versión correspondiente. La revisión académica general queda para la demostración y entrega final.

La [comprobación constitucional del plan](../specs/002-optimizacion-recursos/plan.md#L25-L50) identifica responsables y controles de los 14 principios. Se conserva la práctica completa de LR, paridad visual y por teclado, separación educativa de encuestas, pruebas independientes, fidelidad clínica y funcionamiento local. No se identificaron tareas de balanceo, replicación, múltiples motores, autoescalamiento, almacenamiento distribuido o servicios adicionales.

| Principio de ingeniería | Aplicación comprobada | Dictamen |
|---|---|---|
| KISS | Planificador interno y evolución incremental. | Coherente |
| SOLID | Separación de políticas, autorización y transporte. | Coherente |
| DRY | Autorización y validación clínica comunes. | Coherente |
| YAGNI | Sin réplicas ni infraestructura anticipada. | Coherente |
| SoC | Presentación, dominio y persistencia diferenciados. | Coherente |
| Alta cohesión y bajo acoplamiento | Identidad, trabajador, asignación y permiso separados. | Coherente |
| SSOT | SQLite autoritativa y proyecciones reconstruibles. | Coherente |
| Fail Fast | Rechazo antes del cálculo y resolución de reenvíos. | Coherente |
| Defense in Depth | Controles de API, contexto, IPC, confirmación y exposición. | Coherente |
| Graceful Degradation | Continuidad segura sin motor. | Precisar H03 |
| Testability | Dobles, relojes y controles independientes. | Coherente |
| Evidence-Based Engineering | Comparación y archivo verificable por incremento. | Precisar H06 |

### 8.2. Concurrencia y límites

- Un turno activo por intento, incluyendo las dos rutas de entrevista.
- Una inferencia global activa entre las cuatro identidades y hasta dos entrevistas pendientes en total.
- Tres colas FIFO lógicas para LR, Dan Sparks y Nannu. Entre cabeceras elegibles se respeta la llegada más antigua. Una indisponibilidad justificada conserva antigüedad.
- Una cola propia del Evaluador persistente en SQLite, fuera del cupo de espera de entrevistas y bajo el mismo permiso global.
- Tras obtener el permiso se revalida la autorización o mandato, la toma y la revisión. Solo entonces se prepara el contexto definitivo. La barrera debe persistirse antes de un posible envío.
- La autorización se confirma por canal para una sola ejecución. La pérdida de conexión, el timeout, EOF o la caída del trabajador por sí solos no acreditan fin físico. La barrera se conserva hasta disponer de prueba suficiente y persistir el desenlace.
- La ruta rápida valida y confirma sin esperar cupo de inferencia. La entrega congela la instantánea, crea el trabajo y guarda el acuse en el mismo commit de SQLite. El post queda disponible de inmediato.

La evaluación extensa puede ocupar el único permiso. El planificador debe considerar el tiempo restante de las entrevistas admitidas y la última oportunidad de empezar la evaluación. La espera máxima se calcula restando de 240 s el coste completo, incluida la observación docente. Si el coste alcanza 240 s, ese perfil resulta inviable. Cuando ambos plazos sean incompatibles, preservar entregas, impedir admisiones incompatibles, registrar el incumplimiento y mantener progreso tras liberar el permiso. No se presupone preempción.

### 8.3. Dependencias, granularidad y paralelismo

La secuencia lógica de puertas es T015 → T039 → T055 → T069 → T089 → T104 → T116 → T146. T146 depende transitivamente de las 145 tareas anteriores. La duración real de la ruta crítica todavía debe medirse. T030 permite una primera demostración técnica aislada de US1 y T039 cierra la continuidad de LR en I2. T089 permite la primera demostración integrada de IA con el control común.

| Historia y prioridad | Tareas propias | Prueba independiente | Ejemplo de trabajo simultáneo |
|---|---:|---|---|
| US1 P1 | 15 | A01–A03, dos pestañas y recuperación sin clave | T017–T020 acceso, carreras, cliente y restauración |
| US2 P1 | 30 | A04–A07, L y variantes por voz | T041–T044 contexto, tokens, IPC y migración. T057–T059 lenguaje, voces y catálogo |
| US3 P1 | 20 | A08–A10, orden y saturación | T071–T074 reloj, canal, HTTP y recuperación |
| US4 P1 | 9 | A11–A13, LR reanudado y pre/post | T031–T033 valoración, encuesta e interfaz |
| US5 P1 | 15 | A14–A16, entrega y E12 | T091–T093 fallos, rúbrica y acceso docente |
| US6 P1 | 12 | A17–A19, restauración y presión | T106–T107 sensores y salud |
| US7 P1 | 20 | A20–A21, P/C y piloto F | T117–T118 calendarios y dictamen |
| US8 P2 | 5 | A22–A23, reversión y corrección aislada | T137–T138 catálogo y actividad formal |

Las 126 tareas propias de historia y las 20 comunes suman 146. Hay 32 tareas marcadas `[P]` distribuidas en 11 grupos, incluidos T002–T003 y T006–T008 en I1. El orden sigue las dependencias, con US4 adelantada para cerrar I2 y US2 repartida entre I3 e I4. La comprobación integral de US8 queda en I8.

No se observaron conflictos de archivos declarados dentro de cada grupo. Las compilaciones con salida compartida, migraciones, campañas, puertos, bases, motor e índices deben serializarse. Una prueba repetida en otra etapa está justificada al incorporar integración, regresión o comparación de candidato. Los hallazgos M04 y H04 recogen los ajustes de granularidad y secuencia todavía necesarios.

## 9. Evidencia experimental y capacidad

### 9.1. Perfiles y significado del cupo

La [especificación](../specs/002-optimizacion-recursos/spec.md#L245-L282) y el [protocolo de validación](../specs/002-optimizacion-recursos/contracts/validacion.md#L7-L31) distinguen la carga ofrecida del trabajo clínico útil completado. Los perfiles no son intercambiables.

| Perfil | Carga prevista por réplica | Qué permite evaluar |
|---|---|---|
| U · Individual | Un estudiante, LR completo y reanudado. Rotar Nannu, Dan y LR en bloques de 20 min, al menos 12 s de reflexión. Cortes a 15, 30 y 60 min. | Capacidad individual y resistencia. |
| D · Dos activos | LR y Dan durante 15 min con pausas de 35 y 50 s tras respuesta y guarda de 4 s entre fin y siguiente despacho. Informar aparte extensiones a 30 y 60 min. | Capacidad sostenida durante la duración demostrada. |
| R · Ráfaga | Diez ráfagas de tres preguntas por configuración, por paciente y mezcla 1–1–1. Drenar entre ráfagas sin evaluación. | Capacidad en ráfagas, diferenciada de la carga sostenida. |
| P · Oferta fija | Tres estudiantes 1–1–1, 36 ráfagas cada 25 s durante 900 s. 108 preguntas, 24 variantes rápidas no literales y 12 contextuales por actor. | Comparación primaria de RAM, latencia y trabajo útil en plazo. |
| C · Corpus | 5N + 80 controles con 50 ≤ N ≤ 100. Por intención una referencia, dos paráfrasis inéditas de familias distintas y dos contrastes. Añadir 20 controles por voz. | Calidad, reconocimiento de intenciones y ahorro de inferencias. |
| L · Contexto | Diálogos independientes de 30, 50 y 100 turnos por paciente. Tres referencias lejanas por diálogo, negación, tiempo y ambas voces de Nannu. | Recuperación selectiva, tamaño, coste y límites efectivos. |
| M · Convivencia | Tres ventanas de 300 s. Rápidas por estudiante cada 30 s, contextuales a 5 y 225 s y entrega a 45 s. Separar el control adverso con doble. | Progreso simultáneo y plazos de entrevista y evaluación. |
| F · Piloto | Dos LR, dos Dan y un Nannu. Tres ciclos de 300 s con cinco ofertas por ciclo, 15 por modalidad. Ráfaga, programación y reflexión por separado. | Objetivo de optimización con cinco estudiantes, pendiente de demostrar. |
| S · Estrés | Diez ráfagas drenadas de cinco peticiones inequívocamente IA de intentos distintos, con lectura y rápida de otros intentos. | Protección ante saturación y recuperación segura. Cinco peticiones no equivalen a cinco inferencias activas. |
| B · Lectura | Dos ráfagas de 100 lecturas autenticadas de titulares diferentes. Comparar con los p95 históricos de 438 y 384 ms. | Capacidad del backend para lectura pura y aislamiento. |
| X · Exploración | Cuatro en ráfaga, 20 activos durante 900 s, 100 sesiones mixtas con 25 por operación y otras 100 preguntas simultáneas. | Comportamiento exploratorio sin ampliar el cupo certificado. |

En F, los dos LR y los dos Dan intercambian papeles entre ciclos. Nannu retoma un antecedente propio. El guion programado usa llegadas a 0, 15, 30, 45 y 60 s. La reflexión parte de la recepción de la lectura auxiliar de cada participante, con pausas de 35 s para LR y Nannu y de 50 s para Dan. Conservar la mayor instantánea válida del conjunto común de ensayo como entrega extensa, con huella, rúbrica y desempate fijados. Registrar su duración observada. Las lecturas preparatorias se contabilizan aparte con su coste. Véase el [guion F](../specs/002-optimizacion-recursos/contracts/validacion.md#L86-L92).

**Capacidad individual y global.** Por paciente se miden demanda, espera, turnos útiles en plazo por minuto y utilización efectiva. El Evaluador se mide también por entrega. Para el cupo global se requiere una serie conjunta con mezcla, frecuencia, duración y margen positivo por clase. Las capacidades individuales no son sumables porque comparten motor. La RAM por sí sola tampoco determina el cupo.

Contar por intervalo identidades conectadas, sesiones abiertas vigentes, estudiantes activos, operaciones únicas, envíos físicos, solicitudes pendientes por clase e inferencias realmente en ejecución. Dos sesiones de un mismo estudiante cuentan como una identidad. Las sesiones abiertas de lectura no representan entrevistas concurrentes.

### 9.2. Control especial de SC-15

El dictamen exige cuatro resultados simultáneos a **8 GiB de RAM conjunta**.

| Indicador primario | Perfil | Dirección exigida |
|---|---|---|
| RAM media conjunta en los mismos 900 s | P | Disminuir |
| p95 de entrevistas confirmadas desde primera llegada | P | Disminuir |
| Inferencias de entrevista por turno útil | C | Disminuir |
| Turnos útiles en plazo por minuto ante la misma oferta | P | Aumentar |

Aplicar cinco pares independientes A/A por perfil primario con semillas 01–05 y seis pares A/B con semillas 01–06 en orden AB, BA, BA, AB, AB, BA. Identificar ambos miembros A1 y A2 de cada A/A. Congelar los dos builds antes de abrir C en I8. La calibración de I1 usa familias independientes. Si se reajusta el candidato después de conocer la reserva, renovar las familias y la comparación.

En cada par, mantener equipo, recursos efectivos, versiones de imágenes, CPU, motor, modelo y cuantización, condiciones térmicas y energéticas, plantillas y diferencias intencionales declaradas, estado inicial, material clínico, preguntas, oferta, horarios, pausas y muestreo. Usar clones y volúmenes separados, con un solo brazo activo. Separar calentamiento, frío, residencia y reutilización de prefijos. No modificar la lógica de A para hacerla compatible con una ampliación. Conservar una serie separada con los cinco hechos originales.

La banda de ruido para cada indicador es el mayor valor entre la máxima diferencia absoluta A/A y la resolución del instrumento. Para recuentos exactos sin variación se usa cero. Exigir dirección favorable en **los seis pares** y magnitud de la mediana favorable superior a la banda en cada indicador. Informar valores individuales, cambio firmado B − A, mediana, rango e intervalo intercuartílico. La mejora de un indicador nunca compensa el incumplimiento de otro.

Un turno útil debe estar confirmado, ser pertinente y pertenecer al intento correcto. Incluir en los costes los reintentos y fallos. Solo atribuir una inferencia evitada si la pregunta correspondiente requirió una llamada en A y fue resuelta correctamente sin inferir en B. Si una versión carece de turnos útiles, el ahorro queda sin demostrar. Mantener la oferta P aunque se atrase una versión. Registrar conflictos por lentitud y separar el resultado del drenaje.

| Situación | Dictamen exigible |
|---|---|
| Disminuye la RAM al rechazar más consultas. | Mejora inválida. |
| Disminuye la latencia al admitir menos estudiantes o reducir la oferta. | Comparación inválida. |
| Disminuyen los tokens porque desaparecen antecedentes necesarios. | Incumplimiento clínico. |
| Disminuyen inferencias mediante respuestas incorrectas o abstenciones indebidas. | Incumplimiento. |
| Mejora M02 utilizando un presupuesto superior al de M01. | No acredita mejora a igualdad de recursos. |
| Mejora únicamente un indicador prioritario. | SC-15 sin demostrar. |
| Ambas versiones completan igual trabajo útil en plazo en P. | Sin mejora de capacidad demostrada en P. |
| Las diferencias están dentro de la variación experimental. | Sin demostrar. |
| Se pierde un acuse o se duplica una operación confirmada. | Incumplimiento de integridad. |
| Falta un corpus común suficiente o se contamina una familia reservada. | SC-05 y SC-15 sin acreditar. |
| Se interrumpe una réplica o falta una medida primaria necesaria. | Conservar la causa y dejar la mejora afectada sin demostrar. |

T118, T126 y T134–T136 contienen salvaguardas frente a mejoras artificiales. Su efectividad depende de resolver H05 y H06. Una regresión secundaria requiere cuantificar su coste, demostrar su causa, justificar el beneficio y describir su efecto sobre los estudiantes. Ninguna justificación dispensa requisitos obligatorios.

### 9.3. Poblaciones, latencia y observación docente

El [contrato de poblaciones y plazos](../specs/002-optimizacion-recursos/contracts/validacion.md#L66-L84) separa tres series.

1. **Entrevistas únicas totales.** Desde primera llegada hasta respuesta terminal completa. Incluir rápidas, IA, rechazos, conflictos por ocupación, errores y cancelaciones. Conservar ofertas bloqueadas desde el horario programado.
2. **Entrevistas confirmadas.** Subconjunto con efecto y acuse durable conciliados. Tras una respuesta perdida se mide hasta recibir el acuse recuperado. Una confirmación sin respuesta observable queda censurada.
3. **Tráfico físico.** Una fila por envío, incluidos 202 y reenvíos. Desglosar sondeos, lecturas, entregas y observación docente sin multiplicar entrevistas lógicas.

Publicar n, p50, p95 y máximo por perfil, réplica, agente, ruta y clase. Usar rango más próximo, con k igual al techo de 0,95 × n para el p95. Para p99 se requieren al menos 500 tiempos comparables y cinco posiciones posteriores al rango. Indicar empates y cuántos lo superan estrictamente. No sumar percentiles de etapas.

Al corte, calcular una cota inferior con los mínimos observados de las censuras y una superior que sitúe los tiempos desconocidos por encima de los completos. Acreditar ≤40 s solo cuando la cota superior lo permite en ambas poblaciones lógicas. Si la inferior supera 40 s hay incumplimiento. En el resto de casos inciertos o sin muestra dejar sin demostrar. Publicar los intervalos y las causas de censura.

La confirmación mínima del 95 % se aplica al agregado de cada réplica de aceptación con entrevistas. Dividir operaciones únicas con acuse durable entre todas las válidas ofrecidas que requieren confirmación, incluyendo rechazadas, fallidas y pendientes. Desglosar por clase sin imponer otro mínimo independiente. La entrega cuenta por su acuse. La evaluación interna se rige por SC-10.

Para medir visibilidad docente, partir de la recepción original de la entrega y consultar lista y detalle autorizados en rondas fijas cada segundo desde t0 + 1 s, sin solapamientos ni caché. Registrar el commit, último negativo, omisiones y recepción completa del primer positivo verificable en milisegundos. Conservar la demora de consulta. Exactamente 240 s cumple, un positivo posterior es tardío. La pérdida de observación no acredita cumplimiento. La publicación posterior queda fuera de la medición.

El [control de recuperación del Evaluador](../specs/002-optimizacion-recursos/contracts/planificacion.md#L53-L59) preserva entrega y demora originales. Ante indisponibilidad prolongada a los 240 s, si no hay ejecución activa ni incierta, corresponde intervención manual. Con servicio operativo se mantiene la alternancia de pendientes tardíos y el tope original de 480 s en espera. Un ciclo reactivado tiene 240 s de espera propia sin restablecer la meta original. Los fallos transitorios comprobados admiten dos reintentos separados por 15 y 30 s, con nueva toma y permiso. Una reactivación docente exige causa corregida, autorización, motivo, clave y ciclo vigente, sin duplicar el trabajo.

### 9.4. Recursos y estabilidad de memoria

Mantener los [presupuestos de Compose](../specs/002-optimizacion-recursos/contracts/recursos.md#L3-L18) en MiB, incluido el inicializador temporal.

| GiB conjuntos | Inferencia | Backend e hijos | Frontend | sqlite-init | Total MiB |
|---:|---:|---:|---:|---:|---:|
| 8 | 7.168 | 512 | 256 | 256 | 8.192 |
| 10 | 9.216 | 512 | 256 | 256 | 10.240 |
| 12 | 11.264 | 512 | 256 | 256 | 12.288 |
| 16 | 15.360 | 512 | 256 | 256 | 16.384 |
| 18 | 17.408 | 512 | 256 | 256 | 18.432 |
| 20 | 19.456 | 512 | 256 | 256 | 20.480 |

Los 8 GiB son obligatorios para comparar. Cada perfil adicional exige hardware apto y al menos el margen de referencia de 2 GiB, más consumos previstos aún ausentes. Verificar límites solicitados, efectivos, intercambio nulo y eventos OOM. Un descarte justificado no equivale a una medición. No extrapolar a configuraciones superiores.

En el equipo de referencia, atender las guardas de RAM libre, CPU ≥92 °C, presión de memoria PSI full avg10 ≥5 % en dos muestras, inferencia por encima del 95 % de cuota en dos muestras, OOM, swap, alimentación y batería. En régimen pausado conservar la puerta térmica de 65 °C. Aplicar límites propios más restrictivos cuando proceda. Interrumpir de forma segura y conservar toda réplica afectada.

Medir la serie simultánea a 1 s sumando cgroups disjuntos por instante. Publicar media, máximo muestreado y residual. Separar cualquier pico acreditado entre muestras y declarar lo desconocido. Usar PSS para atribución sin sumar páginas compartidas dos veces. Distinguir backend, hijos, asignaciones, clonaciones, búferes, pesos, KV, estados recurrentes, prefijos, páginas de archivo y memoria sin atribuir.

La referencia de reposo usa cinco ventanas de 60 s bajo el mismo régimen. El techo es la mayor media más la resolución. La banda es el máximo entre resolución y rango de las cinco medias. Comparar tres ciclos de actividad y reposo con 60 s posteriores al drenaje y descarga controlada tras diez minutos por separado. Investigar todo exceso del techo y una serie estrictamente creciente cuya diferencia R3 − R1 supere la banda. Una fuga exige retención reproducible de memoria sin uso ni posibilidad de reutilización, propietario identificado y comprobación posterior a la corrección. No exigir descarga por turno ni borrar historial.

### 9.5. Pruebas focalizadas y campañas integrales

| Incremento | Tramo | Cantidad | Antes | Después y puerta | Evidencias |
|---|---|---:|---|---|---|
| I1 | T001–T015 | 15 | T001–T005 | T014–T015 | EV01 |
| I2 | T016–T039 | 24 | T016 | T030, T038–T039 | EV02, EV03, EV06, EV14 |
| I3 | T040–T055 | 16 | T040 | T052–T055 | EV04–EV06 |
| I4 | T056–T069 | 14 | T056 | T068–T069 | EV07–EV09 |
| I5 | T070–T089 | 20 | T070 | T088–T089 | EV09–EV11, EV13 |
| I6 | T090–T104 | 15 | T090 | T103–T104 | EV06, EV11, EV12 |
| I7 | T105–T116 | 12 | T105 | T114–T116 | EV13, EV15 |
| I8 | T117–T146 | 30 | T121–T123, T139 | T124–T136, T140–T146 | EV08, EV09, EV14–EV16 |

| Incremento | Comprobación proporcional al cambio |
|---|---|
| I1 | Calibración preliminar, observación con y sin instrumentación y variabilidad A/A sin consumir C. |
| I2 | Intercalados de carrera, recuperación, autorización, restauración, ECG y continuidad de LR. |
| I3 | RAM, asignaciones, consultas SQL, oráculos L y fronteras aisladas de contexto e IPC. |
| I4 | Reconocimiento de intenciones, voces, regresiones clínicas, activación y reversión sobre familias ajenas a C. |
| I5 | Permisos de los cuatro agentes, revalidación, FIFO, saturación, fallo de canales y primera integración real. |
| I6 | E12, E22, evaluación concurrente, demoras, recuperación e intervención docente. |
| I7 | Perfiles configurables, arranque, carga, degradación segura, recuperación y estabilidad. |
| I8 | Comparaciones integrales A/A y A/B, regresión, resistencia, piloto F, estrés S, exploración X y entrega. |

Las modificaciones menores requieren el caso dirigido y la regresión vecina. Para cambios de coste relevantes, comparar con la revisión previa reproducible y con M01 en condiciones equivalentes. Aislar las variables o atribuir el resultado al conjunto. Reutilizar evidencias vigentes por huella. No repetir toda la campaña integral ante cada modificación.

Los demás perfiles básicos, el piloto y el estrés utilizan tres réplicas por modalidad y versión. X tiene una corrida identificada por escalón y versión. Los escenarios deterministas se repiten por build y las carreras con doble se ejercitan 20 veces por intercalado. Mantener separados motor real, dobles y antecedentes históricos.

### 9.6. Conservación y dictamen

Aplicar el [plan de archivos y custodia](../specs/002-optimizacion-recursos/evidence-plan.md#L111-L149). Cada informe de incremento debe conservar los nueve apartados de problema y expectativa, referencia, cambio, reproducción, observaciones, comparación, soporte, limitaciones y regresiones, y dictamen. Incluir revisiones Git, comandos, resultados esperados y observados, unidades, denominadores, dispersión y autor de la decisión.

Conservar `manifiesto.json`, `informe.md`, `pruebas/resultados.json`, `datos/metricas.csv`, `datos/pares.csv`, gráficas reproducibles, inventario `archivos.csv` y `SHA256SUMS`. Los originales privados se ubican fuera del repositorio, con alias de recuperación y respaldo independiente. Actualizar `evidencias/matriz.csv` y `evidencias/README.md` solo con vínculos verificados.

Calcular cambios firmados en unidades originales. Publicar variaciones porcentuales cuando la referencia sea positiva y la escala lo permita, y puntos porcentuales para tasas. Ante cero inicial, mostrar recuentos y diferencia, sin porcentaje. Ante ausencia, registrar `null` y motivo. Conservar fallos, interrupciones y rectificaciones con nuevos identificadores. Un archivo perdido o alterado suspende la conclusión que depende de él.

El cierre distingue **cumple**, **incumple**, **sin demostrar** y **no aplica con motivo**. Este último estado se limita a controles fuera del perfil. El informe final previsto en `evidencias/I8/consolidado/<candidato>/informe-final.md` debe exponer los resultados de SC-01–SC-16, las limitaciones y la capacidad realmente acreditada para la demostración al profesor Andrés Santos.

## 10. Investigación sobre commits locales

### 10.1. Resultado y fundamento

**Recomendación.** Incorporar una política de commits locales por grupos coherentes de hasta cuatro tareas, junto con puntos de recuperación en los hitos técnicos. Usar el cuarto cierre como momento de revisión. Permitir commits más pequeños cuando una unidad ya tenga sentido por sí sola.

La documentación oficial de Git recomienda dividir el trabajo en cambios pequeños, lógicos y verificables de forma independiente. Este criterio facilita la revisión, la localización de regresiones y el uso posterior del historial mediante herramientas como `git bisect` y `git blame`. Véanse [Git Workflows, Separate Changes](https://git-scm.com/docs/gitworkflows) y [Pro Git, Contributing to a Project](https://git-scm.com/book/en/v2/Distributed-Git-Contributing-to-a-Project).

La [plantilla instalada de tareas](../.specify/templates/tasks-template.md#L250) contempla un commit después de cada tarea o grupo lógico. El intervalo de cuatro procede de la propuesta para este proyecto. Git y Spec Kit admiten otras granularidades.

### 10.2. Posibilidades y límites de Spec Kit

La [extensión oficial de Git para Spec Kit](https://github.com/github/spec-kit/blob/main/extensions/git/README.md) ofrece mecanismos de commit antes y después de comandos. El [manifiesto de la extensión](https://github.com/github/spec-kit/blob/main/extensions/git/extension.yml) documenta eventos como `before_implement` y `after_implement`. La [documentación de extensiones](https://github.github.com/spec-kit/extensions/overview.html) describe cómo se integran estos mecanismos en el flujo de trabajo.

En el proyecto revisado se observó lo siguiente.

- No existía `.specify/extensions.yml` en el momento del análisis.
- La [habilidad instalada](../.agents/skills/speckit-implement/SKILL.md#L147-L181) procesa fases, dependencias, tareas paralelas y el marcado de cada tarea completada. Contempla hooks previos y posteriores a la implementación, sin un evento documentado que se active automáticamente al completar cada cuatro tareas.
- La [definición oficial del comando de autocommit](https://github.com/github/spec-kit/blob/main/extensions/git/commands/speckit.git.commit.md) describe la preparación de todos los cambios. Su uso indiscriminado presenta riesgos en un árbol con trabajo previo, material experimental y archivos privados.
- Incorporar una política explícita en `tasks.md` permite guiar al agente que ejecute la implementación. Una instrucción documental por sí sola no instala automatización ni garantiza el cumplimiento mecánico del intervalo. Las verificaciones del índice y del historial siguen siendo necesarias.

### 10.3. Alternativas consideradas

| Estrategia | Ventaja | Riesgo o coste | Recomendación |
|---|---|---|---|
| Commit por tarea | Máxima granularidad. | Historial fragmentado y cambios intermedios incompletos. | Usar selectivamente. |
| Commit exactamente cada cuatro tareas | Conteo sencillo. | Puede dividir una unidad técnica o un grupo paralelo. | Evitar como regla rígida. |
| Commit por incremento | Historial breve. | Acumula demasiados cambios entre puntos de recuperación. | Insuficiente por sí sola. |
| Hasta cuatro tareas coherentes y cierre por hitos | Equilibrio entre revisión, trazabilidad y recuperación. | Exige revisar la unidad antes de confirmar. | **Recomendada.** |
| Extensión personalizada de Spec Kit | Posibilidad de controles automáticos adicionales. | Desarrollo y mantenimiento de herramientas propias. | Diferir hasta demostrar necesidad. |
| Autocommit indiscriminado | Menor intervención. | Puede incorporar trabajo ajeno o datos sensibles. | Desaconsejado. |

### 10.4. Efecto de un corte rígido sobre las 146 tareas

Un corte mecánico después de cada cuarta tarea numerada dividiría tres de los once grupos paralelos.

| Grupo paralelo | Corte problemático | Trabajo afectado |
|---|---|---|
| T031–T033 | Después de T032 | Valoración, encuestas y paridad de interfaz. |
| T071–T074 | Después de T072 | Planificador, autorización IPC, saturación HTTP y recuperación. |
| T091–T093 | Después de T092 | Fallos del Evaluador, rúbrica y acceso docente. |

Por ejemplo, las cuatro pruebas T071–T074 comparten una dependencia y forman una unidad de control de concurrencia. Conviene cerrar la unidad anterior en T070 y revisar juntas las cuatro pruebas al completar T074. Una cuota numérica también podría separar una migración del registro que la hace ejecutable o un cambio de protocolo de su adaptación al cliente.

El conteo debe partir del último commit pertinente y de las tareas realmente terminadas, respetando el trabajo paralelo. No conviene deducir la fecha del próximo commit únicamente del número de tarea.

### 10.5. Texto propuesto para incorporar en Tasks

Ubicación recomendada en [Cómo ejecutar la lista](../specs/002-optimizacion-recursos/tasks.md#L11-L26), como sección transversal. **La siguiente redacción es una propuesta pendiente de adopción.**

> #### Control de versiones y puntos de recuperación locales
>
> Durante la implementación, realizar commits locales incrementales que permitan recuperar revisiones coherentes, identificar regresiones y reproducir las mediciones.
>
> 1. Agrupar preferentemente entre una y cuatro tareas completadas que correspondan a una misma modificación funcional o técnica.
> 2. Al alcanzar cuatro tareas desde el último commit, revisar el conjunto y crear un commit local cuando constituya una unidad coherente y verificable.
> 3. Si el corte interrumpe un grupo paralelo, una migración indivisible o un cambio contractual dependiente, completar únicamente la unidad necesaria y registrar la excepción.
> 4. Crear commits independientes antes de iniciar una optimización relevante que requiera una referencia reproducible, después de validarla y al cerrar cada incremento. Reutilizar un commit existente cuando represente exactamente el estado requerido.
> 5. Antes de cada commit, revisar los archivos modificados, ejecutar los controles proporcionales al cambio y comprobar el contenido preparado para Git.
> 6. Incluir exclusivamente los archivos correspondientes a las tareas del grupo y actualizar sus marcadores en `tasks.md`.
> 7. Identificar el módulo, incremento y tareas incluidas en el mensaje del commit.
> 8. Excluir credenciales, bases de datos, datos personales, resultados voluminosos, evidencias restringidas y cambios ajenos.
> 9. Si una prueba necesaria falla, conservar el diagnóstico y evitar declarar completada la funcionalidad afectada.
> 10. Registrar el SHA del código medido en los manifiestos experimentales y conservar la correspondencia con los informes posteriores.
> 11. Los commits serán locales. Cualquier publicación remota, modificación del historial compartido o envío al repositorio externo requerirá una instrucción independiente.

Esta política puede incorporarse sin renumerar las 146 tareas y sin añadir una tarea administrativa por cada grupo. En desarrollo guiado por pruebas se debe distinguir el fallo esperado de una prueba nueva, observado antes de la implementación, de una regresión inesperada. Si las pruebas nuevas dejan la revisión incompleta, agruparlas con el cambio que las satisface o documentar el estado intermedio sin presentarlo como candidato apto para medir.

### 10.6. Ejemplos de mensajes de commit

| Grupo | Mensaje propuesto |
|---|---|
| T001–T003 | `docs(m02-i1): fijar referencia y oráculos [T001-T003]` |
| T006–T008 | `test(m02-i1): definir controles de observabilidad [T006-T008]` |
| T021 | `feat(m02-i2): incorporar registro durable de ejecuciones [T021]` |
| T022–T024 | `feat(m02-i2): centralizar autorización y reservas [T022-T024]` |
| T048–T049 | `feat(m02-i3): recuperar contexto y presupuestar tokens [T048-T049]` |
| T071–T074 | `test(m02-i5): cubrir concurrencia y permisos IPC [T071-T074]` |
| T089 | `docs(m02-i5): registrar validación del planificador [T089]` |
| T146 | `docs(m02-i8): consolidar dictamen experimental [T146]` |

Son ejemplos de agrupación. La revisión efectiva del contenido determina qué tareas pueden confirmarse juntas. Si una actividad produce exclusivamente originales en un depósito privado, el commit documental debe incluir solo el manifiesto o la referencia saneada que corresponda.

### 10.7. Procedimiento de revisión y commit

Antes de preparar archivos, examinar tanto los cambios del árbol como los ya presentes en el índice. Identificar los que pertenecen al grupo y evitar que un commit capture trabajo previo de otra actividad. Git permite seleccionar fragmentos mediante [git add --patch](https://git-scm.com/docs/git-add) y ver el contenido preparado mediante [git diff --cached](https://git-scm.com/docs/git-diff).

El siguiente ejemplo documental ilustra un futuro cierre de T048. Ajustar las rutas al cambio real, incluyendo `turnos.rs` si se modificó, y ejecutar los controles pertinentes antes de confirmar. Si un mismo archivo contiene cambios ajenos, preparar únicamente los fragmentos del grupo. Si ya hay material ajeno en el índice, resolver el aislamiento antes de continuar y conservar intacto el trabajo previo.

```bash
git status --short
git diff
git diff --cached

# Preparar únicamente las modificaciones de la tarea.
git add --patch -- backend/src/shared/contexto.rs
git add --patch -- backend/src/modules/entrevista/turnos.rs
git add --patch -- specs/002-optimizacion-recursos/tasks.md

# Comprobar el conjunto completo que entraría en el commit.
git diff --cached --stat
git diff --cached --check
git diff --cached

# Confirmar solo después de verificar alcance y pruebas.
git commit -m "feat(m02-i3): recuperar contexto autorizado [T048]"

git rev-parse HEAD
git status --short
```

El ejemplo asume que los archivos ya se encuentran bajo seguimiento. Para un archivo nuevo revisado por completo se puede usar `git add -- ruta/exacta`. Los comandos anteriores son una referencia de uso futuro. No se ejecutó la secuencia de preparación ni se creó un commit para elaborar este informe.

Un [commit de Git](https://git-scm.com/docs/git-commit) registra el contenido preparado en el historial de la rama local. No se propone ejecutar `git push`, reescribir el historial ni enviar artefactos fuera del proyecto.

### 10.8. Estado del repositorio y primera referencia

Durante el análisis se identificó la rama `feature/prototipo` con el siguiente HEAD, correspondiente a la referencia M01.

```text
ee733de7a03083c3c1492aba041c21ed16ab37de
```

Se observaron modificaciones previas en `.dockerignore`, `.gitignore`, `.specify/memory/constitution.md` y `README.md`. También había archivos sin seguimiento, entre ellos el directorio de M02, informes, ZIP de evidencias y herramientas. En el momento de la inspección no se observaron rutas preparadas en el índice. Esa situación debe comprobarse nuevamente antes de un commit futuro.

**Recomendación inicial.** Preparar un commit documental de M02 antes de modificar producción. Seleccionar expresamente los documentos autorizados y revisar las diferencias previas que se pretenda incorporar. Conservar el SHA de M01 como comparador original. Evitar `git add .`, la inclusión indiscriminada del árbol y el autocommit global. Verificar la selección de la funcionalidad de Spec Kit al preparar clones independientes, porque `.specify/feature.json` está ignorado en la configuración local.

### 10.9. Relación entre commits y evidencias experimentales

```mermaid
flowchart TD
    A[Revisión inicial reproducible] --> B[Medición anterior]
    B --> C[Grupo coherente de tareas]
    C --> D[Pruebas dirigidas]
    D --> E{¿Resultado satisfactorio?}
    E -->|No| F[Conservar diagnóstico y corregir]
    F --> D
    E -->|Sí| G[Commit local de implementación]
    G --> H[Medición posterior]
    H --> I[Comparación y evidencias]
    I --> J[Commit documental]
    J --> K{Puerta de incremento}
    K -->|Avanzar| L[Siguiente incremento]
    K -->|Corregir| C
```

| Referencia | Contenido | Dónde conservarla |
|---|---|---|
| SHA anterior | Estado previo utilizado para medir. | Manifiesto del brazo de referencia, junto al SHA de M01. |
| SHA candidato | Código exacto de la modificación evaluada. | Manifiesto congelado antes de la medición posterior. |
| SHA documental | Informe, resultados saneados y actualización de evidencias. | Índice de evidencias al incorporar posteriormente la revisión ya creada. |

Un commit puede servir como candidato de una comparación y referencia anterior de la siguiente. Evitar que un documento pretenda incluir el hash del mismo commit que todavía se está creando. Cuando el árbol difiera del commit medido, conservar una diferencia reproducible saneada con huella o registrar la réplica como no reproducible.

Esta separación permite atribuir cambios de RAM, SQL, contexto, prompts y planificación a revisiones identificables. Si se modifican varias variables simultáneamente y no hay comparaciones adicionales, limitar la atribución al conjunto. Un commit permite localizar el cambio. La mejora solo se acredita con el resultado experimental correspondiente.

### 10.10. Documentos que podrían incorporar la política

| Documento | Incorporación recomendada |
|---|---|
| [tasks.md](../specs/002-optimizacion-recursos/tasks.md) | Regla de grupos, excepciones por coherencia y revisión del índice. |
| [plan.md](../specs/002-optimizacion-recursos/plan.md) | Referencias reproducibles antes y después de cambios relevantes. |
| [evidence-plan.md](../specs/002-optimizacion-recursos/evidence-plan.md) | Distinción entre SHA anterior, candidato y documental. |
| [contracts/validacion.md](../specs/002-optimizacion-recursos/contracts/validacion.md) | Identificación inequívoca del código medido. |
| [quickstart.md](../specs/002-optimizacion-recursos/quickstart.md) | Procedimiento de revisión, selección y commit local. |

Mantener una definición principal en Tasks y referencias breves donde corresponda, de acuerdo con DRY. La política puede adoptarse sin modificar la Constitución ni las habilidades instaladas y sin crear un séptimo contrato. Una extensión propia solo se justificaría si durante la ejecución se demuestra una necesidad que las reglas documentales no resuelven.

## 11. Preparación por incremento

| Incremento | Tareas | Preparación | Condición pendiente |
|---|---:|---|---|
| I1 · Línea base | 15 | Condicionada | H06 y tratamiento inicial de la disponibilidad del corpus en H01. |
| I2 · Integridad | 24 | Preparado documentalmente | Superar la puerta de I1. |
| I3 · Memoria y contexto | 16 | Condicionada | H02 y hallazgo medio M01. |
| I4 · Intenciones | 14 | Requiere ajuste | H01. |
| I5 · Planificación | 20 | Requiere ajuste | H02 y hallazgos medios M02 y M03. |
| I6 · Evaluador | 15 | Preparado documentalmente | Integración efectiva de I5. |
| I7 · Recursos | 12 | Requiere ajuste | H03 y H04. |
| I8 · Validación integral | 30 | Requiere ajuste | H05, H06 y puertas anteriores. |
| **Total** | **146** | **Preparación condicionada** | **Los resultados del producto siguen pendientes.** |

## 12. Recomendación final

**Dictamen para `$speckit-implement` — preparado con correcciones focalizadas pendientes.** El diseño puede conservarse. No se justifica rehacer la especificación, regenerar la planificación o sustituir las 146 tareas.

La intervención documental recomendada mantiene el siguiente orden de prioridades.

1. Separar el déficit de catálogo del avance técnico independiente, manteniendo íntegros SC-05 y SC-15.
2. Precisar la calibración inicial segura del presupuesto de tokens.
3. Garantizar las guardas durante el despliegue normal, incluso sin ejecutor experimental.
4. Adelantar la adaptación del navegador necesaria para T114.
5. Adaptar el ejecutor heredado al contrato de recuperación y conciliación de M02.
6. Delimitar la equivalencia de instrumentación entre M01 y M02 antes de cerrar EV01.
7. Incorporar la política propuesta de commits locales por grupos coherentes de hasta cuatro tareas y por hitos verificables.
8. Resolver las cuatro precisiones de severidad media sobre concesión de prueba, autorización IPC, transición del Evaluador y granularidad.

Tras incorporar las correcciones autorizadas, repetir `$speckit-analyze` y comprobar las dependencias afectadas antes de avanzar a la ejecución integral de `$speckit-implement`. Conservar la Constitución 2.1.1, los seis contratos, las garantías clínicas y de seguridad, la autonomía técnica y los objetivos de SC-01–SC-16.

**Límite del dictamen.** La suficiencia documental permite organizar el trabajo pendiente. La reducción de RAM, el ahorro de inferencias, la mejora de latencia, la capacidad funcional y el piloto de cinco estudiantes quedan sujetos a evidencia reproducible. Este informe conserva los hallazgos y las propuestas de investigación sin aplicarlos a los artefactos normativos.
