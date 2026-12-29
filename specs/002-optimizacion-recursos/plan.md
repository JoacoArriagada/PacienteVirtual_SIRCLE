# Plan de implementación · Optimización de recursos y arquitectura de agentes

**Paciente Virtual SIRCLE · 2026-12-16** · Funcionalidad Spec Kit `002-optimizacion-recursos` · Rama Git `feature/prototipo` · [Especificación](spec.md) · [Checklist](checklists/requirements.md)

**Responsable técnico** Joaquín Arriagada · **Estado** Diseño de Plan, fases 0 y 1. Implementación y validación experimental pendientes.

## Resumen

El objetivo es sostener más turnos clínicos útiles dentro de plazo con menor RAM, p95 de entrevista e inferencias por turno útil que M01, a igualdad de recursos. Reducir también tokens, CPU y trabajo redundante, justificando toda regresión. El dictamen de [SC-15](contracts/validacion.md) exige demostrar las cuatro mejoras conjuntamente. Seguridad, integridad, fidelidad y continuidad tienen prioridad sobre la tasa de respuestas rápidas.

Se conserva el prototipo y se modifica su recorrido crítico. Resolver reenvíos y preguntas inequívocas antes de preparar contexto, excluir trabajo concurrente del mismo intento y arbitrar la única inferencia entre cuatro agentes. Mantener el estado clínico en SQLite, el permiso en un planificador interno respaldado por un registro durable y el acceso técnico de los trabajadores al motor compartido. El [análisis de partida](research.md) identifica recorridos, alternativas y límites de la evidencia.

## Contexto técnico

| Dimensión | Decisión |
|---|---|
| Aplicaciones | Monorrepositorio de dos aplicaciones independientes. Frontend HTML, CSS y TypeScript 5.9.3, Node 24 para construir y probar, Nginx. Backend Rust edición 2024, imagen de compilación 1.100, Axum 0.8.9 y Tokio 1.54.1. REST/JSON de mismo origen. |
| Dependencias | Mantener Cargo.lock, rusqlite 0.37.0 bundled, reqwest 0.12.28, serde/serde_json, sha2, getrandom, clap y anyhow. Playwright Core 1.64.1 y Chromium para recorridos. No añadir framework, servidor de colas ni modelo. Verificar memoria y equivalencia del contador local de tokens antes de incorporar cualquier dependencia. |
| Almacenamiento | SQLite embebida, una base por despliegue. Tres escenarios, 14 fuentes con versiones y huellas, FK y volúmenes de datos y pesos. Bases independientes para ensayos. |
| Plataforma | Linux local y Docker Compose. Tres servicios permanentes y un inicializador temporal. Comparador histórico CPU i5-12500H, unos 15,29 GiB visibles, Ollama 0.40.5 y Qwen 3.5 4B Q4_K_M. Verificar equipo efectivo. |
| Pruebas | Cargo, tower, tempfile, dobles HTTP, Node test, recorridos reales, clínica etiquetada y campañas emparejadas. Diferenciar evidencia histórica, simulación y medición real. |
| Escala | Un turno por intento, una inferencia global, dos entrevistas pendientes en total, tres FIFO lógicas de paciente, una persistente del Evaluador. Presupuesto conjunto de 6 GiB para servicios más 2 GiB de margen en el anfitrión. Piloto de cinco 2–2–1 sujeto a evidencia. |
| Aceptación | p95 de entrevistas ≤40 s incluidas esperas, sobre operaciones únicas totales y confirmadas. Confirmación agregada por réplica y selección esperada ≥95 % cada una según [validación](contracts/validacion.md#poblaciones-y-plazos). Cada evaluación visible al docente ≤240 s. Lecturas 200/200, p95 ≤1 s por ráfaga. Cero cruces, invenciones, duplicados, pérdida de confirmaciones y accesos indebidos. Rigen todos los SC. |

## Comprobación constitucional

**Entrada a fase 0.** [Constitución 2.3.0](../../.specify/memory/constitution.md) y especificación activa compatibles. El checklist acredita 16 revisiones documentales. El diseño parte de la topología local, roles, límites y medidas vigentes. Los resultados de M01 se usan como antecedentes. Ninguna ampliación ni excepción requerida.

**Revisión tras fase 1.** La tabla identifica el dueño de cada regla y la evidencia exigida en la ejecución. El resultado de esta revisión es conformidad del diseño. Las puertas de producto siguen abiertas hasta medirlas.

| Principio | Responsable de hacer efectiva la regla | Comprobación |
|---|---|---|
| I | Intentos, valoración, razonamiento, encuestas y devolución | LR completo, pre/post, hipótesis, citas y E12. SC-08–SC-10. |
| II | Frontend y Axum separados por funcionalidad | Instalación, JSON de ejemplo y medición HTTP independiente. E19. |
| III | Sesiones, autorización, cliente y Nginx | Matriz por rol, revisión de archivos públicos, teclado y descarte tardío. SC-01, SC-08. |
| IV | Supervisor, workers y SQLite | Cuatro procesos, canales, voces, entrega congelada y 32 controles. SC-01, SC-04, SC-10, SC-15. |
| V | Compose, inicializador y salud | Arranque sin secretos, degradación y restauración. SC-11. |
| VI | Joaquín y soporte de medición | Comparación reproducible y dictamen por perfil. SC-07, SC-13–SC-15. |
| VII | Contexto y adaptador de inferencia | Antecedentes antiguos y fronteras de tokens. SC-03. |
| VIII | Compose, admisión y observación del host | Presupuestos seleccionables, guardas, residencia y drenaje. SC-12, SC-13. |
| IX | Operaciones, turnos y entregas | Una toma, commit atómico, respaldo y reconciliación. SC-02. |
| X | Validación común y perfiles clínicos | A05–A07, voz, tiempo, citas y abstención. SC-04. |
| XI | Enrutamiento y hechos | Catálogo y corpus independiente, cero falsos positivos rápidos. SC-05. |
| XII | Planificador y supervisor | FIFO, permiso previo, envejecimiento y fin efectivo. SC-06, SC-07, SC-10. |
| XIII | Joaquín y versiones de catálogo | Revisión motivada, familias inéditas y reversión. SC-16. |
| XIV | Trazas restringidas y mediciones | Conciliación de oferta, ejecución, coste, calidad y resultados. SC-15. |

Joaquín decide el avance técnico con versión, condiciones, resultado esperado, evidencia, desviación y decisión de avanzar o corregir. Andrés Santos orienta periódicamente y revisa la demostración y entrega final sin bloquear etapas técnicas. El docente asignado mantiene en la plataforma la aprobación formal de contenidos y rúbricas y los permisos de revisión, rectificación y publicación.

**Ingeniería transversal.** KISS y YAGNI mantienen los cuatro procesos y evitan infraestructura especulativa. SOLID y SoC separan decisión clínica, autorización, persistencia y transporte. Alta cohesión y bajo acoplamiento permiten sustituir la política de despacho sin modificar guiones. DRY comparte comprobaciones de titularidad, pertinencia y commit entre rutas que ya las requieren. SSOT conserva SQLite como autoridad. Fail Fast rechaza antes del cálculo. Defense in Depth comprueba acceso, datos de entrada, canal, resultado y exposición. Graceful Degradation mantiene lo independiente del motor. Testability aísla reglas, reloj, IPC y persistencia. Evidence-Based Engineering vincula cada incremento a una comparación y su reversión.

## Estructura del proyecto

### Documentación de Plan

- [research.md](research.md) recoge decisiones D1–D8 y fundamento de Semana 17.
- [data-model.md](data-model.md) fija entidades, estados, transacciones y migraciones.
- [contracts/api.md](contracts/api.md), [clinica.md](contracts/clinica.md), [planificacion.md](contracts/planificacion.md) e [ipc.md](contracts/ipc.md) definen fronteras y fallos.
- [contracts/recursos.md](contracts/recursos.md) y [validacion.md](contracts/validacion.md) definen configuración, telemetría y dictamen.
- [evidence-plan.md](evidence-plan.md) vincula I1–I8 con las mediciones anteriores y posteriores, su conservación y el [índice de evidencias](evidencias/README.md).
- [quickstart.md](quickstart.md) guía preparación y validación. [Tasks](tasks.md) concreta la ejecución y las puertas.

### Estructura de código y cambios previstos

Rutas relativas a la raíz, salvo las que se indican bajo `backend/src/`. Los archivos propuestos aún no existen. Mantener las ocho responsabilidades bajo cada directorio de agente y sus [controles](../001-simulacion-clinica/contracts/agentes.md).

| Área | Reutilizar o modificar | Cambio acotado |
|---|---|---|
| Entrada | `app/{router,estado,errores}.rs`, `modules/acceso/{sesiones,actividades}.rs`, `shared/autorizacion.rs`, `modules/intentos/{intento,vista}.rs` | Consolidar el gestor en los controles existentes, limitar trabajo bloqueante, propagar llegada, verificar asignación y revisión, resolver pendientes y evitar refrescos integrales por turno. |
| Estado | `sqlite.rs`, `shared/operaciones.rs`, `backend/migrations/` | Añadir 0018–0020 según modelo. Preservar huellas de M01, registrar tomas y evitar dos cálculos. Reusar orden de turnos e índices existentes. |
| Entrevista | `modules/entrevista/{turnos,hechos,traza}.rs`, `shared/{contexto,ficha_aprobada}.rs`, `agentes/{lr,nannu,dan_sparks}/` | Proponer `modules/entrevista/intenciones.rs` para reglas comunes y catálogo privado en `backend/src/modules/entrevista/catalogo/`. Reemplazar dependencia exclusiva de literal, LIMIT 3 y comprobaciones aisladas de palabras. Mantener voces y enrutamiento propio de cada guion. |
| Despacho | `bin/sircle.rs`, `app/{estado,trabajadores}.rs`, `agentes/{supervisor,mensajes}.rs`, `modules/entrevista/ollama.rs` | Añadir `app/planificacion.rs`. Sustituir competencia implícita por canal por elección explícita. Mantener mutex por canal para el intercambio, sin usarlo como cola. Añadir contador y presupuesto común en `shared/presupuesto.rs` para ambas clases. |
| Evaluación | `modules/evaluacion/{entregas,trabajos,evidencia,integridad,criterios,revisiones,rubricas,publicacion,traza}.rs`, `agentes/evaluador/{perfil,inferencia}.rs` | Reutilizar instantánea, acuses, criterios y publicación. Eliminar sondeo escritor vacío, reintento ilimitado y copia completa repetida. Sustituir max+buscar en `ultima` por lectura de revisión descendente limitada a una. |
| Interfaz | `frontend/src/app/{api,semana5}.ts`, `frontend/src/modules/entrevista/{chat,sugerencias}.ts`, `intentos/seleccion.ts`, `razonamiento/entrega.ts`, `devolucion/revision.ts` dentro de módulos | Separar 202 de fallo, conciliar por clave o identificador propio tras reapertura, comprobando la generación de vista, adaptar voz y etiqueta accesible a metadatos autorizados y exponer incidencia al docente asignado. Conservar CSS, recursos, gestos, encuestas y práctica LR. |
| Medición | `shared/trazas.rs`, `backend/tests/`, `frontend/tests/`, `frontend/scripts/`, `pruebas/capacidad/perfiles.ts` | Correlacionar costes y ampliar controles. Proponer `pruebas/capacidad/comparar.ts` para manifiesto, oferta emparejada y dictamen. No usar un servicio auxiliar de producción. |
| Recursos | `compose.yaml`, `inferencia/{preparar.sh,servidor.conf}`, `frontend/servidor.conf`, `backend/Dockerfile` | Mantener imágenes y red. Proponer `perfiles/{8,10,12,16,18,20}g.env` sin secretos. Comprobar que el catálogo se incluye solo en backend y que el cliente no contiene datos privados. |

## Arquitectura de destino

Flechas continuas para datos y discontinuas para control obligatorio. El permiso exclusivo queda en el planificador. El trabajador elegido valida y consume una sola vez la autorización correlacionada por IPC. La salida de las cuatro identidades vuelve por su canal al backend. El evaluador solo consume datos de la entrega. Las lecturas simples no crean turnos.

```mermaid
flowchart TB
    U[Estudiante] <--> F[Frontend TypeScript y Nginx]
    DOC[Docente asignado] <--> F
    F <--> API
    subgraph B[Backend Rust y Axum]
      API --> G[Sesiones, asignación y revisión]
      G <--> DB[(SQLite)]
      G --> R{Enrutador}
      R --> D[Determinista]
      D <--> DB
      D --> V[Validación y confirmación]
      R --> A[Admisión compartida]
      A --> L[FIFO LR]
      A --> N[FIFO Nannu]
      A --> J[FIFO Dan Sparks]
      R --> T[Entrega más trabajo atómicos]
      T --> DB
      T -->|Acuse| API
      DB --> E[FIFO durable Evaluador]
      L --> P[Planificador global]
      N --> P
      J --> P
      E --> P
      P -->|Permiso exclusivo| X[Revalidar toma e intento]
      G -.-> X
      X --> C[Contexto definitivo]
      C <--> DB
      C --> W[Supervisor y canal elegido]
      W --> LR[LR]
      W --> NA[Nannu]
      W --> DS[Dan Sparks]
      W --> EV[Evaluador]
      P -.-> LR
      P -.-> NA
      P -.-> DS
      P -.-> EV
      LR --> V
      NA --> V
      DS --> V
      EV --> V
      V --> DB
      V -->|Tras commit| API
    end
    LR <-->|Con permiso| O[Ollama y Qwen 3.5 4B]
    NA <-->|Con permiso| O
    DS <-->|Con permiso| O
    EV <-->|Con permiso| O
    H[Hardware local y cuotas de Docker Compose] --- B
    INIT[sqlite-init temporal] --> DB
    H --- O
    H --- F
```

### Secuencia de atención y entrega

```mermaid
sequenceDiagram
    actor U as Estudiante
    participant F as Frontend
    participant B as API y sesiones
    participant DB as SQLite
    participant P as Planificador
    participant W as Worker elegido
    participant O as Ollama
    U->>F: Acción clínica
    F->>B: JSON y clave de escritura
    B->>DB: Autorizar y conciliar
    alt Acuse o toma previa
        DB-->>B: Estado autorizado
        B-->>F: 200 o 202, 409 si cambió contenido
    else Intención inequívoca
        B->>DB: Recuperar hecho vigente
        B->>DB: Validar y confirmar turno, traza y acuse
        B-->>F: 201 sin IA
    else Entrevista contextual
        B->>P: Admisión y FIFO del paciente
        alt Sin capacidad o plazo
            P-->>B: Motivo y reintento seguro
            B->>DB: Resolver reserva
            B-->>F: 503 si indisponible o protegido, en otro caso 429 por saturación
        else Elegible
            P-->>B: Permiso exclusivo
            B->>DB: Revalidar y después leer evidencia
            B->>W: Contexto por IPC tras registrar barrera
            W-->>B: Listo con reto
            B->>W: Confirmar permiso del planificador
            W->>O: Una llamada autorizada
            O-->>W: Fin y selección
            W-->>B: Acuse correlacionado
            B->>DB: Verificar resultado, revisión y toma, confirmar
            B->>P: Fin efectivo registrado
            B-->>F: Turno confirmado
        end
    else Entrega
        B->>DB: Congelar entrega, crear trabajo y acuse
        B-->>F: Habilitar post tras commit
        B->>P: Notificar trabajo durable
        P-->>B: Elegir por antigüedad y reservar permiso para ID de ejecución
        B->>DB: Vincular toma al ID y revalidar, leer evidencia solo si tiene éxito
        B->>W: Contexto del Evaluador
        W-->>B: Listo con reto
        B->>W: Confirmar permiso para esta ejecución
        W->>O: Evaluar bajo el mismo límite
        O-->>W: Fin y propuesta
        W-->>B: Criterios y citas
        B->>DB: Guardar borrador y revisión docente inicial
        B->>P: Fin efectivo registrado
    end
```

Los diagramas de [concurrencia](contracts/planificacion.md) y [recuperación](data-model.md) completan los casos de fallo. Se mantiene un proceso por identidad y una instancia de inferencia. La identidad clínica decide qué se puede contestar, el supervisor asigna el canal y el planificador autoriza cada ejecución. En otra etapa, réplicas compatibles y balanceo podrían aprovechar esa separación solo con demanda y capacidad del motor medidas. Excluir de M02 replicación, autoescalamiento, motores adicionales y distribución de SQLite.

## Diseño de pruebas por frontera

| Nivel | Punto de prueba y oráculo |
|---|---|
| Unitarias | Tablas de verdad de autorización y visibilidad, pares mínimos de negación y voz, reloj controlado de expiración, selección FIFO, cálculo de holgura y presupuesto al límite. Inyectar hora y costes en la decisión pura. |
| Integración Rust y SQLite | Migrar bases temporales de versión 26 a cada estado nuevo. Competir por una revisión con barreras de sincronización, provocar fallo antes del commit y perder la respuesta después. Cotejar acuses, citas y operaciones. Verificar que una base ausente no se recrea al servir. |
| Contratos y seguridad | Contrastar las rutas REST con y sin autorización usando tower. Dobles de worker y motor que alteran un campo, entregan tarde o dejan abierto el canal. Verificar rechazo antes de inferir o publicar. Revisar archivos servidos, logs y accesos del docente ajeno. |
| Regresión y navegador | Mantener E01–E24. Controles de sesión anterior, desconexión y nueva pestaña. Comparar referencia de Semana 5 a 1280 × 900 y escala 1, teclado y estados. Adaptar `frontend/scripts/verificar-recorrido-modulo01.mjs` y `frontend/scripts/verificar-chat-integrado.mjs` en I5 para observar una rápida y otra contextual. Reutilizar en I7 y repetir sobre el candidato de I8, conservando la prueba histórica aparte. |
| Motor real y resistencia | Medir con las series de [validación](contracts/validacion.md). Observar selección, llamadas, reservas y estados antes y después de drenar. Correlacionar recursos, calidad clínica y plazos en cada réplica. |

## Estrategia incremental de implementación posterior

La puerta funcional T146 integra pruebas de clon limpio, recorrido, aislamiento, fidelidad, integridad, restauración, colas, degradación protegida y configuración. El ensayo contextual real y la estabilidad con carga se reservan para la aceptación técnica con motor. La comparación física se activa opcionalmente. Las opciones superiores a 6 GiB se validan mediante configuración y pruebas controladas en I7. Activar una opción en el futuro exige comprobar su anfitrión, cuotas y guardas.

Los incrementos I1–I8 son decisiones de secuencia y puertas de validación. Cada uno parte del anterior con las regresiones aplicables satisfechas y conserva una revisión reproducible. Medir la diferencia respecto del anterior y de M01 cuando el equipo cumpla las guardas. Registrar por separado el cierre técnico y los contrastes diferidos por falta de hardware. Antes de activar rutas nuevas, ensayarlas con datos ficticios y contrato de fallos. No habilitar en la demostración una vía de inferencia que aún eluda el control común.

| Incremento y dependencia | Objetivo y archivos principales | Riesgo y evidencia para avanzar | Reversión |
|---|---|---|---|
| I1 · Línea base | Distinguir A0 original, A instrumentado y B según [validación](contracts/validacion.md#equivalencia-de-la-observación). Congelar inventario, particiones del corpus y manifiesto. Usar en I1 material de calibración separado de C. Calibrar observación docente y recuentos sin exponer controles reservados al ajuste. `shared/trazas.rs`, `ollama.rs`, `pruebas/capacidad/`, Compose de laboratorio. | Medición intrusiva o perfiles desiguales. A/A, medición con y sin instrumentación y conciliación de 100 % de desenlaces. Evidencia separada de E01–E24 y de los 32 controles. | Retirar observador y recuperar build fijado. Conservar datos y manifiestos. |
| I2 · Integridad, tras I1 | Autorización, alta, intentos, operaciones, entrega y cliente. Migración 0018, `api.ts`, `chat.ts`, `turnos.rs`, `shared/operaciones.rs`. | Carreras y cierre que se adelanta. A01–A03, A14, rollback y restauración con SC-01–SC-02. Medir llamadas por conflicto y espera SQL. | Drenar, conservar exclusión y usar versión compatible según modelo. |
| I3 · Memoria y contexto, tras I2 | Migración 0019, `shared/{contexto,presupuesto}.rs`, `hechos.rs`, `app/estado.rs`, IPC y vistas. | Perder referentes o duplicar material. L, entrada de frontera, consultas por turno, RAM y CPU por etapa. Ensayar el constructor aislado con concesión exclusiva de pruebas sin IPC. Calibrar el presupuesto preliminar sin inferir. | Conservar versiones y referencias. Retirar proyección defectuosa y bloquear despacho sin presupuesto seguro. |
| I4 · Intenciones, tras I3 | `intenciones.rs`, fichas, perfiles, reglas, cliente de entrevista y trazas. | Falso positivo clínico. Probar A04–A07 y A22–A23 con reglas verificadas de ensayo y mantener C sellado. Registrar el déficit sin impedir el cierre técnico seguro. La aceptación exige 50–100 intenciones comunes, SC-05 y SC-15 completos. | Desactivar versión para nuevas altas y conservar el fundamento de las anteriores. |
| I5 · Admisión y planificación, tras I2–I4 | `app/planificacion.rs`, supervisor, mensajes, trabajadores, `bin/sircle.rs`, `trabajos.rs` y control de generación. Integrar **ambas clases** en el mismo permiso. T087 separa controles mínimos, validación de tokens, calibración del servicio y apertura. T088 adapta el navegador. | Despacho doble, expiración, bloqueo. A08–A10, A14, S y SC-06. Medir antigüedad, rechazo y coste del cambio de régimen. | Parar nuevos despachos, resolver barreras, mantener servicio degradado. Nunca reabrir una vía sin permiso. |
| I6 · Evaluador, tras I5 | Migración 0020, `modules/evaluacion/`, `agentes/evaluador/` y `devolucion/revision.ts`. | Inanición o pérdida de citas. Sustituir el orden legado por llegada y secuencia persistidas sin atribuir precisión al histórico. M, E12, E22 y A14–A16, SC-10. Contrastar tiempo por entrega y efecto en entrevistas. | Suspender toma automática afectada, conservar entregas y resultados y volver a proyección compatible. |
| I7 · Presupuestos, tras I6 | `compose.yaml`, `perfiles/`, scripts de preparación y protección local. | Cuotas ignoradas, presión o falsa disponibilidad. Verificar [protección ordinaria](contracts/recursos.md#control-ordinario-y-observación-experimental) sin observador de campaña. A17–A19, SC-11–SC-13. Verificar el reparto configurable y comprobar o descartar cada presupuesto elegido para uso efectivo. Las mediciones de otras opciones son independientes. | Volver al último perfil verificado con margen y los mismos volúmenes, sin forzar 8 GiB si tampoco cabe. |
| I8 · Validación y entrega, tras I1–I7 | Ejecutores, `backend/tests/`, `frontend/scripts/`, `pruebas/capacidad/`, informes de aceptación. | Verificar primero el [ejecutor](contracts/validacion.md#ejecutor-y-recuperación) y congelar el candidato. Repetir A01–A23, E01–E24, R4 T01–T15 y SC-01–SC-16. Publicar datos faltantes y cupo por modalidad. | No promover candidato que incumple. Conservar evidencias y última combinación compatible de lógica y datos. |

**Dependencias adelantadas.** I1 prepara las cuotas externas de referencia para el Compose histórico de M01. La medición a 6 GiB pertenece exclusivamente al hito comparativo futuro y se ejecuta desde los árboles fijados cuando se active. I7 parametriza las opciones de FR-027 sin exigir desplegarlas todas. I2 conserva el commit de entrega ya existente. I3 e I4 preparan e inspeccionan lógica aislada. I5 incorpora también al Evaluador para no dejar una segunda vía activa, e I6 optimiza su carga y recuperación. No se presupone que cambios parciales acrediten el conjunto.

**Regresiones que requieren adaptación deliberada.** En `backend/tests/{turnos_reenvio,autorizacion,entrevista_http,entrevista_indisponible,entregas,agente_lr,agente_nannu}.rs` conservar las preguntas simples como comprobaciones rápidas y usar un control inequívocamente contextual para esperar IPC o indisponibilidad. En `recuperacion_e22.rs` forzar caducidad sin permitir un segundo POST hasta fin comprobado. Conservar `hechos_lr.rs` y `contexto.rs` para la versión histórica, añadir controles del catálogo nuevo. En `agente_evaluador.rs` cotejar solicitud real y traza privada. No relajar las pruebas de resultado clínico, titularidad, cierre, reanudación ni publicaciones.

**Evidencia por incremento.** Aplicar el [control de versiones de Tasks](tasks.md#control-de-versiones-y-commits-locales-incrementales). Fijar la referencia anterior, medir el candidato exacto y conservar comparación, pruebas, regresiones y dictamen en una revisión documental posterior. Identificar las filas EV aplicables y los destinos del [plan de evidencias](evidence-plan.md). Dimensionar las pruebas según el impacto. Reservar la aceptación integral A/A y A/B y el informe consolidado para I8, conservando la calibración de I1 o completándola en un equipo apto antes de comparar. Mantener la [separación entre revisión documental y controles por incremento](checklists/calidad-tecnica.md#comprobaciones-pendientes-por-incremento). En I8 ejecutar los pares A/A de C con la reserva intacta tras congelar el candidato y antes de los pares A/B.

## Trazabilidad técnica

La columna de problemas usa P01–P06 de investigación. Las relaciones con las fuentes y escenarios siguen en la [especificación](spec.md#requisitos). I1–I8 identifican los incrementos de este plan.

| ID | Incremento y componente | Problemas | Principios | Aceptación |
|---|---|---|---|---|
| FR-001 | I2 · Sesiones y autorización central | P03 | III, IV, IX | SC-01 |
| FR-002 | I2 · Vista, sesión y conciliación del cliente | P01, P03 | III, IV, IX | SC-01, SC-02 |
| FR-003 | I2 · Operación, huella y acuse | P03, P05 | IX, XI | SC-02 |
| FR-004 | I2 · Reserva exclusiva y revisión | P03, P05 | IX, XII | SC-02, SC-06 |
| FR-005 | I2 · Commit de turno, traza y acuse | P03 | III, IX, XIV | SC-02 |
| FR-006 | I4 · Router y clasificación de operación | P03, P05 | II, IX, XI | SC-05 |
| FR-007 | I1, I4, I8 · Inventario, catálogo e intenciones | P04, P05, P06 | X, XI, XIII | SC-04, SC-05 |
| FR-008 | I4 · Resolución rápida y commit común | P03, P04, P05 | IX, X, XI | SC-02, SC-05 |
| FR-009 | I4 · Decisión semántica y abstención | P01, P04, P05 | VII, X, XI | SC-03–SC-05 |
| FR-010 | I3 · Contexto y referencias confirmadas | P01, P02, P03 | IV, VII, VIII | SC-01, SC-03 |
| FR-011 | I3, I5, I6 · Presupuesto, calibración y adaptador | P01, P04 | VII, X | SC-03, SC-10 |
| FR-012 | I4 · Validación común y procedencia | P01, P04 | III, IV, X | SC-04 |
| FR-013 | I4 · Perfiles, voces y reglas de examen | P03, P04 | IV, X | SC-04, SC-08 |
| FR-014 | I5 · Admisión por coste y plazo | P01, P02, P03, P05 | VIII, IX, XII | SC-06, SC-07 |
| FR-015 | I5 · FIFO por paciente y secuencia | P03, P05 | IX, XII, XIV | SC-06 |
| FR-016 | I5 · Planificador y autorización IPC | P02, P05 | IV, VIII, XII | SC-06 |
| FR-017 | I5 · Revalidación y contexto tras permiso | P01, P03, P05 | III, VII, IX, XII | SC-03, SC-06 |
| FR-018 | I2 · Entrega atómica y post independiente | P03, P05 | I, IV, IX | SC-09, SC-10 |
| FR-019 | I5–I6 · FIFO persistente y última salida viable | P02, P03, P05 | IX, XII | SC-06, SC-07, SC-10 |
| FR-020 | I6 · Tomas, recuperación y revisión manual | P03, P05 | V, IX, XII | SC-10, SC-11 |
| FR-021 | I6 · Evidencia, rúbrica y criterios | P03, P04 | I, IV, X | SC-10 |
| FR-022 | I6 · Revisión, publicación y visibilidad | P03, P06 | I, III, IV, XIII | SC-01, SC-10 |
| FR-023 | I2, I5, I7, I8 · Práctica, valoración y razonamiento LR | P03, P04 | I, II, III, X | SC-08 |
| FR-024 | I2, I8 · Encuestas e informe educativo | P03, P04 | I, III, IX | SC-09 |
| FR-025 | I5, I7 · Arranque, identidad y digest | P02, P03, P04 | IV, V, VI | SC-11 |
| FR-026 | I4–I7 · Salud, continuidad y recuperación | P03, P05 | III, V, IX, XI | SC-02, SC-11 |
| FR-027 | I7 · Compose, perfiles y guardas | P02 | VI, VIII | SC-12, SC-13 |
| FR-028 | I1–I6, I8 · Trazas y matriz de regresión | P01, P03, P04, P06 | IV, XIII, XIV | SC-01, SC-15 |
| FR-029 | I1, I8 · Protocolo y mediciones pareadas | P01, P02, P03, P04, P05 | VI, VII, VIII, XI, XIV | SC-03, SC-05, SC-07, SC-12–SC-15 |
| FR-030 | I4, I8 · Curación y versiones reversibles | P04, P06 | X, XIII, XIV | SC-16 |
| NFR-001 | I2–I5, I8 · Autorización, contexto y privacidad en comparación y publicación | P01, P03 | III, IV, XIV | SC-01, SC-15 |
| NFR-002 | I2, I6 · Persistencia y restauración | P03 | IV, V, IX | SC-02, SC-11 |
| NFR-003 | I5–I8 · Planificación y umbrales conjuntos | P02, P03, P04, P05 | VI, VIII, X, XI, XII, XIV | SC-04–SC-07, SC-10, SC-15 |
| NFR-004 | I3, I7 · Propiedad, búferes y drenaje | P01, P02, P03, P05 | VI, VII, VIII, IX, XII | SC-03, SC-12, SC-13, SC-15 |
| NFR-005 | I2, I4, I5, I7, I8 · Paridad, gestos y teclado | P03, P04 | I, II, III | SC-08 |
| NFR-006 | I1, I8 · Telemetría por etapa | P01, P02, P03, P05 | VII, VIII, XIV | SC-03, SC-05–SC-07, SC-12, SC-13, SC-15 |
| NFR-007 | I1, I8 · Manifiesto y matriz de agentes | P01, P02, P03, P04, P05, P06 | II, IV, VI, XIV | SC-11, SC-14, SC-15 |
| NFR-008 | I1, I4, I8 · Corpus independiente y reversión | P04, P05, P06 | X, XI, XIII | SC-04, SC-05, SC-16 |

**Decisión de diseño.** Sin excepciones constitucionales ni complejidad adicional pendiente de justificación. [Dependencias y puertas](tasks.md#dependencias-y-estrategia-de-entrega) separan avance técnico, controles diferidos y aceptación. Las métricas futuras y la suficiencia del catálogo siguen sujetas a las puertas de validación.
