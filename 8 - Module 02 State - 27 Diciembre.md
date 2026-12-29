# 8 · Estado de la implementación del Módulo 02 · 27 de diciembre de 2026

## Dictamen ejecutivo

El tablero de Paciente Virtual SIRCLE registra **128 de 129 tareas funcionales marcadas**, equivalentes al **99,22 % del tablero funcional**. El proyecto declara 146 tareas en total. Las otras 17 corresponden a la fase física opcional y siguen abiertas. Si se divide por las 146 filas, el porcentaje de marcas es 87,67 %. Los dos porcentajes describen denominadores distintos. Tampoco se deben usar como porcentajes de calidad, optimización, confiabilidad, cumplimiento integral de la Constitución o rendimiento. No hay una regla aprobada que convierta progreso de código, fidelidad, recursos y capacidad en una puntuación única del objetivo.

La revisión confirma una arquitectura híbrida implementada que ya ejerce una ruta determinista en un despliegue real, conserva el trabajo clínico durable y condiciona la generación a un permiso global. También confirma que un cierre del tablero no demuestra por sí solo la implementación correcta de la tarea en todas las revisiones. Varias marcas corresponden a pruebas, informes, preparaciones o puertas administrativas. Otras se sostienen en una revisión antecesora, en dobles, en operaciones aisladas o en cotejos por fuente. El inventario individual de este informe explicita la clase de soporte de las 146 filas y separa un hallazgo concreto de una ausencia de verificación. La conclusión global sobre las 128 es **implementación funcional sustancial con validación desigual por revisión y alcance**. No hay base para dar 128 aprobaciones independientes sobre el último árbol.

| Dictamen | Estado | Evidencia principal | Condición para completar |
|---|---|---|---|
| Entrega funcional | 128 marcas, T146 sin decisión vigente para el candidato | T145 b87 con suplemento e1a, controles T116 y T128 | Consolidar producto, tablero y huellas sobre un objeto de revisión inequívoco y registrar el dictamen del responsable |
| Aceptación con Qwen real | Modelo preparado y ruta rápida verificada. Entrevista contextual y Evaluador pendientes | Expedientes r4 y T049 de 27 dic | Vector ficticio acotado, permiso individual, contraste de entrada y salida, calibración vigente y recorridos reales |
| Optimización comparativa | SC-15 sin demostrar | A0 y T115 preliminares, T128 de solo lectura, inventario del corpus sin elegibilidad | A0/A/B comparables, controles reales, corpus a término, pares A/A y A/B e indicadores completos |

La distancia más importante está entre la arquitectura que limita el coste y la demostración empírica de cuánto baja ese coste. La ruta rápida ahorra la llamada para una operación observada, lo que constituye evidencia directa de ese mecanismo. La cuota de 6 GiB configura un máximo de servicios y el preflight exige 2 GiB adicionales en el host. El cambio de techo demuestra una decisión de configuración. El menor consumo medio, menor p95 de entrevistas, menor cantidad de inferencias por turno útil y mayor capacidad útil a igual oferta todavía requieren la campaña.

## Método, límites y reproducción

Se ejecutó el requisito previo de Spec Kit desde la raíz mediante `.specify/scripts/bash/check-prerequisites.sh --json --require-spec --require-tasks --include-tasks`. Localizó el directorio [002-optimizacion-recursos](specs/002-optimizacion-recursos), con plan, especificación, tareas, modelo, contratos, investigación y quickstart. No apareció `.specify/extensions.yml` al inicio. Se contrastó la Constitución con las definiciones y se interpretaron los cierres mixtos según el alcance escrito de cada fila. Se usó `python3 tools/flujo_m02.py estado` para corroborar el grafo funcional, el estado de revisión ciega y el bloqueo de T146. El informe constituye el cambio solicitado en el repositorio. Los análisis temporales y el nuevo índice estructural se realizaron fuera del árbol de trabajo.

El catálogo de fuentes de auditoría incluye [Constitución](.specify/memory/constitution.md), [especificación](specs/002-optimizacion-recursos/spec.md), [plan](specs/002-optimizacion-recursos/plan.md), [tareas](specs/002-optimizacion-recursos/tasks.md), [modelo de datos](specs/002-optimizacion-recursos/data-model.md), [quickstart](specs/002-optimizacion-recursos/quickstart.md), [plan de evidencia](specs/002-optimizacion-recursos/evidence-plan.md), [matriz](specs/002-optimizacion-recursos/evidencias/matriz.csv) e [índice](specs/002-optimizacion-recursos/evidencias/README.md). Los contratos de API, planificación, clínica, IPC, recursos y validación son complementarios. Cuando un expediente y una línea de código hacen afirmaciones diferentes, se identifica el árbol al que pertenece cada una. Un log con una revisión histórica no establece el estado actual de un archivo aunque su contenido siga siendo útil.

La auditoría es estática y documental. Las cifras de suites Rust y Node, Chromium y mediciones físicas citadas provienen de expedientes anteriores de esta sesión de proyecto. Aquí se repitieron la lectura del tablero, la extracción de Graphify, la comprobación documental y las sumas de evidencia. No se levantó otro despliegue ni se volvió a ejecutar una serie clínica o de carga. Para una tarea que solo prepara resultados, la correspondencia entre el oráculo, la configuración y las huellas es tan importante como encontrar el archivo. Para una tarea que cambia comportamiento, se incluyeron referencias al punto de implementación y se consignó la necesidad de repetir donde la evidencia previa no cubre un cambio relevante.

La lectura de la matriz se hizo como CSV con cabecera y 198 filas de datos. Se separó el ID exacto en los campos de controles agrupados y se cotejaron las rutas de informe y archivo desde el directorio de evidencias. Se comprobaron enlaces explícitos de tareas y rutas literales de código. Una ruta de prueba relativa a un expediente carece de sentido al resolverla contra la raíz. Así ocurre con `pruebas/resultados.json` de T087. Se revisó como patrón de salida y se comprobó el expediente de T087 por separado. Una ruta que existe tampoco certifica que el archivo implemente todas las cláusulas de la tarea.

Las sumas se leyeron como manifiestos GNU SHA-256. Para cada entrada se probaron rutas relativas al paquete, raíz, módulo y directorio de evidencias, con resolución restringida al repositorio. Esta prueba compara contra el material presente. Para un manifiesto que incluye insumos de código histórico, una discrepancia con el checkout es un indicio para confrontar el blob del commit. Para una discrepancia en el propio informe o en un artefacto interno del paquete, la comparación con el checkout sí es directamente relevante. El hash verifica bytes. La integridad clínica, la autenticidad de ejecución, la suficiencia de una muestra y el control efectivo del observador son preguntas separadas.

### Revisiones auditadas

- La raíz está en `2903c13fe2b00e09bac37c3e9711b9ca56cc2597` con cambios locales en código, contrato, herramientas y evidencia. El valor `sha` de `estado` corresponde a ese HEAD aunque el tablero se lea del sistema de archivos de trabajo. La combinación resultante no identifica un producto reconstruible.
- `b87a49e278c0a10577399dcbfc98f487ed6cc5f2` es el antecedente directo del rebalanceo de 6 GiB. Tiene la regresión funcional de navegador, CHK090, lectura y la auditoría para Andrés Santos.
- `e1a233bddfdba77163c3f9fc501b329845bdeb68`, árbol `8778f6dcf9154daac7a7cb7ab1e0b46a083d582c`, corrige la verificación de la cuota del inicializador después del rebalanceo. Es el candidato técnico usado para los controles focales y r4.
- `9c01359340428d5ef00047271e5ed8b06cc019e8` es el HEAD del worktree de evidencia del que se leyó código para Graphify. El diff desde e1a contiene expedientes. Ese worktree también contiene evidencia sin seguimiento. El código coincide con el producto del candidato.
- `7774fc8fe3e386bf955eb730e66d44507e214cba` es un candidato histórico del informe anterior. La aprobación histórica sobre `4f5377` pertenece a su propio snapshot. La continuidad de una solución no convierte decisiones anteriores en aprobaciones del árbol de diciembre 27.

La diferencia entre b87 y e1a está localizada en 18 archivos de estado, recursos, inicialización, Compose, perfiles, pruebas y contrato de recursos. Al comparar desde 7774 aparecen además cambios de instrumentación, turnos, evaluación y trazas. El alcance de regresión cambia según cuál sea la revisión base. Se usa b87 para razonar sobre transferencia condicionada de evidencia reciente, y se mantiene 7774 como antecedente técnico.

## Graphify y dependencias observadas

El grafo de raíz en `graphify-out/graph.json` tenía 1913 nodos. La consulta inicial de Supervisor, Ollama, Estado, SQLite y evaluación devolvió símbolos con líneas anteriores al planificador de M02. Por ejemplo, ubicó Estado en la línea 12, mientras el grafo del candidato lo ubica en la línea 101. Esa discrepancia evita usar el grafo anterior como certificación de los enlaces actuales. Sirve para ubicar la estructura de M01 y para observar la evolución de responsabilidades.

Para la revisión de código se usó el intérprete de `.graphify-venv` y la API de extracción de Graphify sobre 232 archivos Git existentes en el worktree del candidato bajo backend, frontend, herramientas, inferencia y pruebas. Se incluyeron Rust, Python y TypeScript/JavaScript. Graphify declaró 29 archivos sin símbolos reconocidos. La extracción produjo 2580 nodos y 8013 relaciones antes de la construcción. El grafo dirigido construido quedó con 2725 nodos, 7732 aristas y 125 comunidades de la configuración local. Los totales de extracción y exportación se refieren a etapas distintas. Se contabilizaron siete bucles sobre el mismo nodo, cero extremos faltantes o colgantes en el JSON final y cero colapsos de pares dirigidos en el diagnóstico sobre ese JSON. Este último dato describe la exportación, no permite recuperar lo que el extractor ya hubiera omitido. El coste de extracción semántica fue cero tokens porque se utilizó AST local. Los documentos se cotejaron directamente fuera del grafo. Los recortes de consultas de 1300 y 850 tokens son límites de salida, tampoco son estimaciones de soporte de todo el código.

| Consulta del candidato | Referencias localizadas | Aplicación en la auditoría |
|---|---|---|
| Entrevista y consumo de control | `turnos.rs:304`, `planificacion.rs:337`, `contexto.rs:107` | Identificar el orden de proyección y compromiso del permiso |
| Supervisor y trabajadores | `supervisor.rs:189` y `app/trabajadores.rs:53` | Diferenciar ejecución controlada del adaptador histórico y localizar revalidación |
| Evaluación durable | `trabajos.rs:286`, `:318`, `:528`, `:604`, `:617` | Seguir cola, toma, contexto, interpretación y persistencia |
| Rectificación y publicación | `revisiones.rs:169`, `publicacion.rs:44`, `evaluacion/traza.rs:18` | Separar decisión del docente, revisión visible y consulta restringida |
| Motor y presupuesto | `planificacion.rs:197` y `presupuesto.rs:115` | Separar disponibilidad, ventana acreditada, plazo estimado y coste medido |

Los nodos con grado alto en el conjunto estructural incluyen ErrorApi (200), Estado (112), archivo de trabajos del Evaluador (107), archivo de turnos (94) y archivo de supervisor (76). Una cuantificación de grado incluye definiciones, referencias y pruebas. ErrorApi reúne un contrato transversal y por eso el grado alto es esperado. Estado y trabajos merecen atención porque agregan políticas con motivos de cambio distintos. La inspección directa corroboró que la política de tiempo, la traducción de errores y la consulta a SQLite cruzan varios límites. Ninguna conclusión se extrae del grado como si fuera complejidad ciclomática. Una arista tampoco prueba si el flujo está activo con la feature, variable de entorno o régimen que se examina.

La primera consulta sobre consumo de control produjo también coincidencias con funciones de nombres comunes. Se seleccionaron los resultados con archivo correcto y se contrastaron con los cuerpos de Rust. Es especialmente importante en `leer`, `procesar`, `guardar` y `autorizar`, que se repiten. El grafo sirve como índice de navegación y acoplamiento. Los invariantes dinámicos se determinaron por guardas, transacciones, declaraciones de configuración y oráculos registrados.

## Arquitectura implementada

```mermaid
flowchart LR
    U[Estudiante o docente] --> F[Frontend TypeScript]
    F --> H[API Rust / Axum]
    H --> D[(SQLite)]
    H --> R[Clasificación de entrevista]
    R -->|Catálogo y evidencia autorizada| D
    R -->|Contexto necesario| P[Planificador Tokio]
    D -->|Entrega durable| P
    P -->|Permiso único y barrera| S[Supervisor e IPC]
    S --> A[LR, Nannu, Dan Sparks o Evaluador]
    A --> O[Ollama local]
    A --> S
    S -->|Validación y commit| D
    G[Cuotas, presión y sensores] --> P
    D -->|Revisión y publicación autorizadas| H
```

### API, operaciones y SQLite

El navegador mantiene el estado necesario para una acción y habla con la API mediante el contrato de sesión e idempotencia. La API controla propietario, asignación, revisión y vigencia de la toma antes de confirmar. La reserva distingue la identidad lógica de una acción del intervalo en que una ejecución tiene derecho a modificar el estado. Una misma clave con el mismo contenido debe recuperar el acuse. La misma clave con contenido diferente debe encontrar conflicto. El reintento deliberado y la conciliación por GET sin la clave son operaciones semánticamente distintas. La vista propia es un mecanismo de recuperación, no un canal para volver a ejecutar.

`shared/operaciones.rs`, `modules/intentos/vista.rs` y los handlers de entrevista y entrega forman una frontera de alto impacto. El diseño reduce dependencia del orden de llegada de la red y del ciclo de vida de una pestaña. Su punto de corrección es la transición durable, en particular que la respuesta confirmada, el efecto, la revisión y la traza se observen de forma coherente. En una carrera, un resultado clínico correcto con dos escrituras sería un fallo. En recuperación, que el cliente vea la confirmación sin haber persistido la operación también sería un fallo. Por eso los expedientes útiles incluyen conteos, estados, acuses y efectos, no solo HTTP 200 o 201.

La evolución a versiones 27, 28 y 29 concentra exclusión, contexto y evaluación durable en migraciones incrementales. El paso 28→29 reconstruye un orden histórico con reglas explícitas y conserva el origen de las llegadas estimadas. Comparar una entrega de fecha heredada con un límite operacional de 240 segundos exige marca de recepción auténtica. Atribuir esa hora retroactivamente falsearía el criterio. Las pruebas de T094 documentan el original, la migración y la vuelta sobre una copia. Su uso apropiado es como control del esquema y de preservación de estado.

### Ruta determinista y entrevistas contextuales

La arquitectura conserva hechos con versión, fase, voz y procedencia. El clasificador decide en una revisión de catálogo vinculada al intento. Si la intención y el hecho son inequívocos, la ruta rápida usa el contenido aprobado y registra la referencia. En caso contextual, el código debe revalidar el intento bajo permiso global, construir los candidatos pertinentes y proyectar antecedentes del mismo intento. Una política de exclusión o una aclaración no debe presentar como síntoma la ausencia de un antecedente. El contrato requiere equivalencia clínica de calidad bajo ambas rutas.

La prueba reciente de P01/LR respondió HTTP 201 a una pregunta de inicio de disnea. La operación quedó ligada al catálogo `entrevista-m02-ensayo-v1`; la traza registró intención `inicio-disnea`, hecho `lr-inicio`, origen catálogo y ruta determinista. Hubo cero filas de inferencia para esa operación, con 13 ms entre recepción y confirmación registrada y 4 ms atribuidos a ejecución durable. Se observó una sola operación sintética. Hay valor probatorio sobre el camino de código y su configuración, y se pierde si se extrapola a voces, fases, cobertura, calidad y latencia no incluidas.

El camino que examina `ejecutar_planificada` en el candidato solicita permiso, comprueba la toma y el intento, selecciona hechos pertinentes, arma `mensajes::Pregunta` y calcula una huella de su contenido antes de consumir el control. La huella del ensayo se refiere a ese objeto tipado y serializado. Un hash del texto HTTP no incluye candidatos ni memoria y no satisface esa unión. Una prueba capaz de exportar localmente esa huella y la cota exacta sobre una copia, antes de autorizar envío y sin modificar la operación ordinaria, reduciría el coste de preparar calibraciones sin debilitar la guarda.

### Planificador, IPC y gestión de incertidumbre

El coordinador usa colas pequeñas y estado de permiso global. Su objetivo es impedir que Ollama se convierta en una segunda cola no medida. La revisión examina `solicitar`, `consumir_control`, `autorizar_canal` y `fin_acreditado` como transiciones distintas. Un permiso permite preparar trabajo bajo reglas precisas. La barrera durable registra que el envío está autorizado y puede quedar incierto. La autorización al trabajador se correlaciona con generación, operación y canal. La finalización observada devuelve permiso y canal. Un timeout de transporte o una pérdida de renovación no equivale a conocer el final físico.

El tratamiento distinto de 429 y 503 materializa condiciones operativas diferentes. El primero puede expresar capacidad o plazo no factible con servicio operativo. El segundo conserva protección activa o ausencia de calibración y evita prometer un reintento automático. La prioridad del Evaluador surge de la edad de la entrega y del coste estimado frente a su plazo. Para evaluar justicia, la población debe contener entregas e entrevistas con competencia real. Una secuencia aislada demuestra admisión y consistencia de barrera, y una ejecución con doble comprueba decisiones temporales programadas. La proporción de rechazos y de confirmaciones útiles bajo trabajo Qwen continúa desconocida.

La ruta marcada de entrevistas y evaluación comparte el permiso. El código contiene también adaptadores históricos, caminos de doble y ayudas de pruebas. En el candidato, el adaptador de Ollama limita una invocación sin permiso a compilación con `debug_assertions` y dirección loopback. Para la afirmación constitucional de autoridad única se debe atar el expediente al modo de build ordinario y revisar que las pruebas/debug se reconstruyan en escenarios aislados. La presencia del código de soporte no basta para declarar una vía activa en el binario de lanzamiento. La verificación de ingeniería adecuada usa el build y configuración distribuidos y confirma que el mismo identificador de operación atraviesa planificador, trabajador y motor.

La prueba de toma larga y la prueba de pérdida de renovación ejercitan puntos críticos. Un riesgo de diseño para ensayos, que se debe resolver con un control dirigido, es demostrar consumo único a través de reinicios y cambios de generación cuando el mismo archivo de configuración aún sea vigente. En el código inspeccionado el estado de ensayo se instala en el coordinador durante arranque. Las barreras durables protegen el incidente de envío incierto. La auditoría no encontró en los expedientes recientes una prueba que documente específicamente el caso **ensayo completado, reinicio, intento de consumir el mismo descriptor nuevamente**. Eso justifica una prueba de regresión propuesta, no una afirmación de repetición demostrada.

### Evaluación y devolución docente

La entrega confirma el corte de información, programa trabajo durable y libera al estudiante del tiempo de inferencia. El Evaluador recibe el conjunto de evidencias autorizado para esa entrega, construye un juicio ligado a criterios y debe producir un borrador completo. La trazabilidad debe distinguir evidencia positiva, ausencia y contradicción entre registros. El cierre de encuesta posterior y la publicación regulan momentos diferentes. La revisión docente conserva sus propios motivo, autor y fundamento. La vista del docente asignado y la vista del estudiante no son equivalentes. La visibilidad de un borrador para medir SC-10 significa primer acceso positivo resultante de lista y detalle válidos. El momento de commit no es un sustituto de esa consulta.

La separación propuesta cumple el objetivo arquitectónico de desacoplar entrega y evaluación costosa. El acoplamiento residual está en `trabajos.rs`, que agrupa coordinación, acceso a SQLite, preparación del contenido, aplicación de resultados y lectura restringida. Es una frontera más frágil para cambios de plazos y recuperación. Antes de mover responsabilidades, conviene fijar la tabla de estados y resolver cuáles pertenecen a persistencia, política de ejecución y publicación. Extraer funciones puras de decisión con un segundo uso concreto o necesidad de verificación es una opción de menor riesgo que introducir servicios.

### Recursos, preparación e inferencia

El candidato e1a reparte **5632 MiB inferencia, 256 backend, 128 frontend y 128 inicializador**. La raíz todavía declara **5120, 512, 256 y 256 MiB**, respectivamente. Los perfiles dan el mismo total de 6144 MiB aunque no son equivalentes para la presión de inferencia. El margen de 2048 MiB se verifica antes de cargar y no pertenece a los límites de servicios. El contrato histórico de 8 GiB de servicios más 2 GiB persiste como referencia en expedientes anteriores. En el ensayo actual corresponde un total de 8192 MiB entre servicios y margen.

La validación comprende tres fronteras: disponibilidad del host, cuotas de contenedor y uso bajo la carga observada. Se observaron cgroups v2, límites efectivos, intercambio cero, sensores y digest del modelo en r4. El arranque protegió el sistema cuando el marcador del inicializador pertenecía a otro boot. La reejecución de inicialización en ese proyecto dio `quick_check=ok` y cotejo igual de 53 tablas. Ese ensayo acredita la recuperación de una preparación y preservación observada de la base. La secuencia completa de respaldo, servicio desde copia restaurada y retorno de todos los componentes es un alcance adicional que debe documentarse por separado del cambio de marcador.

En carga inicial, el grupo de inferencia llegó al 99,36 % del límite de 5632 MiB. El monitor pasivo de 120 s consignó p95 de 98,18 %, máximo de 98,24 %, 115 muestras por encima de 95 %, cero intercambio, cero OOM y PSI full avg10 cero. La temperatura alcanzó 70 °C en el tramo, por encima de la guarda del régimen pausado. Después de que el modelo se descargó naturalmente, el motivo pasó de `cuota_inferencia` a `calibracion_pendiente`. El primer impedimento puede reaparecer con carga y más contexto. El segundo es el motivo final registrado. OOM cero no implica margen para servicio sostenido. El contador `memory.events.max` observado tampoco equivale a un OOM y se debe interpretar junto con la ventana y la cronología.

La ruta rápida respondió durante la preparación real del entorno, pero no genera tokens. Los logs de carga prueban identidad y contexto efectivo de entrevista de 2048. El cap de 4096 para evaluación se encuentra en el presupuesto solicitado. La ventana efectiva de 4096 y su holgura en este cgroup aún requieren verificación. Acreditar ambos contextos exige observar la configuración y la secuencia exactas, incluida la reconfiguración al cambiar de clase y las condiciones de memoria y temperatura.

## Evaluación de principios de ingeniería

| Principio | Evaluación razonada | Acción verificable |
|---|---|---|
| KISS | Un proceso backend central y un motor conservan el despliegue local. Complejidad concentrada en las transiciones y en la preparación por Compose. | Documentar la secuencia de arranque y diagnóstico por causa con el mismo perfil que se ejecuta. |
| SOLID | Versionado de catálogo, contexto, persistencia y supervisor tienen módulos reconocibles. Estado y trabajos tienen varias razones de cambio. | Extraer política de decisión probada cuando permita aislar un fallo definido. Mantener contratos pequeños. |
| DRY | Operaciones y presupuesto tienen primitivas comunes. Las cuotas aparecen en Compose, perfiles, Rust, scripts y contrato. | Verificar igualdad de invariantes en CI y distinguir fuente de configuración de controles independientes. |
| YAGNI | La arquitectura mantiene un motor y evita servicios de autoscalado o coordinación externos. | Tratar opciones superiores como configuración hasta que haya escenario vigente que requiera ejecutarlas. |
| Separación | UI presenta y concilia. Backend evalúa autorización y commit. Ollama produce salida supervisada. | Revisar los caminos alternativos de desarrollo al construir el artefacto de lanzamiento. |
| Cohesión y acoplamiento | Estado conecta cgroups, SQLite y trabajadores. El hub es justificable como composición, pero dificulta verificar el alcance de un cambio. | Añadir casos de integración al cambiar políticas que afectan a más de un consumidor. |
| Fuente única | SQLite preserva toma, intento, referencias, catálogo fijado y entrega. El permiso en memoria coordina el envío. | Verificar recuperación tras divergencias entre memoria y barrera durable. |
| Fallo temprano | Principalmente acreditado por conflicto de revisión, presupuesto, autorización y sensor. | Correlacionar rechazo, cero envío y resolución de la toma en una misma prueba. |
| Defensa en profundidad | Hay autorización de API, proyección propia, permiso, validación y publicación condicionada. | Conservar prueba de trazas y paquete público en cada build que cambie una frontera. |
| Degradación | r4 y las pruebas con dobles muestran posibilidad de mantener rutas seguras con IA cerrada. | Repetir continuidad completa y retorno en copia según T114 tras cambios de configuración. |
| Testabilidad | Suites Rust, reloj controlado, patrones de doble, navegador y fixture de lectura. | Etiquetar las ignoradas y controles físicos en una misma matriz por revisión. |
| Ingeniería con evidencia | T090 y T128 tienen medición delimitada. SC-15 conserva un método explícito. | Ejecutar campaña comparable y evitar atribuir ahorro a cifras observacionales. |

Las fortalezas del diseño se basan en invariantes mutuamente comprobables. Por ejemplo, mantener la identidad lógica en SQLite y limitar al mismo tiempo el permiso físico evita que un reenvío resulte en una segunda llamada. Los costes de esa arquitectura aparecen como espera por permisos, validación bajo transacción, serialización IPC y consultas. La calidad de ingeniería exige observar esos costes y preservar las garantías. Eliminar una comprobación para conseguir latencia inferior produciría una comparación inválida aunque disminuyera el promedio.

Una restricción que merece implementación más disciplinada es el modelo de cuotas de configuración. Un lote de pruebas que repite valores por cada lenguaje detecta diferencias, pero el acoplamiento crece y el cambio se vuelve propenso a omisiones. El caso del inicializador de 128 MiB y la constante 256 anterior ya produjo una falla de arranque. La solución candidata parametriza el valor. El siguiente paso de ingeniería es usar un descriptor revisable para el reparto y validar por separado lo que el kernel impone. No debe sustituirse un sensor o cgroup observado con la configuración declarada. La prueba independiente debe poder descubrir que ambos se contradicen.

Las funciones de transacción y los semáforos protegen el coste de SQLite, pero pueden degradar si se mantienen por I/O o si un cierre cancelado conserva trabajo. Medir caminos de alta contención y los límites de espera permite distinguir un problema de parseo HTTP de una cola de escritor. La instrumentación sobre una clausura no cubre tiempo CPU del resto del backend. A su vez, el CPU de cgroup incluye procesos no atribuibles de forma individual. El informe T090 mejora justamente al separar esas fronteras y deja los límites de la atribución a la vista.

## Hallazgos de consistencia y calidad

| ID | Categoría | Severidad | Ubicación | Resultado y recomendación |
|---|---|---|---|---|
| G01 | Constitución y gobernanza | CRITICAL | Constitución VI y XIV, tareas T146, índice I9, `flujo_m02.py:325` | Cerrar con el estado actual violaría el requisito de candidato limpio y dictamen específico. La marca está correctamente abierta. La raíz presenta 128 marcas, T146 en el tablero enlaza b87 y el suplemento apunta a e1a. El propio árbol e1a contiene solo 95 marcas funcionales. Preparar una revisión integrada y definir de forma explícita el vínculo producto, snapshot, tablero y expediente que consumirá el ejecutor. |
| G02 | Configuración | HIGH | `perfiles/6g.env`, `contracts/recursos.md:11`, e1a | El perfil de raíz y el que pasó en r4 no asignan igual RAM por servicio. No aplicar resultados de 5632 MiB a la configuración de 5120 MiB. Materializar el reparto decidido en un solo candidato. |
| E01 | Trazabilidad de cierre | HIGH | `tools/flujo_m02.py:149`, catálogo de evidencias | El verificador general no comprueba las pruebas o SHA de las 128 marcas funcionales de forma individual. La etiqueta de evidencia inválida vacía es correcta para su alcance. Añadir lectura sistemática de insumos y resultados por marca en el flujo de integración. |
| E02 | Trazabilidad por tarea | HIGH | matriz, T012–T015, T099–T100 | Seis tareas cerradas carecen de fila con ID exacto. Hay evidencia transversal y referencias de fase, pero el revisor no puede reconstruir por la matriz el camino directo del ID a su oráculo. Agregar referencias precisas a expedientes comprobados. |
| E03 | Custodia histórica | HIGH | I7 guardas-copia, I8 preparación, I9 2903/67c5 | Cambios respecto de sumas archivadas y faltantes en paquetes históricos requieren resolver la revisión de origen. Separar checksums de artefactos propios y de insumos Git. Registrar rectificación si el propio paquete difiere. |
| A01 | Aceptación de motor | HIGH | T049–T051, T087–T088, T120, clínica e IPC | Hay modelo y plantilla, pero ningún vector contextual concreto cuenta con contraste y autorización de una ejecución acreditados. Completar preparación offline del vector y ensayar por el planificador. |
| A02 | Calidad de calibración | HIGH | `calibracion.rs`, `planificacion.rs:337`, T087 | Distinguir verificación offline, una autorización de ensayo y costes ordinarios. Incorporar comprobación de consumo único al reiniciar y ejecutar al menos las series mínimas por banda y clase. |
| A03 | Estabilidad del perfil | HIGH | r4, `resources-monitor-summary.json`, recursos | La carga sin generación rozó la cuota y el máximo térmico superó el umbral pausado. Guardas funcionaron. La ventana de Evaluador y el retorno a reposo bajo trabajo requieren controles. |
| A04 | Corpus | HIGH | T002, T060, T125, T126, SC-05 | Cuatro objetivos comparables activos y cero objetivos C validados. El déficit impide dictamen general de ruta rápida y SC-15. Planificar adjudicación con fuentes autorizadas, variantes inéditas y aislamiento de familias. |
| A05 | Atribución | HIGH | T005, T014, T115, T121–T136 | Observaciones parciales mezclan condiciones de reposo y sondas preliminares. La campaña exige oferta comparable, medición de intrusión y control de calidad por par. |
| A06 | Regresión por revisión | MEDIUM | T114, T116, T142–T145 | El delta b87→e1a cubre recursos y afecta estado público. Hay retorno focal con doble y evidencia de preparación. Para el dictamen propuesto, repetir recorrido dependiente del estado y ensayar retorno desde copia con el alcance acordado. |
| D01 | Consistencia de datos | LOW | T045 y `data-model.md:37` | Los dos campos están reconocidos y citados. El rango de líneas incluye el párrafo vecino de Turno y Referencia. Una ancla por entidad da enlaces más estables al editar el modelo. |
| D02 | Semántica operativa | MEDIUM | T113, API, T087 | El texto de estado diferencia modelo disponible y despacho, pero los informes históricos a veces usan «motor listo» de forma general. Referir estado y motivo exacto, con su instante. |
| D03 | Duplicación documental | MEDIUM | T145 histórico, T145 b87, suplemento e1a e índice | Los informes responden a revisiones legítimas. Los rótulos de «actual» divergen. Conservar historial, publicar un puntero único al candidato vigente y dejar claras las excepciones de transferencia. |
| M01 | Coste instrumental | MEDIUM | T090, observador, I6 | Los sondeos nativos y bytes en fronteras están medidos en el expediente. Usarlos como referencia de contención, con su sobrecarga. Las métricas del motor permanecen fuera del alcance. |
| M02 | Aceptación y lectura | MEDIUM | T128, SC-14, T129 | La lectura local reciente acredita su escenario y no bloquea la prueba funcional. T129 requiere además la variante física en su configuración. Separar ambas filas de registro. |

No se identificó un segundo requisito sin tarea que impida la funcionalidad de base. El hallazgo constitucional crítico es una condición al intentar cerrar T146 en el estado observado. No se acusa una infracción consumada, ya que T146 sigue abierta. Los hallazgos de duplicación y ambigüedad son dos problemas documentales acotados a revisión vigente y estado de motor. El informe registra 16 hallazgos en su tabla. Las hipótesis de arquitectura y los controles recomendados en el resto del texto aportan contexto para resolverlos.

### Restricciones del modelo de datos

| Campo canónico | Ubicación | Tarea implementadora | Cotejo |
|---|---|---|---|
| `Sesion.huella`, `Sesion.vence` | modelo, fila Identidad, Sesión y Asignación | T022 | Cita explícita. Duración publicada de 8 h, huella del token y caducidad en segundos pertenecen a sesión. |
| `Intento.revision` | modelo, fila Intento | T023 | Cita explícita. Aumenta con escritura confirmada. No usar la revisión como identificador de operación. |
| `Operacion.clave`, `Operacion.huella`, `Operacion.respuesta` | modelo, fila Operación | T023 | Cita explícita. Cotejar validación 1–128 bytes, ámbito, acción y huella de JSON tipado. |
| `Reserva.toma_id`, `Reserva.vence` | modelo, fila Reserva | T024 | Cita explícita. Distinguir segundo UTC de renovación y milisegundos para recepción. |
| `Ejecucion.id` | modelo, fila Ejecución | T021, T080 | Citas explícitas. Un ID de ejecución durable no es una credencial ni la toma en sí. |
| `Catalogo.version`, `Intencion.id` | modelo, fila Catálogo | T045, T061 | Citas explícitas. Identificador dentro de la versión y asociación inmutable al alta sostienen la reversión. |
| `Trabajo.intentos`, `Trabajo.manual`, `Trabajo.llegada_ms`, `Trabajo.secuencia` | modelo, fila Trabajo | T094 | Citas explícitas. Separar recepción histórica estimada y condición manual sin toma. |

Este recuento toma como canon los 15 identificadores `Entidad.campo` explícitos de la sección de entidades. En los nombres exactos y anclas inspeccionados no se observó un campo explícito sin cita implementadora, ni una contradicción directa de valores. Hay más invariantes expresadas en prosa, por ejemplo una entrega por intento, restricción temporal de turnos antecedentes, inmutabilidad de resultados publicados y pertenencia de evidencia. Estas reglas requieren verificación de esquema y flujo aun cuando carecen de un nombre formal que añadir al recuento de citas. Evitar que la cobertura sintáctica de 15 campos se interprete como demostración de todas las restricciones.

### Estado de los criterios de éxito

| Criterio | Soporte revisado | Parte pendiente o límite |
|---|---|---|
| SC-01 | Suite de autorización, CHK090 con ocho testigos y escaneo del paquete en b87. T128 confirma denegaciones en e1a. | La ejecución física con trazas de la campaña sigue pendiente. T128 no tiene mensajes al motor que se puedan inspeccionar. |
| SC-02 | Idempotencia, migración, reenvíos, competición y estado confirmado bajo controles funcionales. | Al trasladar resultados se debe mantener la identidad del build y repetir los caminos que altere un cambio de persistencia. |
| SC-03 | Diálogos aislados, proyección y límites; plantilla GGUF confirmada. | Entrada exacta, recuento completo, contraste con y sin prefijo y salida para ambas clases con Qwen. |
| SC-04 | Fidelidad de rutas controladas, referencias respaldadas en subconjunto y abstención focal. | Una entrevista contextual real y la selección y calidad por familia en el corpus exigido. |
| SC-05 | Una operación real de catálogo con cero inferencias y cinco reglas respaldadas. | Corpus independiente de 50 a 100, contrastes sin falsos positivos y menor gasto de inferencias por turno útil. |
| SC-06 | Planificador integrado, permisos y recuperación probados con reloj y dobles. | Oferta continua de ambas clases con motor, preservación de barrera y resultados dentro de plazo. |
| SC-07 | Se conoce la política de tiempos y la conciliación. | p95 de entrevista total y confirmada dentro de 40 s y confirmación agregada ≥95 % en las réplicas de aceptación. |
| SC-08 | Navegador LR, instrumentos y teclado en la regresión b87. | Para e1a, repetir controles que dependen de estado público y degradación en el candidato integrado. |
| SC-09 | Pre y post con reapertura y publicación condicionada en ensayos funcionales. | Custodiar los resultados exactos por intento y no contar casos omitidos de navegadores como ejecutados. |
| SC-10 | E12/E22 con dobles y controles de borrador, revisión y resultado único. | Observación de visibilidad al docente en hasta 240 s con carga real, incluyendo las ofertas tardías y sin confirmar. |
| SC-11 | Restauración con fixtures, retorno T114 1/1 y recuperación de marcador r4 con 53 tablas preservadas. | Revalidación focal a e1a tiene alcance explícito. Completar al congelar la revisión si la secuencia física completa forma parte del dictamen que se quiere emitir. |
| SC-12 | Perfiles estáticos y cuotas efectivas de r4, activación anómala contenida. | Uso estable con ambos contextos y sin exceso, parada preventiva u OOM en la ventana de aceptación. |
| SC-13 | Telemetría pasiva corta y herramientas para cortes. | Drenaje, retorno y 15/30/60 minutos con actividad comparable y residencia fijada. |
| SC-14 | Dos ráfagas T128 en e1a con 200/200, cero inferencias, p95 344 y 316 ms. | La variante física para T129 requiere su propio expediente. Referencia de 438/384 ms es histórica y no constituye evidencia causal. |
| SC-15 | Marco estadístico probado con entradas controladas y referencia histórica. | Faltan las cuatro mejoras en pares válidos y las 32 combinaciones verificadas en alcance comparable. |
| SC-16 | Catálogo y rectificación con evidencias de ensayo, T139 complementa entrevista y Evaluador. | No generalizar un caso de rectificación a toda modificación futura. Mantener decisiones motivadas, familias e historial por revisión. |

## Auditoría documental de evidencia

Los 198 registros de la matriz apuntan a archivos existentes para sus campos no vacíos de informe y artefacto. Todos los enlaces Markdown de evidencia en las líneas principales de las tareas resolvieron. **122 de las 128 marcas** tienen al menos un ID exacto en la matriz. Las seis ausentes son T012, T013, T014, T015, T099 y T100. La búsqueda por ID exacto incluye celdas de controles separadas por punto y coma. No imputa una fila de T104 a toda la fase I6. Puede haber en el índice publicaciones útiles que requieran asociación manual. El valor 122/128 es densidad de trazabilidad directa en la matriz. No mide éxitos de ejecución.

Se localizaron 143 manifiestos `SHA256SUMS`. En la resolución descrita, 124 quedaron íntegros y 19 tienen al menos una discrepancia. Se observaron 862 entradas coincidentes, 60 con al menos un archivo candidato pero sin coincidencia y seis sin ruta local resoluble. Entre los ejemplos de código histórico están `backend/tests/preparacion.rs` y `backend/tests/t114_retorno.rs` en el paquete 2903. El paquete T108 sigue citando un archivo `compose-8g.yaml` retirado de la raíz activa. La evidencia de I8 de preparación incluye rutas a logs que no aparecieron. Algunos manifiestos apuntan a sus propios informes o utilitarios que tienen bytes distintos. La triage debe resolver primero ese último grupo porque no depende de que el fuente del producto haya evolucionado. No modificar el expediente histórico para acomodar el hash. Restaurar copia verificada o publicar un suplemento explícito.

Los seis paquetes del 27 dic que soportan el suplemento, tokenizer, T116, T128, r4, T145 y T146, suman **78 entradas verificadas**. El cierre T090 suma ocho entradas verificadas también. Para consumo externo del paquete, verificar por separado que las bases y trazas son sintéticas y que las identidades incluidas pertenecen al universo autorizado del ensayo. Los datos empaquetados se describen como fixtures. El verificador de huellas no puede certificar esa declaración. La custodia del original y de datos no necesarios para revisión debe permanecer fuera de una distribución pública del proyecto.

### T090 como referencia de medición

El expediente actual de T090 registra 75/75, 72 entrevistas útiles y tres entregas visibles en cerca de 940,6 s con doble. Tiene 75 filas correlacionadas de CPU SQLite, CPU del backend y trabajador, copias observables y sondeos instrumentados. El total de CPU de aplicación fue de aproximadamente 1,356 s y se calculó sumando backend correlacionado y trabajador para los casos con IPC. Los bytes se delimitan a fronteras documentadas. El callback nativo distingue contención del escritor, incluso cuando el resultado final se confirma. El proceso normal conserva ausencias para las medidas que solo cubre el binario instrumental. El par comprimido verificó equivalencia funcional del guion. Su sobrecarga y condiciones impiden presentar el valor como línea base de RAM o como comparación clínica de SC-15.

### T139, T142 y T145 como cadena de supervisión

El replay de 17 referencias de T139 registró diez selecciones cotejadas y siete rechazos sin despacho. La evidencia posterior añade una observación del Evaluador ligada a una referencia opaca nueva. La distribución de esos resultados permite demostrar diagnóstico en dos rutas. Correlacionar los 17 casos históricos con operaciones del Evaluador sería una afirmación adicional y carece de una unión establecida. La decisión de T139 puede usar el alcance documentado de casos nuevos, conservando esa limitación. T140 y T141 prueban activación, reversión y rectificación en fixtures. El resultado de 100 % de rectificación de una operación se comunica como 1/1. La amplitud de familias y de revisiones en producción no proviene de ese conteo.

T142/T143 del candidato b87 registran E22 23/23, suites vecinas 17/17, navegador 1/1, teclado 4/4 y ocho testigos sin filtraciones observadas. El frontend agregado informa nueve aprobadas y dieciséis omisiones que deben mantenerse distinguidas. El expediente específico sí recoge el recorrido separado. El suplemento e1a vuelve a ejecutar 68 controles Rust incluyendo T114, 12 de Node y T128, y cita T142 como evidencia base. Sección afectada del estado público, configuración y recuperación merecen atención al integrar, incluso si las fuentes frontend permanecieron iguales entre candidatos. T144 coteja 94 filas, que son 23 A, 24 E, 15 R4 y 32 responsabilidades. Es un inventario de auditoría, con parciales, y no 94 aprobaciones. El informe funcional correcto debe listar las limitaciones y anexar los dictámenes físicos solo cuando existan.

## Interpretación técnica del objetivo de optimización

La optimización de arquitectura se descompone en mecanismos con distintas métricas. La proyección selectiva reduce trabajo potencial fuera de la ventana. El catálogo evita inferencia en un subconjunto. El planificador limita cola y residencia concurrente, y puede rechazar más trabajo si sus costes son altos. El Evaluador separa acuse y cálculo, con responsabilidad durable y publicación. El presupuesto restringe el uso máximo de recursos. En cada mecanismo existe un riesgo de desplazamiento del trabajo. Por ejemplo, bajar el número de inferencias expulsando preguntas útiles podría mejorar un contador bruto y deteriorar la capacidad funcional. La métrica correcta divide por turnos útiles, exige igual oferta y registra rechazos, espera y calidad.

A0 preserva la lógica histórica. A aplica instrumentación equivalente sin cambiar esa lógica. B pone la arquitectura M02. Primero se mide intrusión, equivalencia y resolución. A/A estima ruido con pares independientes. A/B repite oferta, semillas, calendario, fuentes, condiciones térmicas, hardware y versión del motor. En P se comparan RAM media conjunta de 900 s, p95 de entrevistas confirmadas y capacidad útil en plazo por minuto. En C se contrasta gasto de inferencias por turno útil. La mediana debe superar la banda de diferencias del control y la mejora debe tener dirección correcta en cada uno de los seis pares exigidos. Un requisito de confirmación que mejore mientras baja la oferta no cumple ese diseño. Ningún indicador de CPU, memoria, latencia o capacidad de esta auditoría se presenta como magnitud de ahorro.

Las cifras del catálogo ilustran el problema. Hay 61 candidatos con línea de fuente, 26 anclas únicas, 43 objetivos preliminares y solo cuatro comparables activos asociados a cinco reglas. El inicio de disnea para dos escenarios puede ser una misma intención, según oráculo. En el inventario C hay cero objetivos ya validados y cero pares completos. Si los 43 se adjudicaran, faltarían al menos siete para alcanzar el umbral. El resto de fuentes del workspace amplía opciones de curación, pero sus permisos, equivalencia por brazo, alcance, voz, fase, polaridad, temporalidad o familia deben verificarse antes de agregarlas. La cobertura de la ruta rápida no aumenta por contar nuevas paráfrasis de un objetivo conocido.

## Flujo recomendado

1. **Integración reproducible.** Registrar HEAD local, candidato técnico, árbol, baseline y estado documental. Crear un snapshot limpio con el reparto decidido y verificar que el flujo, módulo, tablero y evidencias corresponderán al mismo objeto de decisión. Los expedientes pueden citar producto ancestral solo con un delta controlado y alcance explícito. Resolver el desfase 95→128 del tablero histórico antes de solicitar T146. El criterio de salida es que un segundo revisor pueda reconstruir el candidato, obtener el mismo estado, verificar huellas y localizar el registro que espera el ejecutor.
2. **Trazabilidad y regresión funcional.** Enlazar los seis IDs sin fila exacta, resolver discrepancias históricas desde su commit y mantener distinta la evidencia retenida en privado. Repetir navegador, degradación/retorno y restauración en copia para el alcance afectado por configuración y estado. Verificar T116/T128 en la revisión final. Consolidar la nota de T145 para Andrés Santos y entregar T146 a Joaquín sobre SHA y evidencia exactos. El criterio de salida es una decisión explícita y un `estado` coherente con el registro, sea aprobación o devolución.
3. **Primer vector Qwen.** Preparar base ficticia e intento nuevo. Extraer el contenido tipado con el mismo constructor de producción y una vía offline sin generación. Validar digest, plantilla, versión de Ollama, ventana efectiva, bytes IPC y cota de entrada incluidas reservas de salida. Emitir un descriptor específico para agente, intento, huella, plazo y entorno. Probar renovación y barrera antes de usarlo. Ejecutar con host apto, una pila y guardas vigentes. Reconciliar envío, fin, salida, commit, rastreo docente y diferencia de tokens. Al fallar una guarda técnica registrar motivo y repetir en nueva fixture cuando corresponda.
4. **Calibración ordinaria y aceptación.** Repetir tanto en frío como en residente para entrevista corta, completa y Evaluador en el régimen fijado. El código exige al menos diez muestras por serie aplicable. Registrar peor coste completo más incertidumbre dentro de 40 s o 240 s según clase. Verificar que RAM, temperatura y presión se sostienen con contexto real durante cambios y residencia. Acreditar entrevista contextual y evaluación clínica de prueba, incluidos T087, T088, T120 y los dos controles reservados del Evaluador. Conservar los resultados de fallos y datos no observables.
5. **Catálogo en paralelo con la preparación funcional.** Curar por fuente, licencia o alcance autorizado, caso, voz, fase, negación, temporalidad y familia. Congelar criterios antes de decidir. Clasificar equivalencia de objetivos comunes A/B por fuente y revisión. Formar familias inéditas, sellar material de reserva y registrar evidencia por candidato y decisiones discrepantes. El criterio de salida es un corpus 50–100 con objetivos independientes, referencia y variantes exigidas. Si queda debajo del umbral, preservar C y ejecutar perfiles válidos autorizados por la regla de continuidad.
6. **Campaña.** Completar T005 y T115, ligar réplica física T128 a T129 y verificar puertas antes de T121–T136. Congelar A0/A/B, ejecutor, ofertas, sistema y observador. Ejecutar A/A y A/B por orden, con un solo brazo y drenaje de colas. Emitir métricas por operación lógica, solicitudes físicas y clase, preservar rechazos, distinguir ausencias de ceros y registrar límites de validez. Promover el dictamen comparativo solo cuando calidad, seguridad, integridad y las cuatro mejoras conjuntas tengan soporte.

### Próximas acciones por herramienta

La revisión de artefactos puede continuar con `$speckit-plan` si se decide formalizar la correspondencia entre producto y snapshot de cierre. El trabajo sobre el perfil, el expediente y los controles de regresión cabe en `$speckit-implement` en un árbol aislado. Volver a `$speckit-analyze` para verificar citas, huellas, matriz y estado después de integrar los resultados. Conviene resolver G01 antes de un registro de T146. Las rutas de ensayo de calibración y la curación de catálogo pueden prepararse en paralelo en copias. La ejecución física comparte un único anfitrión por brazo. Los cambios sugeridos se entregan como propuesta de esta auditoría.

## Cobertura de requisitos y planificación

La tabla reproduce el mapa de ingeniería contra implementación y comprobación. Los 30 requisitos FR y 8 NFR tienen tareas asociadas y los 16 SC están representados en ese mapa. La cobertura de diseño es 38/38 para FR/NFR. Las referencias a SC representan cobertura de planificación, no acreditaciones. Las discrepancias de cobertura probatoria están en los hallazgos y el inventario. La relación por historia considera las etiquetas de tasks.md, incluso si una tarea común conserva dependencias de varios incrementos.

| Requisito | Criterios | Implementación | Comprobación |
|---|---|---|---|
| FR-001 | SC-01 | T022, T027 | T017, T030, T143 |
| FR-002 | SC-01, SC-02 | T027–T029 | T019, T030 |
| FR-003 | SC-02 | T023, T024, T034 | T016, T018, T030, T038 |
| FR-004 | SC-02, SC-06 | T021, T023–T025 | T018, T030, T088 |
| FR-005 | SC-02 | T024, T025, T048 | T018, T030 |
| FR-006 | SC-05 | T064 | T057, T067, T068 |
| FR-007 | SC-04, SC-05 | T002, T060–T063 | T056–T059, T068–T069, T121, T125–T126, T146 |
| FR-008 | SC-02, SC-05 | T064, T065 | T067, T068, T131 |
| FR-009 | SC-03–SC-05 | T048, T063–T065 | T057, T068, T122, T126 |
| FR-010 | SC-01, SC-03 | T045–T048, T080 | T040–T041, T052, T055, T071, T087, T122 |
| FR-011 | SC-03, SC-10 | T049–T051, T087, T099 | T042–T043, T055, T087, T122 |
| FR-012 | SC-04 | T065, T066 | T058, T068, T126 |
| FR-013 | SC-04, SC-08 | T034, T066 | T031, T058, T142 |
| FR-014 | SC-06, SC-07 | T075–T077, T086–T087, T112 | T071, T073, T088, T107, T114, T131 |
| FR-015 | SC-06 | T075, T076, T079 | T071, T088, T131 |
| FR-016 | SC-06 | T079–T085, T087 | T070, T072, T074, T088–T089 |
| FR-017 | SC-03, SC-06 | T048, T080–T082 | T042, T055, T071–T072, T087–T088, T122 |
| FR-018 | SC-09, SC-10 | T026, T095 | T018, T030, T038, T103 |
| FR-019 | SC-06, SC-07, SC-10 | T078–T080, T094–T096 | T071, T087–T088, T090–T091, T103–T104, T129 |
| FR-020 | SC-10, SC-11 | T095–T097, T101 | T091, T093, T103, T114 |
| FR-021 | SC-10 | T098–T100 | T092, T103, T142 |
| FR-022 | SC-01, SC-10 | T101, T102 | T093, T103, T142 |
| FR-023 | SC-08 | T034–T035, T037 | T031, T033, T038, T088–T089, T114, T120, T142 |
| FR-024 | SC-09 | T036, T037 | T032, T038, T142 |
| FR-025 | SC-11 | T082–T083, T087, T109–T111, T113 | T072, T107, T114–T116 |
| FR-026 | SC-02, SC-11 | T064, T085, T086, T097, T113 | T073, T088, T114 |
| FR-027 | SC-12, SC-13 | T108–T113 | T105–T107, T114–T116, T133 |
| FR-028 | SC-01, SC-15 | T003, T009–T012, T025, T065, T079–T084, T100 | T007, T014–T015, T121, T143–T144 |
| FR-029 | SC-03, SC-05, SC-07, SC-12–SC-15 | T009–T013, T119, T121 | T005–T006, T014–T015, T088, T117–T118, T123–T136, T145–T146 |
| FR-030 | SC-16 | T061, T062, T139, T140 | T059, T068, T137, T138, T141 |
| NFR-001 | SC-01, SC-15 | T022, T027, T048, T065, T080 | T017, T030, T143 |
| NFR-002 | SC-02, SC-11 | T021, T024–T026, T045, T094–T097 | T020, T030, T039, T044, T103, T114 |
| NFR-003 | SC-04–SC-07, SC-10, SC-15 | T076–T080, T087, T095–T097, T112 | T071, T088, T107, T117–T118, T126–T131, T134–T136 |
| NFR-004 | SC-03, SC-12, SC-13, SC-15 | T046–T051, T054, T076, T099, T108–T112 | T052–T053, T055, T106–T107, T114–T116, T133, T135 |
| NFR-005 | SC-08 | T028–T029, T037, T066 | T033, T038, T088–T089, T114, T120, T142 |
| NFR-006 | SC-03, SC-05–SC-07, SC-12, SC-13, SC-15 | T009–T013, T065, T079, T119 | T006–T008, T014, T052, T088, T103, T115, T117–T118, T121, T134–T135 |
| NFR-007 | SC-11, SC-14, SC-15 | T001–T004, T009, T013, T119, T121 | T014–T015, T114, T117–T118, T120, T128, T132, T144 |
| NFR-008 | SC-04, SC-05, SC-16 | T002, T060–T063, T140 | T057–T059, T068–T069, T121, T125–T126, T141, T146 |

## Expedientes que requieren reconciliación

Las columnas se refieren a la resolución de rutas de este corte. «Distintas» incluye insumos de código de otra revisión. «Ausentes» significa que el archivo no se resolvió por las raíces consideradas. Para encontrar la primera discrepancia se muestra una entrada por paquete, sin copiar sus datos. Los 19 paquetes representan toda la diferencia respecto de los 124 manifiestos íntegros que encontró el barrido.

| Paquete | Coinciden | Distintas | Ausentes | Primera entrada a reconciliar |
|---|---:|---:|---:|---|
| [I5/20261219-07630839-T071-T074](specs/002-optimizacion-recursos/evidencias/I5/20261219-07630839-T071-T074/SHA256SUMS) | 3 | 4 | 0 | `pruebas/T071-planificacion.log` |
| [I5/20261219-1d3b1fde-T077](specs/002-optimizacion-recursos/evidencias/I5/20261219-1d3b1fde-T077/SHA256SUMS) | 3 | 3 | 0 | `pruebas/T077-planificacion.log` |
| [I5/20261219-3a48c5d8-T076](specs/002-optimizacion-recursos/evidencias/I5/20261219-3a48c5d8-T076/SHA256SUMS) | 3 | 1 | 0 | `pruebas/T076-planificador.log` |
| [I5/20261219-e99af798-T075](specs/002-optimizacion-recursos/evidencias/I5/20261219-e99af798-T075/SHA256SUMS) | 3 | 1 | 0 | `pruebas/T075-ingreso-recuperacion.log` |
| [I5/20261219-t070-planificador-doble](specs/002-optimizacion-recursos/evidencias/I5/20261219-t070-planificador-doble/SHA256SUMS) | 0 | 4 | 0 | `manifiesto.json` |
| [I5/20261220-T088-rerun-ff970e0a](specs/002-optimizacion-recursos/evidencias/I5/20261220-T088-rerun-ff970e0a/SHA256SUMS) | 6 | 11 | 0 | `addendum-T088-pares.md` |
| [I6/20261220-T093-recorrido-navegador-c68fa](specs/002-optimizacion-recursos/evidencias/I6/20261220-T093-recorrido-navegador-c68fa/SHA256SUMS) | 12 | 7 | 0 | `pruebas/compose-r5/compose-ps.log` |
| [I7/20261219-guardas-copia](specs/002-optimizacion-recursos/evidencias/I7/20261219-guardas-copia/SHA256SUMS) | 1 | 7 | 0 | `informe.md` |
| [I7/20261222-T105-T116-auditoria-limpia-2fd](specs/002-optimizacion-recursos/evidencias/I7/20261222-T105-T116-auditoria-limpia-2fd/SHA256SUMS) | 6 | 1 | 0 | `../../../../../backend/tests/t114_retorno.rs` |
| [I8/20261219D-preparacion-c63dc50](specs/002-optimizacion-recursos/evidencias/I8/20261219D-preparacion-c63dc50/SHA256SUMS) | 17 | 0 | 3 | `B/axum.log` |
| [I8/20261220-T142-T143-preparacion-0d2091a8](specs/002-optimizacion-recursos/evidencias/I8/20261220-T142-T143-preparacion-0d2091a8/SHA256SUMS) | 4 | 2 | 0 | `public-manifest.csv` |
| [I9/20261224-T105-T116-revalidacion-2903](specs/002-optimizacion-recursos/evidencias/I9/20261224-T105-T116-revalidacion-2903/SHA256SUMS) | 3 | 4 | 1 | `backend/tests/preparacion.rs` |
| [I9/20261224-T107-guardas-67c5](specs/002-optimizacion-recursos/evidencias/I9/20261224-T107-guardas-67c5/SHA256SUMS) | 5 | 4 | 0 | `backend/src/app/recursos.rs` |
| [I9/20261224-T107-preparacion-67c5](specs/002-optimizacion-recursos/evidencias/I9/20261224-T107-preparacion-67c5/SHA256SUMS) | 3 | 1 | 0 | `backend/tests/preparacion.rs` |
| [I9/20261224-T107-router-67c5](specs/002-optimizacion-recursos/evidencias/I9/20261224-T107-router-67c5/SHA256SUMS) | 3 | 1 | 0 | `backend/tests/router.rs` |
| [I9/20261224-T107-seam-integrado-f05de19e](specs/002-optimizacion-recursos/evidencias/I9/20261224-T107-seam-integrado-f05de19e/SHA256SUMS) | 9 | 2 | 0 | `backend/src/app/estado.rs` |
| [I9/20261224-T108-67c5e244](specs/002-optimizacion-recursos/evidencias/I9/20261224-T108-67c5e244/SHA256SUMS) | 10 | 1 | 1 | `compose.yaml` |
| [I9/20261224-T109-T113-f05de19e](specs/002-optimizacion-recursos/evidencias/I9/20261224-T109-T113-f05de19e/SHA256SUMS) | 12 | 5 | 1 | `backend/src/app/recursos.rs` |
| [I9/20261224-T128-ca18f78e](specs/002-optimizacion-recursos/evidencias/I9/20261224-T128-ca18f78e/SHA256SUMS) | 7 | 1 | 0 | `backend/src/app/estado.rs` |

## Inventario individual de las 146 tareas

Cada entrada contiene el dictamen delimitado de esta auditoría. «Marcada» es el estado del tablero de raíz, no una nueva aprobación. Las referencias de código corresponden a rutas literales localizadas, con un máximo de tres por tarea. Las referencias probatorias priorizan enlaces expresos y registros de matriz. El número de filas ayuda a encontrar el expediente y no pondera su calidad. La anotación por ID explica el oráculo relevante, la dependencia o la brecha de revisión. Los casos con doble, histórico, revisión documental o control físico se conservan en su alcance.


### I1 · Referencia A0, instrumentación y ejecutor inicial

**[T001](specs/002-optimizacion-recursos/tasks.md#L67) · Marcada.** La identidad congelada de A0 permite reabrir la ejecución histórica. Exigir árbol y condiciones de adquisición en cada invocación del comparador.
 Evidencia: [20261217T124202Z-I1-1501dea0/informe.md](specs/002-optimizacion-recursos/evidencias/I1/20261217T124202Z-I1-1501dea0/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: ninguna.

**[T002](specs/002-optimizacion-recursos/tasks.md#L68) · Marcada.** El inventario y la separación de familias habilitan trabajo preparatorio. Las 61 líneas cotejadas no equivalen a 61 intenciones acreditadas para C.
 Evidencia: [20261217T124202Z-I1-1501dea0/informe.md](specs/002-optimizacion-recursos/evidencias/I1/20261217T124202Z-I1-1501dea0/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T001.

**[T003](specs/002-optimizacion-recursos/tasks.md#L69) · Marcada.** Una matriz de responsabilidades describe cobertura prevista y evidencia localizada. Mantener resultado individual de cada combinación actor-responsabilidad.
 Evidencia: [20261217T124202Z-I1-1501dea0/informe.md](specs/002-optimizacion-recursos/evidencias/I1/20261217T124202Z-I1-1501dea0/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T001.

**[T004](specs/002-optimizacion-recursos/tasks.md#L70) · Marcada.** El presupuesto se comprueba en Compose y en el anfitrión. La fuente del reparto cambia entre raíz y candidato aunque la suma coincida.
 Código o prueba localizada: [compose-6g.yaml](pruebas/capacidad/compose-6g.yaml).
 Evidencia: [20261217T124202Z-I1-1501dea0/informe.md](specs/002-optimizacion-recursos/evidencias/I1/20261217T124202Z-I1-1501dea0/informe.md), [20261217T131908Z-I1-T004/informe.md](specs/002-optimizacion-recursos/evidencias/I1/20261217T131908Z-I1-T004/informe.md). Filas de matriz por ID: 2.
 Predecesoras de la fila: T002, T003.

**[T005](specs/002-optimizacion-recursos/tasks.md#L71) · Hito físico pendiente.** El probe frío y las diez sondas residentes previas tienen oferta no clínica. Falta medir A0 intacto con el calendario congelado.
 Evidencia: [T005-T115-recursos-qwen/informe.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-integracion-6g-b87a49e2/T005-T115-recursos-qwen/informe.md). Filas de matriz por ID: 2.
 Predecesoras de la fila: T004, T014.

**[T006](specs/002-optimizacion-recursos/tasks.md#L77) · Marcada.** La prueba del ejecutor debe detectar un reenvío automático incluso cuando la respuesta final parezca correcta. Preservar la modalidad histórica.
 Código o prueba localizada: [perfiles.test.ts](pruebas/capacidad/perfiles.test.ts).
 Evidencia: [20261217T133202Z-I1-observacion/informe.md](specs/002-optimizacion-recursos/evidencias/I1/20261217T133202Z-I1-observacion/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T004.

**[T007](specs/002-optimizacion-recursos/tasks.md#L78) · Marcada.** El oráculo exige comparar efectos, orden y desenlace con observación activada y desactivada. Una traza presente por sí sola aporta cobertura limitada.
 Código o prueba localizada: [observabilidad.rs](backend/tests/observabilidad.rs).
 Evidencia: [20261217T133202Z-I1-observacion/informe.md](specs/002-optimizacion-recursos/evidencias/I1/20261217T133202Z-I1-observacion/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T004.

**[T008](specs/002-optimizacion-recursos/tasks.md#L79) · Marcada.** La detección requiere lista y detalle válidos con reloj común. El primer positivo puede carecer de negativo previo y debe quedar identificado.
 Código o prueba localizada: [visibilidad.test.ts](pruebas/capacidad/visibilidad.test.ts).
 Evidencia: [20261217T133202Z-I1-observacion/informe.md](specs/002-optimizacion-recursos/evidencias/I1/20261217T133202Z-I1-observacion/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T004.

**[T009](specs/002-optimizacion-recursos/tasks.md#L80) · Marcada.** Separar instrumentación A de cambios en lógica B. Verificar equivalencia semántica y cuantificar el coste del observador en medición física.
 Evidencia: [20261217T133202Z-I1-observacion/informe.md](specs/002-optimizacion-recursos/evidencias/I1/20261217T133202Z-I1-observacion/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T006, T007, T008.

**[T010](specs/002-optimizacion-recursos/tasks.md#L84) · Marcada.** El código de sondeo debe mantener calendario fijo y registrar sesión inválida, fallo de servidor y detección tardía como casos distintos.
 Código o prueba localizada: [comparar.ts](pruebas/capacidad/comparar.ts).
 Evidencia: [20261217T134500Z-I1-T010/informe.md](specs/002-optimizacion-recursos/evidencias/I1/20261217T134500Z-I1-T010/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T009.

**[T011](specs/002-optimizacion-recursos/tasks.md#L85) · Marcada.** Los cgroups se miden simultáneamente y de forma disjunta. Sumar picos individuales produciría una estimación sesgada de la RAM conjunta.
 Código o prueba localizada: [recursos.ts](pruebas/capacidad/recursos.ts).
 Evidencia: [20261217T140000Z-I1-T011/informe.md](specs/002-optimizacion-recursos/evidencias/I1/20261217T140000Z-I1-T011/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T010.

**[T012](specs/002-optimizacion-recursos/tasks.md#L86) · Marcada, trazabilidad directa incompleta.** Separar oferta lógica y tráfico físico evita que una recuperación incremente turnos útiles. Falta fila exacta propia en el CSV revisado.
 Código o prueba localizada: [perfiles.ts](pruebas/capacidad/perfiles.ts).
 Sin enlace de evidencia directo en la línea de tarea ni fila de matriz con el ID. Consultar el expediente del incremento y enlazarlo antes del dictamen de cobertura.
 Predecesoras de la fila: T011.

**[T013](specs/002-optimizacion-recursos/tasks.md#L87) · Marcada, trazabilidad directa incompleta.** El manifiesto y la restauración estructuran experimentos repetibles. Falta fila exacta en matriz para un ejecutor del que dependen varias series.
 Código o prueba localizada: [comparar.ts](pruebas/capacidad/comparar.ts), [perfiles.ts](pruebas/capacidad/perfiles.ts).
 Sin enlace de evidencia directo en la línea de tarea ni fila de matriz con el ID. Consultar el expediente del incremento y enlazarlo antes del dictamen de cobertura.
 Predecesoras de la fila: T012.

**[T014](specs/002-optimizacion-recursos/tasks.md#L88) · Marcada, trazabilidad directa incompleta.** La paridad controlada es reutilizable con revisión explícita. El coste físico de observación debe acreditarse sobre los brazos definitivos.
 Sin enlace de evidencia directo en la línea de tarea ni fila de matriz con el ID. Consultar el expediente del incremento y enlazarlo antes del dictamen de cobertura.
 Predecesoras de la fila: T013.

**[T015](specs/002-optimizacion-recursos/tasks.md#L89) · Marcada, trazabilidad directa incompleta.** La puerta técnica I1 reúne la referencia y el protocolo. Conviene indexar la decisión y las excepciones de forma explícita por tarea.
 Sin enlace de evidencia directo en la línea de tarea ni fila de matriz con el ID. Consultar el expediente del incremento y enlazarlo antes del dictamen de cobertura.
 Predecesoras de la fila: T014.


### I2 · Continuidad e instrumentos del estudiante

**[T016](specs/002-optimizacion-recursos/tasks.md#L95) · Marcada.** El recorrido previo es una caracterización de riesgos heredados. El cierre requiere conservar el resultado anterior y los oráculos de competencia.
 Evidencia: [referencia-T016/informe.md](specs/002-optimizacion-recursos/evidencias/I2/referencia-T016/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T015.

**[T017](specs/002-optimizacion-recursos/tasks.md#L96) · Marcada.** El control de acceso debe cubrir estado de sesión, titular, rol y asignación. Una denegación sin acceder a la clínica reduce exposición.
 Código o prueba localizada: [autorizacion.rs](backend/tests/autorizacion.rs), [acceso.rs](backend/tests/acceso.rs).
 Evidencia: [20261217T145827Z-I2-T017-T020/informe.md](specs/002-optimizacion-recursos/evidencias/I2/20261217T145827Z-I2-T017-T020/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T016.

**[T018](specs/002-optimizacion-recursos/tasks.md#L97) · Marcada.** Dos claves competidoras y un mismo envío repetido someten a prueba invariantes diferentes. Contar cálculos además de filas persistidas.
 Código o prueba localizada: [turnos_reenvio.rs](backend/tests/turnos_reenvio.rs), [entregas.rs](backend/tests/entregas.rs).
 Evidencia: [20261217T145827Z-I2-T017-T020/informe.md](specs/002-optimizacion-recursos/evidencias/I2/20261217T145827Z-I2-T017-T020/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T016.

**[T019](specs/002-optimizacion-recursos/tasks.md#L98) · Marcada.** La UI debe recuperar tras perder un acuse y detenerse al cambiar vista. Una prueba estática no acredita el comportamiento de dos pestañas.
 Código o prueba localizada: [flujo_pendiente.test.mjs](frontend/tests/flujo_pendiente.test.mjs).
 Evidencia: [20261217T145827Z-I2-T017-T020/informe.md](specs/002-optimizacion-recursos/evidencias/I2/20261217T145827Z-I2-T017-T020/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T016.

**[T020](specs/002-optimizacion-recursos/tasks.md#L99) · Marcada.** Ensayar la vuelta segura sobre copia con escrituras distingue una reversión válida de un descenso de versión que debe bloquearse.
 Código o prueba localizada: [restauracion.rs](backend/tests/restauracion.rs).
 Evidencia: [20261217T145827Z-I2-T017-T020/informe.md](specs/002-optimizacion-recursos/evidencias/I2/20261217T145827Z-I2-T017-T020/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T016.

**[T021](specs/002-optimizacion-recursos/tasks.md#L100) · Marcada.** La migración de ejecuciones hace durable la exclusión. Validar índices parciales y vinculación con la reserva en el esquema posterior.
 Código o prueba localizada: [0018_ejecuciones.sql](backend/migrations/0018_ejecuciones.sql), [sqlite.rs](backend/src/sqlite.rs), [estado.rs](backend/src/app/estado.rs).
 Evidencia: [20261217T150456Z-I2-T021-T024/informe.md](specs/002-optimizacion-recursos/evidencias/I2/20261217T150456Z-I2-T021-T024/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T017, T018, T019, T020.

**[T022](specs/002-optimizacion-recursos/tasks.md#L101) · Marcada.** La autenticación común aporta un punto consistente de verificación. La autorización de cada dato sigue dependiendo de su ámbito y asignación.
 Código o prueba localizada: [sesiones.rs](backend/src/modules/acceso/sesiones.rs), [actividades.rs](backend/src/modules/acceso/actividades.rs), [autorizacion.rs](backend/src/shared/autorizacion.rs).
 Evidencia: [20261217T150456Z-I2-T021-T024/informe.md](specs/002-optimizacion-recursos/evidencias/I2/20261217T150456Z-I2-T021-T024/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T021.

**[T023](specs/002-optimizacion-recursos/tasks.md#L102) · Marcada.** La huella se comprueba antes de tratar la solicitud como una nueva escritura. El reenvío debe recuperar el acuse aun con revisión posterior.
 Código o prueba localizada: [operaciones.rs](backend/src/shared/operaciones.rs), [intento.rs](backend/src/modules/intentos/intento.rs).
 Evidencia: [20261217T150456Z-I2-T021-T024/informe.md](specs/002-optimizacion-recursos/evidencias/I2/20261217T150456Z-I2-T021-T024/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T022.

**[T024](specs/002-optimizacion-recursos/tasks.md#L103) · Marcada.** La toma temporal evita repetir cálculos. Renovación tardía y pérdida de SQLite deben conservar la barrera si el envío es incierto.
 Código o prueba localizada: [operaciones.rs](backend/src/shared/operaciones.rs), [turnos.rs](backend/src/modules/entrevista/turnos.rs).
 Evidencia: [20261217T150456Z-I2-T021-T024/informe.md](specs/002-optimizacion-recursos/evidencias/I2/20261217T150456Z-I2-T021-T024/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T023.

**[T025](specs/002-optimizacion-recursos/tasks.md#L104) · Marcada.** Comparar la revisión al confirmar cierra el intervalo entre proyección y commit. La traza se guarda con la respuesta y sus referencias.
 Código o prueba localizada: [turnos.rs](backend/src/modules/entrevista/turnos.rs), [traza.rs](backend/src/modules/entrevista/traza.rs).
 Evidencia: [20261217T151456Z-I2-T025-T027/informe.md](specs/002-optimizacion-recursos/evidencias/I2/20261217T151456Z-I2-T025-T027/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T024.

**[T026](specs/002-optimizacion-recursos/tasks.md#L105) · Marcada.** La instantánea por intento congela el material entregado, incluso parcial. La evaluación debe usar esa versión aunque el docente rectifique después.
 Código o prueba localizada: [entregas.rs](backend/src/modules/evaluacion/entregas.rs), [entrega.ts](frontend/src/modules/razonamiento/entrega.ts).
 Evidencia: [20261217T151456Z-I2-T025-T027/informe.md](specs/002-optimizacion-recursos/evidencias/I2/20261217T151456Z-I2-T025-T027/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T025.

**[T027](specs/002-optimizacion-recursos/tasks.md#L106) · Marcada.** La consulta paginada del titular permite conciliar sin reenviar. Verificar el vínculo exacto del ID opaco a la operación propia.
 Código o prueba localizada: [vista.rs](backend/src/modules/intentos/vista.rs), [router.rs](backend/src/app/router.rs).
 Evidencia: [20261217T151456Z-I2-T025-T027/informe.md](specs/002-optimizacion-recursos/evidencias/I2/20261217T151456Z-I2-T025-T027/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T026.

**[T028](specs/002-optimizacion-recursos/tasks.md#L107) · Marcada.** La identidad de una acción pertenece al envío lógico. Los cambios de sesión y de vista necesitan abandonar el estado local que ya no corresponde.
 Código o prueba localizada: [api.ts](frontend/src/app/api.ts), [semana5.ts](frontend/src/app/semana5.ts), [seleccion.ts](frontend/src/modules/intentos/seleccion.ts).
 Evidencia: [20261217T152220Z-I2-T028-T030/informe.md](specs/002-optimizacion-recursos/evidencias/I2/20261217T152220Z-I2-T028-T030/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T027.

**[T029](specs/002-optimizacion-recursos/tasks.md#L108) · Marcada.** La recuperación por GET preserva la unicidad a través de un corte. Una repetición voluntaria posterior tiene clave y revisión nuevas.
 Código o prueba localizada: [chat.ts](frontend/src/modules/entrevista/chat.ts), [sugerencias.ts](frontend/src/modules/entrevista/sugerencias.ts).
 Evidencia: [20261217T152220Z-I2-T028-T030/informe.md](specs/002-optimizacion-recursos/evidencias/I2/20261217T152220Z-I2-T028-T030/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T028.

**[T030](specs/002-optimizacion-recursos/tasks.md#L109) · Marcada.** La regresión por carrera necesita conteos de efectos y de llamadas. Las capturas son complementarias a la base y al doble.
 Evidencia: [20261217T152220Z-I2-T028-T030/informe.md](specs/002-optimizacion-recursos/evidencias/I2/20261217T152220Z-I2-T028-T030/informe.md). Filas de matriz por ID: 2.
 Predecesoras de la fila: T029.

**[T031](specs/002-optimizacion-recursos/tasks.md#L115) · Marcada.** El oráculo diferencia cancelación, persistencia y consulta de ECG. Probar que concurrencia con otra acción no duplica instrumentos ni vínculos.
 Código o prueba localizada: [valoracion.rs](backend/tests/valoracion.rs), [intentos.rs](backend/tests/intentos.rs).
 Evidencia: [20261217T153058Z-I2-T031-T033/informe.md](specs/002-optimizacion-recursos/evidencias/I2/20261217T153058Z-I2-T031-T033/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T030.

**[T032](specs/002-optimizacion-recursos/tasks.md#L116) · Marcada.** Las encuestas pre y post tienen momentos distintos. El resultado no debe cambiar al omitir una encuesta; la publicación depende de su cierre.
 Código o prueba localizada: [encuestas.rs](backend/tests/encuestas.rs), [visibilidad.rs](backend/tests/visibilidad.rs).
 Evidencia: [20261217T153058Z-I2-T031-T033/informe.md](specs/002-optimizacion-recursos/evidencias/I2/20261217T153058Z-I2-T031-T033/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T030.

**[T033](specs/002-optimizacion-recursos/tasks.md#L117) · Marcada.** El viewport y factor fijados permiten reproducir paridad del brazalete. Verificar secuencia, foco y cancelación en el navegador correspondiente.
 Código o prueba localizada: [paridad_semana5.test.ts](frontend/tests/paridad_semana5.test.ts), [verificar-brazalete.mjs](frontend/scripts/verificar-brazalete.mjs).
 Evidencia: [20261217T153058Z-I2-T031-T033/informe.md](specs/002-optimizacion-recursos/evidencias/I2/20261217T153058Z-I2-T031-T033/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T030.

**[T034](specs/002-optimizacion-recursos/tasks.md#L118) · Marcada.** Medición y ficha comparten revisión, pero cada acuse tiene su efecto propio. Revisar coherencia al reabrir y repetir tras pérdida de respuesta.
 Código o prueba localizada: [mediciones.rs](backend/src/modules/valoracion/mediciones.rs), [ficha.rs](backend/src/modules/valoracion/ficha.rs), [hallazgos.rs](backend/src/modules/valoracion/hallazgos.rs).
 Evidencia: [20261217T153710Z-I2-T034-T036/informe.md](specs/002-optimizacion-recursos/evidencias/I2/20261217T153710Z-I2-T034-T036/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T031, T032, T033.

**[T035](specs/002-optimizacion-recursos/tasks.md#L119) · Marcada.** Las hipótesis y evidencias deben apuntar a registros del intento. La persistencia de un apunte no acredita por sí misma el contraste clínico.
 Código o prueba localizada: [escritura.rs](backend/src/modules/razonamiento/escritura.rs), [hipotesis.rs](backend/src/modules/razonamiento/hipotesis.rs), [evidencias.rs](backend/src/modules/razonamiento/evidencias.rs).
 Evidencia: [20261217T153710Z-I2-T034-T036/informe.md](specs/002-optimizacion-recursos/evidencias/I2/20261217T153710Z-I2-T034-T036/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T034.

**[T036](specs/002-optimizacion-recursos/tasks.md#L120) · Marcada.** Reusar exclusión evita caminos inconsistentes entre escritura clínica y encuesta. Verificar también los estados de omisión y la autorización al restaurar.
 Código o prueba localizada: [respuestas.rs](backend/src/modules/encuestas/respuestas.rs), [formas.rs](backend/src/modules/encuestas/formas.rs), [informe.rs](backend/src/modules/encuestas/informe.rs).
 Evidencia: [20261217T153710Z-I2-T034-T036/informe.md](specs/002-optimizacion-recursos/evidencias/I2/20261217T153710Z-I2-T034-T036/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T035.

**[T037](specs/002-optimizacion-recursos/tasks.md#L121) · Marcada.** Conservar separado el navegador A0 con su invocación histórica y el recorrido adaptado B. Un mismo gesto puede activar rutas diferentes.
 Código o prueba localizada: [ecg.ts](frontend/src/modules/examenes/ecg.ts), [presion.ts](frontend/src/modules/valoracion/presion.ts), [verificar-recorrido-modulo01.mjs](frontend/scripts/verificar-recorrido-modulo01.mjs).
 Evidencia: [20261217T154228Z-I2-T037/informe.md](specs/002-optimizacion-recursos/evidencias/I2/20261217T154228Z-I2-T037/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T036.

**[T038](specs/002-optimizacion-recursos/tasks.md#L122) · Marcada.** Las observaciones de forma e instrumentos se comparan con resultados esperados, incluidas secuencias opuestas. Mantener el denominador por escenario.
 Evidencia: [20261217T154430Z-I2-T038-T039/informe.md](specs/002-optimizacion-recursos/evidencias/I2/20261217T154430Z-I2-T038-T039/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T037.

**[T039](specs/002-optimizacion-recursos/tasks.md#L123) · Marcada.** La puerta I2 se apoya en la paridad funcional y la recuperación, mientras las mediciones físicas siguen con sus propias condiciones.
 Evidencia: [20261217T154430Z-I2-T038-T039/informe.md](specs/002-optimizacion-recursos/evidencias/I2/20261217T154430Z-I2-T038-T039/informe.md). Filas de matriz por ID: 3.
 Predecesoras de la fila: T038.


### I3 · Contexto, presupuesto y persistencia

**[T040](specs/002-optimizacion-recursos/tasks.md#L131) · Marcada.** La referencia de contexto necesita unidad y atribución por propietario. Bytes vivos, bytes copiados y RSS representan magnitudes diferentes.
 Evidencia: [referencia-T040/informe.md](specs/002-optimizacion-recursos/evidencias/I3/referencia-T040/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T039.

**[T041](specs/002-optimizacion-recursos/tasks.md#L132) · Marcada.** Diálogos largos permiten probar la recuperación de referencias lejanas. Incluir negaciones y extremos temporales sometidos a oráculos independientes.
 Código o prueba localizada: [contexto.rs](backend/tests/contexto.rs), [hechos_lr.rs](backend/tests/hechos_lr.rs).
 Evidencia: [referencia-T040/informe.md](specs/002-optimizacion-recursos/evidencias/I3/referencia-T040/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T040.

**[T042](specs/002-optimizacion-recursos/tasks.md#L133) · Marcada.** Cubrir caracteres multibyte y el marco de roles verifica un presupuesto distinto del tamaño de JSON. Mantener ambas clases y sus reservas.
 Código o prueba localizada: [presupuesto.rs](backend/tests/presupuesto.rs).
 Evidencia: [fronteras-T042/informe.md](specs/002-optimizacion-recursos/evidencias/I3/fronteras-T042/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T040.

**[T043](specs/002-optimizacion-recursos/tasks.md#L134) · Marcada.** Los límites IPC se aplican incluyendo LF y a ambos sentidos. Los casos exacto y un byte por encima deben tener desenlaces distintos.
 Código o prueba localizada: [mensajes.rs](backend/tests/mensajes.rs).
 Evidencia: [encuadre-T043/informe.md](specs/002-optimizacion-recursos/evidencias/I3/encuadre-T043/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T040.

**[T044](specs/002-optimizacion-recursos/tasks.md#L135) · Marcada.** La migración no debe fabricar procedencia para históricos. Una referencia ausente debe seguir ausente si el vínculo no es inequívoco.
 Código o prueba localizada: [preparacion.rs](backend/tests/preparacion.rs), [fuentes.rs](backend/tests/fuentes.rs).
 Evidencia: [sqlite-T044-T047/informe.md](specs/002-optimizacion-recursos/evidencias/I3/sqlite-T044-T047/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T040.

**[T045](specs/002-optimizacion-recursos/tasks.md#L136) · Marcada.** El vínculo de referencia requiere que el turno anterior sea propio y previo. Comprobar también la asociación inmutable a la versión activa.
 Código o prueba localizada: [0019_contexto.sql](backend/migrations/0019_contexto.sql), [sqlite.rs](backend/src/sqlite.rs).
 Evidencia: [sqlite-T044-T047/informe.md](specs/002-optimizacion-recursos/evidencias/I3/sqlite-T044-T047/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T041, T042, T043, T044.

**[T046](specs/002-optimizacion-recursos/tasks.md#L137) · Marcada.** Ubicar el semáforo antes de spawn_blocking evita acumular trabajo en el ejecutor. Retenerlo hasta finalizar protege aun si el cliente se desconecta.
 Código o prueba localizada: [estado.rs](backend/src/app/estado.rs), [sesiones.rs](backend/src/modules/acceso/sesiones.rs).
 Evidencia: [sqlite-T044-T047/informe.md](specs/002-optimizacion-recursos/evidencias/I3/sqlite-T044-T047/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T045.

**[T047](specs/002-optimizacion-recursos/tasks.md#L138) · Marcada.** El pasaje original y sus huellas respaldan el material que llega al modelo. Cotejar fuente y revisión en vez de validar solamente por texto.
 Código o prueba localizada: [importacion.rs](backend/src/modules/escenarios/importacion.rs), [hechos.rs](backend/src/modules/entrevista/hechos.rs), [vista.rs](backend/src/modules/intentos/vista.rs).
 Evidencia: [sqlite-T044-T047/informe.md](specs/002-optimizacion-recursos/evidencias/I3/sqlite-T044-T047/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T046.

**[T048](specs/002-optimizacion-recursos/tasks.md#L139) · Marcada.** Solo después de conceder permiso se construye el contexto final en la ruta de producción. Una proyección de prueba queda sin acceso al motor.
 Código o prueba localizada: [contexto.rs](backend/src/shared/contexto.rs), [turnos.rs](backend/src/modules/entrevista/turnos.rs).
 Evidencia: [proyeccion-T048/informe.md](specs/002-optimizacion-recursos/evidencias/I3/proyeccion-T048/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T047.

**[T049](specs/002-optimizacion-recursos/tasks.md#L143) · Marcada.** El GGUF contractual valida plantilla y alfabeto BPE de 256 bytes. Falta aplicar el presupuesto a un vector real autorizado.
 Código o prueba localizada: [presupuesto.rs](backend/src/shared/presupuesto.rs), [mod.rs](backend/src/shared/mod.rs).
 Evidencia: [20261219T012710Z-I3-reconciliacion/informe.md](specs/002-optimizacion-recursos/evidencias/I3/20261219T012710Z-I3-reconciliacion/informe.md), [20261227-T049-tokenizer-e1a233bd/README.md](specs/002-optimizacion-recursos/evidencias/I9/20261227-T049-tokenizer-e1a233bd/README.md). Filas de matriz por ID: 4.
 Predecesoras de la fila: T048.

**[T050](specs/002-optimizacion-recursos/tasks.md#L144) · Marcada.** El encuadre limita el coste del intercambio aunque el texto quepa en tokens. Verificar ambos sentidos antes de decodificar marcos excesivos.
 Código o prueba localizada: [supervisor.rs](backend/src/agentes/supervisor.rs), [mensajes.rs](backend/src/agentes/mensajes.rs), [ollama.rs](backend/src/modules/entrevista/ollama.rs).
 Evidencia: [transporte-T050/informe.md](specs/002-optimizacion-recursos/evidencias/I3/transporte-T050/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T049.

**[T051](specs/002-optimizacion-recursos/tasks.md#L145) · Marcada.** El contraste preliminar conserva ausencias al observar prefijos reutilizados. Aún falta recuento completo ligado al renderizado efectivo del vector.
 Código o prueba localizada: [ollama.rs](backend/src/modules/entrevista/ollama.rs), [presupuesto.rs](backend/src/shared/presupuesto.rs).
 Evidencia: [contraste-T049-T051/informe.md](specs/002-optimizacion-recursos/evidencias/I3/contraste-T049-T051/informe.md), [20261227-T049-tokenizer-e1a233bd/README.md](specs/002-optimizacion-recursos/evidencias/I9/20261227-T049-tokenizer-e1a233bd/README.md). Filas de matriz por ID: 2.
 Predecesoras de la fila: T050.

**[T052](specs/002-optimizacion-recursos/tasks.md#L146) · Marcada.** La serie funcional local prueba antecedentes y proyección en SQLite temporal. Diferir afirmaciones de residencia del modelo para la serie física.
 Evidencia: [20261219T012710Z-I3-reconciliacion/informe.md](specs/002-optimizacion-recursos/evidencias/I3/20261219T012710Z-I3-reconciliacion/informe.md), [20261219T013000Z-I3-T052-T055/informe.md](specs/002-optimizacion-recursos/evidencias/I3/20261219T013000Z-I3-T052-T055/informe.md). Filas de matriz por ID: 3.
 Predecesoras de la fila: T051.

**[T053](specs/002-optimizacion-recursos/tasks.md#L147) · Marcada.** Los residuales tienen sentido al igualar las condiciones de carga y reposo. La temperatura y la residencia deben quedar registradas por ventana.
 Evidencia: [residencia-T052-T054/informe.md](specs/002-optimizacion-recursos/evidencias/I3/residencia-T052-T054/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T052.

**[T054](specs/002-optimizacion-recursos/tasks.md#L148) · Marcada.** La corrección debe corresponder al propietario del búfer o dato retenido. Repetir el caso observado y una regresión del consumidor vecino.
 Código o prueba localizada: [turnos.rs](backend/src/modules/entrevista/turnos.rs), [supervisor.rs](backend/src/agentes/supervisor.rs), [estado.rs](backend/src/app/estado.rs).
 Evidencia: [residencia-T052-T054/informe.md](specs/002-optimizacion-recursos/evidencias/I3/residencia-T052-T054/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T053.

**[T055](specs/002-optimizacion-recursos/tasks.md#L149) · Marcada.** I3 habilita el trabajo con doble y conserva límites reales abiertos. La migración estable y el presupuesto simulado son garantías distintas.
 Evidencia: [puerta-T055/informe.md](specs/002-optimizacion-recursos/evidencias/I3/puerta-T055/informe.md), [20261219T013000Z-I3-T052-T055/informe.md](specs/002-optimizacion-recursos/evidencias/I3/20261219T013000Z-I3-T052-T055/informe.md). Filas de matriz por ID: 4.
 Predecesoras de la fila: T054.


### I4 · Catálogo clínico y revisión ciega

**[T056](specs/002-optimizacion-recursos/tasks.md#L153) · Marcada.** El literal M01 y una paráfrasis M02 requieren material común y respuesta de referencia. La comparación focal preserva reserva y revisiones.
 Evidencia: [20261219-variantes-legado/informe.md](specs/002-optimizacion-recursos/evidencias/I4/20261219-variantes-legado/informe.md), [20261219-literal-doble/informe.md](specs/002-optimizacion-recursos/evidencias/I4/20261219-literal-doble/informe.md). Filas de matriz por ID: 2.
 Predecesoras de la fila: T055.

**[T057](specs/002-optimizacion-recursos/tasks.md#L154) · Marcada.** Probar ambigüedad, error y sugerencia editada preserva la abstención. Los contrastes negativos deben ejercer cambios de voz y polaridad.
 Código o prueba localizada: [intenciones.rs](backend/tests/intenciones.rs).
 Evidencia: [revision-T057-T063/informe.md](specs/002-optimizacion-recursos/evidencias/I4/revision-T057-T063/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T056.

**[T058](specs/002-optimizacion-recursos/tasks.md#L155) · Marcada.** Cada actor necesita oráculo propio para pertinencia y omisión. Un caso favorable del actor LR no respalda por extensión Nannu o Dan.
 Código o prueba localizada: [agente_lr.rs](backend/tests/agente_lr.rs), [agente_nannu.rs](backend/tests/agente_nannu.rs), [agente_dan_sparks.rs](backend/tests/agente_dan_sparks.rs).
 Evidencia: [catalogo-T057-T064/informe.md](specs/002-optimizacion-recursos/evidencias/I4/catalogo-T057-T064/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T056.

**[T059](specs/002-optimizacion-recursos/tasks.md#L156) · Marcada.** Los inventarios simulados verifican conteo y duplicados. Cumplir la frontera sintética de 50 no constituye un corpus clínico utilizable.
 Código o prueba localizada: [catalogo.rs](backend/tests/catalogo.rs).
 Evidencia: [catalogo-T057-T064/informe.md](specs/002-optimizacion-recursos/evidencias/I4/catalogo-T057-T064/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T056.

**[T060](specs/002-optimizacion-recursos/tasks.md#L157) · Marcada.** Las decisiones clínicas deben proceder de pasajes y atribuciones verificables. El inventario preliminar no autoriza reglas nuevas automáticamente.
 Código o prueba localizada: [intenciones.json](backend/src/modules/entrevista/catalogo/intenciones.json), [hechos.rs](backend/src/modules/entrevista/hechos.rs).
 Evidencia: [revision-T057-T063/informe.md](specs/002-optimizacion-recursos/evidencias/I4/revision-T057-T063/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T057, T058, T059.

**[T061](specs/002-optimizacion-recursos/tasks.md#L158) · Marcada.** Validar la asociación del catálogo al alta y el mantenimiento de la versión previa. No trasladar reglas recién activadas a intentos abiertos.
 Código o prueba localizada: [hechos.rs](backend/src/modules/entrevista/hechos.rs), [intento.rs](backend/src/modules/intentos/intento.rs), [Dockerfile](backend/Dockerfile).
 Evidencia: [catalogo-T057-T064/informe.md](specs/002-optimizacion-recursos/evidencias/I4/catalogo-T057-T064/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T060.

**[T062](specs/002-optimizacion-recursos/tasks.md#L159) · Marcada.** El registro de revisión permite auditar decisión, familia y motivo. Mantenerlo fuera de la distribución pública y versionarlo con el artefacto.
 Código o prueba localizada: [revisiones.json](backend/src/modules/entrevista/catalogo/revisiones.json), [hechos.rs](backend/src/modules/entrevista/hechos.rs).
 Evidencia: [revision-T057-T063/informe.md](specs/002-optimizacion-recursos/evidencias/I4/revision-T057-T063/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T061.

**[T063](specs/002-optimizacion-recursos/tasks.md#L160) · Marcada.** El léxico y las exclusiones permiten una selección determinista y conservadora. Reevaluar consistencia de precedencias al añadir variantes nuevas.
 Código o prueba localizada: [intenciones.rs](backend/src/modules/entrevista/intenciones.rs), [mod.rs](backend/src/modules/entrevista/mod.rs).
 Evidencia: [revision-T057-T063/informe.md](specs/002-optimizacion-recursos/evidencias/I4/revision-T057-T063/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T062.

**[T064](specs/002-optimizacion-recursos/tasks.md#L161) · Marcada.** Las operaciones no conversacionales siguen sus propias rutas. Para entrevistas, diferenciar hecho directo, aclaración y llamada contextualmente justificada.
 Código o prueba localizada: [router.rs](backend/src/app/router.rs), [turnos.rs](backend/src/modules/entrevista/turnos.rs), [ficha_aprobada.rs](backend/src/shared/ficha_aprobada.rs).
 Evidencia: [catalogo-T057-T064/informe.md](specs/002-optimizacion-recursos/evidencias/I4/catalogo-T057-T064/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T063.

**[T065](specs/002-optimizacion-recursos/tasks.md#L162) · Marcada.** Trazar simultáneamente intención, hecho, voz y fuente permite auditar una recuperación. El texto devuelto solo ofrece evidencia parcial de pertinencia.
 Código o prueba localizada: [intenciones.rs](backend/src/modules/entrevista/intenciones.rs), [traza.rs](backend/src/modules/entrevista/traza.rs), [turnos.rs](backend/src/modules/entrevista/turnos.rs).
 Evidencia: [20261219-revalidacion-funcional/informe.md](specs/002-optimizacion-recursos/evidencias/I4/20261219-revalidacion-funcional/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T064.

**[T066](specs/002-optimizacion-recursos/tasks.md#L163) · Marcada.** Mantener decisión clínica en el actor correspondiente y compartir solo invariantes verificadas. Unificar reglas divergentes puede cambiar el significado clínico.
 Código o prueba localizada: [entrevista.rs](backend/src/agentes/lr/entrevista.rs), [entrevista.rs](backend/src/agentes/nannu/entrevista.rs), [entrevista.rs](backend/src/agentes/dan_sparks/entrevista.rs).
 Evidencia: [20261219-revalidacion-funcional/informe.md](specs/002-optimizacion-recursos/evidencias/I4/20261219-revalidacion-funcional/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T065.

**[T067](specs/002-optimizacion-recursos/tasks.md#L164) · Marcada.** Un candidato debe conservar rutas observables bajo indisponibilidad. Verificar estado y ausencia de envío en vez de aceptar solamente un código HTTP.
 Código o prueba localizada: [turnos_reenvio.rs](backend/tests/turnos_reenvio.rs), [autorizacion.rs](backend/tests/autorizacion.rs), [entrevista_http.rs](backend/tests/entrevista_http.rs).
 Evidencia: [20261219-revalidacion-funcional/informe.md](specs/002-optimizacion-recursos/evidencias/I4/20261219-revalidacion-funcional/informe.md), [20261219-literal-doble/informe.md](specs/002-optimizacion-recursos/evidencias/I4/20261219-literal-doble/informe.md). Filas de matriz por ID: 3.
 Predecesoras de la fila: T066.

**[T068](specs/002-optimizacion-recursos/tasks.md#L165) · Marcada.** La herramienta confirma custodia de revisión ciega. Revisar por separado riqueza de familias, límites del dictamen y custodia de los originales.
 Evidencia: [20261219-validacion-fuera-de-c/informe.md](specs/002-optimizacion-recursos/evidencias/I4/20261219-validacion-fuera-de-c/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T067.

**[T069](specs/002-optimizacion-recursos/tasks.md#L166) · Marcada.** La aprobación del subconjunto permite ensayos limitados. Cuatro objetivos comparables están muy por debajo de la muestra independiente global.
 Evidencia: [20261219-validacion-fuera-de-c/informe.md](specs/002-optimizacion-recursos/evidencias/I4/20261219-validacion-fuera-de-c/informe.md). Filas de matriz por ID: 2.
 Predecesoras de la fila: T068.


### I5 · Planificación, permisos e IPC

**[T070](specs/002-optimizacion-recursos/tasks.md#L172) · Marcada.** El doble controlado permite observar competencia entre canales. Su duración está programada y no estima el coste de Qwen.
 Evidencia: [20261219-t070-planificador-doble/informe.md](specs/002-optimizacion-recursos/evidencias/I5/20261219-t070-planificador-doble/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T069.

**[T071](specs/002-optimizacion-recursos/tasks.md#L173) · Marcada.** Cruzar orden de llegada con orden de resolución SQL verifica FIFO entre elegibles. El reloj controlado permite aislar comportamiento de tiempos del host.
 Código o prueba localizada: [planificacion.rs](backend/tests/planificacion.rs).
 Evidencia: [20261218-avance-seguro/informe.md](specs/002-optimizacion-recursos/evidencias/I5/20261218-avance-seguro/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T070.

**[T072](specs/002-optimizacion-recursos/tasks.md#L174) · Marcada.** La autorización se consume por ejecución y canal. Registrar que un rechazo anterior a envío provoca cero llamadas al motor.
 Código o prueba localizada: [trabajadores.rs](backend/tests/trabajadores.rs), [mensajes.rs](backend/tests/mensajes.rs).
 Evidencia: [20261219-07630839-T071-T074/informe.md](specs/002-optimizacion-recursos/evidencias/I5/20261219-07630839-T071-T074/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T070.

**[T073](specs/002-optimizacion-recursos/tasks.md#L175) · Marcada.** La protección tiene precedencia sobre cupo agotado. El escenario conjunto es más informativo que probar ambos errores por separado.
 Código o prueba localizada: [entrevista_indisponible.rs](backend/tests/entrevista_indisponible.rs), [router.rs](backend/tests/router.rs).
 Evidencia: [20261219-07630839-T071-T074/informe.md](specs/002-optimizacion-recursos/evidencias/I5/20261219-07630839-T071-T074/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T070.

**[T074](specs/002-optimizacion-recursos/tasks.md#L176) · Marcada.** Distinguir pérdida de vigencia lógica y fin efectivo evita duplicar un envío tras fallo. La secuencia de reinicio debe conservar la evidencia durable.
 Código o prueba localizada: [recuperacion_e22.rs](backend/tests/recuperacion_e22.rs).
 Evidencia: [barrera-y-canales/informe.md](specs/002-optimizacion-recursos/evidencias/I5/barrera-y-canales/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T070.

**[T075](specs/002-optimizacion-recursos/tasks.md#L177) · Marcada.** Época y secuencia se fijan antes de consultas asíncronas. Cotejar que el reloj retrospectivo no se use como sustituto de un orden conocido.
 Código o prueba localizada: [router.rs](backend/src/app/router.rs), [estado.rs](backend/src/app/estado.rs).
 Evidencia: [barrera-y-canales/informe.md](specs/002-optimizacion-recursos/evidencias/I5/barrera-y-canales/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T071, T072, T073, T074.

**[T076](specs/002-optimizacion-recursos/tasks.md#L178) · Marcada.** La carga pendiente agregada está limitada y cada actor conserva su orden. La toma por intento y el permiso global son recursos distintos.
 Código o prueba localizada: [planificacion.rs](backend/src/app/planificacion.rs), [mod.rs](backend/src/app/mod.rs).
 Evidencia: [20261219-3a48c5d8-T076/informe.md](specs/002-optimizacion-recursos/evidencias/I5/20261219-3a48c5d8-T076/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T075.

**[T077](specs/002-optimizacion-recursos/tasks.md#L179) · Marcada.** La elección depende de cotas vigentes y holgura. El código debe demostrar que el tráfico ordinario queda bloqueado sin calibración.
 Código o prueba localizada: [planificacion.rs](backend/src/app/planificacion.rs).
 Evidencia: [20261219-1d3b1fde-T077/informe.md](specs/002-optimizacion-recursos/evidencias/I5/20261219-1d3b1fde-T077/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T076.

**[T078](specs/002-optimizacion-recursos/tasks.md#L180) · Marcada.** El orden histórico estimado sirve para desempate y recuperación. Etiquetarlo evita descontar indebidamente latencia de visibilidad.
 Código o prueba localizada: [trabajos.rs](backend/src/modules/evaluacion/trabajos.rs), [planificacion.rs](backend/src/app/planificacion.rs).
 Evidencia: [20261219-T078/informe.md](specs/002-optimizacion-recursos/evidencias/I5/20261219-T078/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T077.

**[T079](specs/002-optimizacion-recursos/tasks.md#L181) · Marcada.** El coordinador asigna y despierta con notificación o temporizador. Revisar que la periferia no esconda una cola adicional.
 Código o prueba localizada: [estado.rs](backend/src/app/estado.rs), [planificacion.rs](backend/src/app/planificacion.rs).
 Evidencia: [20261219-T079/informe.md](specs/002-optimizacion-recursos/evidencias/I5/20261219-T079/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T078.

**[T080](specs/002-optimizacion-recursos/tasks.md#L182) · Marcada.** La secuencia permiso, revalidación, proyección y barrera protege coherencia. Entrevista y Evaluador tienen formas de toma propias.
 Código o prueba localizada: [turnos.rs](backend/src/modules/entrevista/turnos.rs), [trabajos.rs](backend/src/modules/evaluacion/trabajos.rs), [operaciones.rs](backend/src/shared/operaciones.rs).
 Evidencia: [20261219-T080/informe.md](specs/002-optimizacion-recursos/evidencias/I5/20261219-T080/informe.md). Filas de matriz por ID: 2.
 Predecesoras de la fila: T079.

**[T081](specs/002-optimizacion-recursos/tasks.md#L183) · Marcada.** Saludo y generación de canal permiten distinguir un trabajador reemplazado. Verificar que la huella de instancia se asocia al mismo envío.
 Código o prueba localizada: [supervisor.rs](backend/src/agentes/supervisor.rs), [mensajes.rs](backend/src/agentes/mensajes.rs), [trabajadores.rs](backend/src/app/trabajadores.rs).
 Evidencia: [20261220-T081-T087-dirigido-ff970e0a/informe.md](specs/002-optimizacion-recursos/evidencias/I5/20261220-T081-T087-dirigido-ff970e0a/informe.md). Filas de matriz por ID: 2.
 Predecesoras de la fila: T080.

**[T082](specs/002-optimizacion-recursos/tasks.md#L184) · Marcada.** El trabajador procesa una petición autorizada y valida su vínculo de operación. Seguir la autorización hasta el adaptador real y el fin observado.
 Código o prueba localizada: [trabajadores.rs](backend/src/app/trabajadores.rs), [ollama.rs](backend/src/modules/entrevista/ollama.rs), [mensajes.rs](backend/src/agentes/mensajes.rs).
 Evidencia: [20261220-T081-T087-dirigido-ff970e0a/informe.md](specs/002-optimizacion-recursos/evidencias/I5/20261220-T081-T087-dirigido-ff970e0a/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T081.

**[T083](specs/002-optimizacion-recursos/tasks.md#L185) · Marcada.** El despliegue r4 produjo una marca de carga sin generación con digest contractual. La disponibilidad del modelo se conserva separada del despacho.
 Código o prueba localizada: [preparar.sh](inferencia/preparar.sh), [servidor.conf](inferencia/servidor.conf), [preparacion.rs](backend/tests/preparacion.rs).
 Evidencia: [20261220-T081-T087-dirigido-ff970e0a/informe.md](specs/002-optimizacion-recursos/evidencias/I5/20261220-T081-T087-dirigido-ff970e0a/informe.md). Filas de matriz por ID: 2.
 Predecesoras de la fila: T082.

**[T084](specs/002-optimizacion-recursos/tasks.md#L186) · Marcada.** En fin incierto el permiso permanece ocupado. Una desconexión o timeout de HTTP solo determina el estado observado por el cliente.
 Código o prueba localizada: [supervisor.rs](backend/src/agentes/supervisor.rs), [planificacion.rs](backend/src/app/planificacion.rs).
 Evidencia: [20261220-T081-T087-dirigido-ff970e0a/informe.md](specs/002-optimizacion-recursos/evidencias/I5/20261220-T081-T087-dirigido-ff970e0a/informe.md). Filas de matriz por ID: 2.
 Predecesoras de la fila: T083.

**[T085](specs/002-optimizacion-recursos/tasks.md#L187) · Marcada.** El drenaje y la reconstrucción de barreras protegen contra repeticiones al reiniciar. La evidencia debe registrar eventos persistidos y canal efectivo.
 Código o prueba localizada: [sircle.rs](backend/src/bin/sircle.rs), [trabajos.rs](backend/src/modules/evaluacion/trabajos.rs).
 Evidencia: [20261220-T085-preparacion-0b6705cd/informe.md](specs/002-optimizacion-recursos/evidencias/I5/20261220-T085-preparacion-0b6705cd/informe.md), [20261220-T081-T087-dirigido-ff970e0a/informe.md](specs/002-optimizacion-recursos/evidencias/I5/20261220-T081-T087-dirigido-ff970e0a/informe.md). Filas de matriz por ID: 3.
 Predecesoras de la fila: T084.

**[T086](specs/002-optimizacion-recursos/tasks.md#L188) · Marcada.** Para 503 y 429, cotejar también la causa, intervalo y política de reintento. Un texto amistoso no garantiza transición correcta.
 Código o prueba localizada: [planificacion.rs](backend/src/app/planificacion.rs), [comparar.ts](pruebas/capacidad/comparar.ts), [errores.rs](backend/src/app/errores.rs).
 Evidencia: [20261220-T081-T087-dirigido-ff970e0a/informe.md](specs/002-optimizacion-recursos/evidencias/I5/20261220-T081-T087-dirigido-ff970e0a/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T085.

**[T087](specs/002-optimizacion-recursos/tasks.md#L189) · Marcada.** Las pruebas con doble satisfacen el alcance técnico marcado. El despacho real, recuentos e incertidumbre de servicio siguen pendientes.
 Código o prueba localizada: [planificacion.rs](backend/src/app/planificacion.rs), [comparar.ts](pruebas/capacidad/comparar.ts).
 Evidencia: [20261220-T081-T087-dirigido-ff970e0a/informe.md](specs/002-optimizacion-recursos/evidencias/I5/20261220-T081-T087-dirigido-ff970e0a/informe.md). Filas de matriz por ID: 4.
 Predecesoras de la fila: T086, T051, T071, T072.

**[T088](specs/002-optimizacion-recursos/tasks.md#L194) · Marcada.** Los dos guiones B verifican recorridos con doble. La reproducción real requiere calibración y bases independientes, con traza y digest por operación.
 Código o prueba localizada: [verificar-recorrido-modulo01.mjs](frontend/scripts/verificar-recorrido-modulo01.mjs), [verificar-chat-integrado.mjs](frontend/scripts/verificar-chat-integrado.mjs).
 Evidencia: [20261220-T088-rerun-ff970e0a/informe.md](specs/002-optimizacion-recursos/evidencias/I5/20261220-T088-rerun-ff970e0a/informe.md). Filas de matriz por ID: 5.
 Predecesoras de la fila: T087, T037, T013.

**[T089](specs/002-optimizacion-recursos/tasks.md#L195) · Marcada.** Puerta funcional I5 de integración y recuperación. Mantener a la vista los límites de los guiones y los casos físicos abiertos.
 Evidencia: [20261220-T089-puerta-c68fa/informe.md](specs/002-optimizacion-recursos/evidencias/I5/20261220-T089-puerta-c68fa/informe.md). Filas de matriz por ID: 4.
 Predecesoras de la fila: T088.


### I6 · Evaluación, devolución y recuperación

**[T090](specs/002-optimizacion-recursos/tasks.md#L201) · Marcada.** Expediente de cierre nuevo con 75 operaciones, CPU de aplicación, bytes en fronteras y callback nativo. Mantener inmutable y acotar extrapolaciones.
 Evidencia: [20261223-T090-cierre/informe.md](specs/002-optimizacion-recursos/evidencias/I6/20261223-T090-cierre/informe.md), [20261223-T090-cierre/SHA256SUMS](specs/002-optimizacion-recursos/evidencias/I6/20261223-T090-cierre/SHA256SUMS). Filas de matriz por ID: 6.
 Predecesoras de la fila: T089.

**[T091](specs/002-optimizacion-recursos/tasks.md#L202) · Marcada.** Los empates y fechas sin procedencia necesitan un orden durable y etiqueta de origen. Diferenciar reenvío de una nueva llegada.
 Código o prueba localizada: [recuperacion_e22.rs](backend/tests/recuperacion_e22.rs).
 Evidencia: [20261221-auditoria/informe.md](specs/002-optimizacion-recursos/evidencias/I6/20261221-auditoria/informe.md), [20261224-preflight-host/pruebas-focales.log](specs/002-optimizacion-recursos/evidencias/I9/20261224-preflight-host/pruebas-focales.log). Filas de matriz por ID: 1.
 Predecesoras de la fila: T090.

**[T092](specs/002-optimizacion-recursos/tasks.md#L203) · Marcada.** Las suites del Evaluador respaldan el contrato controlado. Dos pruebas reservadas de Qwen no cuentan como exitosas.
 Código o prueba localizada: [agente_evaluador.rs](backend/tests/agente_evaluador.rs), [version_rubrica.rs](backend/tests/version_rubrica.rs).
 Evidencia: [20261221-auditoria/informe.md](specs/002-optimizacion-recursos/evidencias/I6/20261221-auditoria/informe.md), [20261224-preflight-host/pruebas-focales.log](specs/002-optimizacion-recursos/evidencias/I9/20261224-preflight-host/pruebas-focales.log). Filas de matriz por ID: 1.
 Predecesoras de la fila: T090.

**[T093](specs/002-optimizacion-recursos/tasks.md#L204) · Marcada.** El recorrido docente verifica visibilidad por asignación, rectificación y publicación después de post. El navegador se liga a revisión y datos ficticios.
 Código o prueba localizada: [visibilidad.rs](backend/tests/visibilidad.rs), [verificar-revision-docente.mjs](frontend/scripts/verificar-revision-docente.mjs).
 Evidencia: [20261224-T093/informe.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T093/informe.md), [pruebas/navegador](specs/002-optimizacion-recursos/evidencias/I9/20261224-T093/pruebas/navegador). Filas de matriz por ID: 1.
 Predecesoras de la fila: T090.

**[T094](specs/002-optimizacion-recursos/tasks.md#L205) · Marcada.** Hay expediente específico de migración y reversión de v28. La cobertura del tiempo real usa exclusivamente llegadas con origen acreditado.
 Código o prueba localizada: [0020_evaluacion.sql](backend/migrations/0020_evaluacion.sql), [sqlite.rs](backend/src/sqlite.rs).
 Evidencia: [20261224-T094/informe.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T094/informe.md), [20261224-T094/SHA256SUMS](specs/002-optimizacion-recursos/evidencias/I9/20261224-T094/SHA256SUMS). Filas de matriz por ID: 1.
 Predecesoras de la fila: T091, T092, T093, T078.

**[T095](specs/002-optimizacion-recursos/tasks.md#L206) · Marcada.** La entrega debe persistir primera llegada y orden antes de depender del motor. Reenvío y restauración deben conservar idénticos esos campos.
 Código o prueba localizada: [entregas.rs](backend/src/modules/evaluacion/entregas.rs), [trabajos.rs](backend/src/modules/evaluacion/trabajos.rs).
 Evidencia: [I9/20261224-T095.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T095.md), [I9/20261224-T095.SHA256SUMS](specs/002-optimizacion-recursos/evidencias/I9/20261224-T095.SHA256SUMS). Filas de matriz por ID: 1.
 Predecesoras de la fila: T094.

**[T096](specs/002-optimizacion-recursos/tasks.md#L207) · Marcada.** Una toma renovada permite trabajo de más de treinta segundos sin duplicarlo. Probar pérdida de renovación mientras el envío sigue activo.
 Código o prueba localizada: [trabajos.rs](backend/src/modules/evaluacion/trabajos.rs), [planificacion.rs](backend/src/app/planificacion.rs).
 Evidencia: [I9/20261224-T096.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T096.md), [I9/20261224-T096.SHA256SUMS](specs/002-optimizacion-recursos/evidencias/I9/20261224-T096.SHA256SUMS). Filas de matriz por ID: 1.
 Predecesoras de la fila: T095.

**[T097](specs/002-optimizacion-recursos/tasks.md#L208) · Marcada.** El vencimiento registra demora y preserva entrega. La intervención manual debe mantenerse separada de un descuento o un juicio clínico.
 Código o prueba localizada: [trabajos.rs](backend/src/modules/evaluacion/trabajos.rs).
 Evidencia: [I9/20261224-T097.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T097.md), [I9/20261224-T097.SHA256SUMS](specs/002-optimizacion-recursos/evidencias/I9/20261224-T097.SHA256SUMS). Filas de matriz por ID: 3.
 Predecesoras de la fila: T096.

**[T098](specs/002-optimizacion-recursos/tasks.md#L209) · Marcada.** La instantánea y el contexto por criterio evitan incorporar registros de otro intento. Verificar también la evidencia ausente y las contradicciones.
 Código o prueba localizada: [evidencia.rs](backend/src/modules/evaluacion/evidencia.rs), [integridad.rs](backend/src/modules/evaluacion/integridad.rs), [rubricas.rs](backend/src/modules/evaluacion/rubricas.rs).
 Evidencia: [I9/20261224-T098.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T098.md), [I9/20261224-T098.SHA256SUMS](specs/002-optimizacion-recursos/evidencias/I9/20261224-T098.SHA256SUMS). Filas de matriz por ID: 1.
 Predecesoras de la fila: T097.

**[T099](specs/002-optimizacion-recursos/tasks.md#L210) · Marcada, trazabilidad directa incompleta.** La reducción de contexto debe preservar todas las citas indispensables. Falta fila exacta propia y faltan recuentos físicos de entrada final.
 Código o prueba localizada: [perfil.rs](backend/src/agentes/evaluador/perfil.rs), [inferencia.rs](backend/src/agentes/evaluador/inferencia.rs).
 Evidencia: [I9/20261224-T099.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T099.md), [I9/20261224-T099.SHA256SUMS](specs/002-optimizacion-recursos/evidencias/I9/20261224-T099.SHA256SUMS). Filas de matriz por ID: 0.
 Predecesoras de la fila: T098.

**[T100](specs/002-optimizacion-recursos/tasks.md#L211) · Marcada, trazabilidad directa incompleta.** El borrador valida citas, puntuación y juicio antes de guardar. Falta fila exacta en matriz para enlazar oráculos por criterio y evidencia.
 Código o prueba localizada: [criterios.rs](backend/src/modules/evaluacion/criterios.rs), [trabajos.rs](backend/src/modules/evaluacion/trabajos.rs), [revisiones.rs](backend/src/modules/evaluacion/revisiones.rs).
 Evidencia: [I9/20261224-T100.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T100.md), [I9/20261224-T100.SHA256SUMS](specs/002-optimizacion-recursos/evidencias/I9/20261224-T100.SHA256SUMS). Filas de matriz por ID: 0.
 Predecesoras de la fila: T099.

**[T101](specs/002-optimizacion-recursos/tasks.md#L212) · Marcada.** La reactivación depende de rol, asignación y estado operacional. Cotejar que se abre nuevo ciclo preservando primera llegada y acuse.
 Código o prueba localizada: [router.rs](backend/src/app/router.rs), [entregas.rs](backend/src/modules/evaluacion/entregas.rs), [trabajos.rs](backend/src/modules/evaluacion/trabajos.rs).
 Evidencia: [I9/20261224-T101.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T101.md), [I9/20261224-T101.SHA256SUMS](specs/002-optimizacion-recursos/evidencias/I9/20261224-T101.SHA256SUMS). Filas de matriz por ID: 1.
 Predecesoras de la fila: T100.

**[T102](specs/002-optimizacion-recursos/tasks.md#L213) · Marcada.** El panel docente mantiene borradores y revisiones bajo control de acceso. El titular solo ve la revisión publicada al cerrar el post.
 Código o prueba localizada: [revision.ts](frontend/src/modules/devolucion/revision.ts), [publicacion.ts](frontend/src/modules/devolucion/publicacion.ts), [publicacion.rs](backend/src/modules/evaluacion/publicacion.rs).
 Evidencia: [I9/20261224-T102.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T102.md), [navegador/navegador.json](specs/002-optimizacion-recursos/evidencias/I9/20261224-T093/pruebas/navegador/navegador.json). Filas de matriz por ID: 2.
 Predecesoras de la fila: T101.

**[T103](specs/002-optimizacion-recursos/tasks.md#L214) · Marcada.** La réplica funcional M/E12/E22 conserva sus condiciones. La convivencia real, tiempos y contraejemplos necesitan una ejecución distinta.
 Evidencia: [I9/20261224-T103-67c5e244.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T103-67c5e244.md), [I9/20261224-T103-67c5e244-M.log](specs/002-optimizacion-recursos/evidencias/I9/20261224-T103-67c5e244-M.log). Filas de matriz por ID: 4.
 Predecesoras de la fila: T102.

**[T104](specs/002-optimizacion-recursos/tasks.md#L215) · Marcada.** La puerta comprueba versión 29, acuses recuperables y unicidad del resultado. No convertir las ventanas con doble en métricas del motor.
 Evidencia: [I9/20261224-T104-67c5e244.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T104-67c5e244.md), [I9/20261224-T103-67c5e244.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T103-67c5e244.md). Filas de matriz por ID: 2.
 Predecesoras de la fila: T103.


### I7 · Arranque, protección y retorno

**[T105](specs/002-optimizacion-recursos/tasks.md#L221) · Marcada.** La fijación de referencia es reproducible si se identifica estado efectivo. Los hitos físicos necesitan preflight nuevo y el mismo presupuesto.
 Evidencia: [20261222-candidato-7774fc8/informe.md](specs/002-optimizacion-recursos/evidencias/I7/20261222-candidato-7774fc8/informe.md), [20261224-T105-67c5e244/informe.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T105-67c5e244/informe.md). Filas de matriz por ID: 2.
 Predecesoras de la fila: T104.

**[T106](specs/002-optimizacion-recursos/tasks.md#L222) · Marcada.** La prueba estática debe recorrer perfiles y topes con y sin parámetro superior. En el candidato se repitieron 12 controles de recursos y preflight.
 Código o prueba localizada: [recursos.test.ts](pruebas/capacidad/recursos.test.ts).
 Evidencia: [20261220-T106-preparacion-6bbcdc45/informe.md](specs/002-optimizacion-recursos/evidencias/I7/20261220-T106-preparacion-6bbcdc45/informe.md), [20261224-T105-T116-revalidacion-2903/informe.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T105-T116-revalidacion-2903/informe.md). Filas de matriz por ID: 4.
 Predecesoras de la fila: T105.

**[T107](specs/002-optimizacion-recursos/tasks.md#L223) · Marcada.** Las guardas tienen resultados con dobles y evidencia focal nueva. Distinguir la etapa de preparación de la pérdida de sensores en servicio.
 Código o prueba localizada: [preparacion.rs](backend/tests/preparacion.rs), [router.rs](backend/tests/router.rs).
 Evidencia: [20261220-T107-preparacion-0b6705cd/informe.md](specs/002-optimizacion-recursos/evidencias/I7/20261220-T107-preparacion-0b6705cd/informe.md), [20261224-T107-seam-integrado-f05de19e/informe.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T107-seam-integrado-f05de19e/informe.md). Filas de matriz por ID: 5.
 Predecesoras de la fila: T105.

**[T108](specs/002-optimizacion-recursos/tasks.md#L224) · Marcada.** Existe divergencia real de reparto entre raíz y candidato. Congelar variables de cada servicio y unirlas al perfil antes de auditarlos.
 Código o prueba localizada: [compose.yaml](compose.yaml), [6g.env](perfiles/6g.env), [8g.env](perfiles/8g.env).
 Evidencia: [20261220-T108-preparacion-6bbcdc45/informe.md](specs/002-optimizacion-recursos/evidencias/I7/20261220-T108-preparacion-6bbcdc45/informe.md), [20261224-T108-67c5e244/informe.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T108-67c5e244/informe.md). Filas de matriz por ID: 5.
 Predecesoras de la fila: T106, T107.

**[T109](specs/002-optimizacion-recursos/tasks.md#L225) · Marcada.** La identidad de pesos es comprobable por digest. Conservar el intento fallido de descarga y las etiquetas de volúmenes como registros de ejecución.
 Código o prueba localizada: [preparar.sh](inferencia/preparar.sh), [servidor.conf](inferencia/servidor.conf), [servidor.conf](frontend/servidor.conf).
 Evidencia: [20261222-candidato-7774fc8/informe.md](specs/002-optimizacion-recursos/evidencias/I7/20261222-candidato-7774fc8/informe.md), [20261224-T109-T113-f05de19e/informe.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T109-T113-f05de19e/informe.md). Filas de matriz por ID: 3.
 Predecesoras de la fila: T108.

**[T110](specs/002-optimizacion-recursos/tasks.md#L226) · Marcada.** El inicializador debe validar su cuota parametrizada y dejar marca del arranque. El candidato corrigió el supuesto fijo de 256 MiB.
 Código o prueba localizada: [compose.yaml](compose.yaml), [preparar.sh](inferencia/preparar.sh), [sircle.rs](backend/src/bin/sircle.rs).
 Evidencia: [20261222-candidato-7774fc8/informe.md](specs/002-optimizacion-recursos/evidencias/I7/20261222-candidato-7774fc8/informe.md), [20261224-T109-T113-f05de19e/informe.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T109-T113-f05de19e/informe.md). Filas de matriz por ID: 5.
 Predecesoras de la fila: T109.

**[T111](specs/002-optimizacion-recursos/tasks.md#L227) · Marcada.** Leer cgroups y sensores restringidos permite verificar recursos sin instrumentos experimentales. Un contenedor sano no equivale a una cuota acreditada.
 Código o prueba localizada: [compose.yaml](compose.yaml), [estado.rs](backend/src/app/estado.rs), [preparar.sh](inferencia/preparar.sh).
 Evidencia: [20261222-candidato-7774fc8/informe.md](specs/002-optimizacion-recursos/evidencias/I7/20261222-candidato-7774fc8/informe.md), [20261224-T109-T113-f05de19e/informe.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T109-T113-f05de19e/informe.md). Filas de matriz por ID: 3.
 Predecesoras de la fila: T110.

**[T112](specs/002-optimizacion-recursos/tasks.md#L228) · Marcada.** La protección supervisa y vuelve a verificar al admitir. En la carga inicial real se observó el disparo temporal por cuota.
 Código o prueba localizada: [estado.rs](backend/src/app/estado.rs), [planificacion.rs](backend/src/app/planificacion.rs), [router.rs](backend/src/app/router.rs).
 Evidencia: [20261222-candidato-7774fc8/informe.md](specs/002-optimizacion-recursos/evidencias/I7/20261222-candidato-7774fc8/informe.md), [20261224-T109-T113-f05de19e/informe.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T109-T113-f05de19e/informe.md). Filas de matriz por ID: 5.
 Predecesoras de la fila: T111.

**[T113](specs/002-optimizacion-recursos/tasks.md#L229) · Marcada.** El estado público separa base, modelo y despacho. El ensayo r4 muestra modelo disponible con despacho pendiente de calibración.
 Código o prueba localizada: [estado.rs](backend/src/app/estado.rs), [router.rs](backend/src/app/router.rs), [semana5.ts](frontend/src/app/semana5.ts).
 Evidencia: [20261222-candidato-7774fc8/informe.md](specs/002-optimizacion-recursos/evidencias/I7/20261222-candidato-7774fc8/informe.md), [20261224-T109-T113-f05de19e/informe.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T109-T113-f05de19e/informe.md). Filas de matriz por ID: 4.
 Predecesoras de la fila: T112.

**[T114](specs/002-optimizacion-recursos/tasks.md#L230) · Marcada.** El retorno controlado 1/1 fue revalidado. Sigue sin repetición física completa la secuencia de servicio desde la base restaurada en e1a.
 Evidencia: [20261222-candidato-7774fc8/informe.md](specs/002-optimizacion-recursos/evidencias/I7/20261222-candidato-7774fc8/informe.md), [20261224-T114-f05de19e/informe.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T114-f05de19e/informe.md). Filas de matriz por ID: 3.
 Predecesoras de la fila: T113, T088.

**[T115](specs/002-optimizacion-recursos/tasks.md#L231) · Hito físico pendiente.** Hay cuotas efectivas y contraste preliminar del observador en reposo. Falta comparación de coste con carga equivalente y control de recuperación.
 Código o prueba localizada: [recursos.ts](pruebas/capacidad/recursos.ts).
 Evidencia: [T005-T115-recursos-qwen/informe.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-integracion-6g-b87a49e2/T005-T115-recursos-qwen/informe.md). Filas de matriz por ID: 0.
 Predecesoras de la fila: T114.

**[T116](specs/002-optimizacion-recursos/tasks.md#L232) · Marcada.** Los controles de restauración, retorno y guardas se reforzaron en e1a. La puerta funcional utiliza evidencia ancestral más revalidación focal.
 Evidencia: [20261222-candidato-7774fc8/informe.md](specs/002-optimizacion-recursos/evidencias/I7/20261222-candidato-7774fc8/informe.md), [20261224-T116-ca18f78e/informe.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T116-ca18f78e/informe.md). Filas de matriz por ID: 6.
 Predecesoras de la fila: T114.


### I8 · Ejecutor y campaña comparativa

**[T117](specs/002-optimizacion-recursos/tasks.md#L240) · Marcada.** La conciliación con reloj controlado conserva la oferta y registra pérdidas. Acredita capacidad del ejecutor para reproducir guiones, no del producto bajo carga.
 Código o prueba localizada: [perfiles.test.ts](pruebas/capacidad/perfiles.test.ts).
 Evidencia: [20261218-ejecutor-parcial/informe.md](specs/002-optimizacion-recursos/evidencias/I8/20261218-ejecutor-parcial/informe.md), [20261219-controles-aislados/informe.md](specs/002-optimizacion-recursos/evidencias/I8/20261219-controles-aislados/informe.md). Filas de matriz por ID: 2.
 Predecesoras de la fila: T006, T013.

**[T118](specs/002-optimizacion-recursos/tasks.md#L241) · Marcada.** La comparación rechaza pares inválidos y diferencia ausencia de cero observado. El cálculo puede ser correcto sin una campaña útil disponible.
 Código o prueba localizada: [comparar.test.ts](pruebas/capacidad/comparar.test.ts).
 Evidencia: [20261218-ejecutor-parcial/informe.md](specs/002-optimizacion-recursos/evidencias/I8/20261218-ejecutor-parcial/informe.md), [20261219-controles-aislados/informe.md](specs/002-optimizacion-recursos/evidencias/I8/20261219-controles-aislados/informe.md). Filas de matriz por ID: 2.
 Predecesoras de la fila: T013.

**[T119](specs/002-optimizacion-recursos/tasks.md#L242) · Marcada.** El ejecutor separa escrituras, envíos, operaciones y lecturas B. Mantener su árbol congelado junto a los tres brazos.
 Código o prueba localizada: [perfiles.ts](pruebas/capacidad/perfiles.ts), [comparar.ts](pruebas/capacidad/comparar.ts), [rr01_20.ts](pruebas/capacidad/rr01_20.ts).
 Evidencia: [20261218-ejecutor-parcial/informe.md](specs/002-optimizacion-recursos/evidencias/I8/20261218-ejecutor-parcial/informe.md), [20261219-ejecutor-oraculos/informe.md](specs/002-optimizacion-recursos/evidencias/I8/20261219-ejecutor-oraculos/informe.md). Filas de matriz por ID: 2.
 Predecesoras de la fila: T117, T118.

**[T120](specs/002-optimizacion-recursos/tasks.md#L243) · Marcada.** El recorrido funcional está marcado bajo doble. Repetición real de rápida y contextual con digest por operación sigue previa a T121.
 Código o prueba localizada: [verificar-recorrido-modulo01.mjs](frontend/scripts/verificar-recorrido-modulo01.mjs), [verificar-chat-integrado.mjs](frontend/scripts/verificar-chat-integrado.mjs).
 Evidencia: [20261219-preparacion-navegador/informe.md](specs/002-optimizacion-recursos/evidencias/I8/20261219-preparacion-navegador/informe.md), [20261220-T120-fd41f4e/informe.md](specs/002-optimizacion-recursos/evidencias/I8/20261220-T120-fd41f4e/informe.md). Filas de matriz por ID: 2.
 Predecesoras de la fila: T119, T089.

**[T121](specs/002-optimizacion-recursos/tasks.md#L244) · Hito físico pendiente.** Faltan T005, T115 y controles reales requeridos. La preparación de manifiesto puede avanzar sin revelar datos de las familias reservadas.
 Evidencia: [20261224-T121-catalogo-sc15-preparacion/informe.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T121-catalogo-sc15-preparacion/informe.md). Filas de matriz por ID: 1.
 Predecesoras de la fila: T120, T014, T005, T115.

**[T122](specs/002-optimizacion-recursos/tasks.md#L245) · Hito físico pendiente.** Contrastar la entrada y respuesta reales de ambas clases con una referencia completa. Un recuento parcial de prefill puede infravalorar tokens.
 Referencia normativa: fila de tarea y contrato de validación. Resultado de cierre ausente.
 Predecesoras de la fila: T121.

**[T123](specs/002-optimizacion-recursos/tasks.md#L246) · Hito físico pendiente.** Cinco pares A/A estiman ruido y resolución por perfil apto. Para C la cantidad de intenciones y las familias son puertas independientes.
 Referencia normativa: fila de tarea y contrato de validación. Resultado de cierre ausente.
 Predecesoras de la fila: T122.

**[T124](specs/002-optimizacion-recursos/tasks.md#L247) · Hito físico pendiente.** Seis pares con orden fijado comparan la misma oferta P. El coste de esperas y rechazos debe entrar en los resultados conciliados.
 Referencia normativa: fila de tarea y contrato de validación. Resultado de cierre ausente.
 Predecesoras de la fila: T123.

**[T125](specs/002-optimizacion-recursos/tasks.md#L248) · Hito físico pendiente.** El corpus no cumple el mínimo y no puede abrirse para ajustar reglas. Registrar déficit por objetivo y perfil en vez de imputar pares.
 Referencia normativa: fila de tarea y contrato de validación. Resultado de cierre ausente.
 Predecesoras de la fila: T124, T123.

**[T126](specs/002-optimizacion-recursos/tasks.md#L249) · Hito físico pendiente.** El oráculo ciego necesita adjudicación con fuente y etiqueta. La reserva insuficiente impide un dictamen integral de calidad.
 Referencia normativa: fila de tarea y contrato de validación. Resultado de cierre ausente.
 Predecesoras de la fila: T125.

**[T127](specs/002-optimizacion-recursos/tasks.md#L250) · Hito físico pendiente.** Duración y reflexión son parte de las ofertas U y D. No combinar mediciones parciales realizadas bajo entornos distintos.
 Referencia normativa: fila de tarea y contrato de validación. Resultado de cierre ausente.
 Predecesoras de la fila: T126.

**[T128](specs/002-optimizacion-recursos/tasks.md#L251) · Marcada.** La repetición nueva pasó 200/200 lecturas y 100 denegaciones. Comparar tiempos descriptivos sin promover un resultado de capacidad de IA.
 Evidencia: [20261224-T128-ca18f78e/informe.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T128-ca18f78e/informe.md). Filas de matriz por ID: 4.
 Predecesoras de la fila: T120.

**[T129](specs/002-optimizacion-recursos/tasks.md#L252) · Hito físico pendiente.** La serie M física utiliza ráfagas, entrevistas y evaluaciones con el mismo reparto. La prueba local T128 no reemplaza su réplica física.
 Referencia normativa: fila de tarea y contrato de validación. Resultado de cierre ausente.
 Predecesoras de la fila: T127, T128.

**[T130](specs/002-optimizacion-recursos/tasks.md#L253) · Hito físico pendiente.** El piloto modela cinco usuarios y sus tiempos de reflexión. Los ciclos ofrecen casos controlados y no certifican cupo por sí solos.
 Referencia normativa: fila de tarea y contrato de validación. Resultado de cierre ausente.
 Predecesoras de la fila: T129.

**[T131](specs/002-optimizacion-recursos/tasks.md#L254) · Hito físico pendiente.** La ráfaga estresante necesita conciliación de cada rechazo y recuperación permitida. Mantener disponibles lecturas y rápidas bajo presión.
 Referencia normativa: fila de tarea y contrato de validación. Resultado de cierre ausente.
 Predecesoras de la fila: T130.

**[T132](specs/002-optimizacion-recursos/tasks.md#L255) · Hito físico pendiente.** Explorar escalones distintos y drenar entre ellos. No mezclar concurrencia de sesiones de lectura con actividad sostenida del motor.
 Referencia normativa: fila de tarea y contrato de validación. Resultado de cierre ausente.
 Predecesoras de la fila: T131, T119.

**[T133](specs/002-optimizacion-recursos/tasks.md#L260) · Hito físico pendiente.** La estabilidad se evalúa a igual residencia y condición ambiental. Cero OOM en reposo no prueba un horizonte de 60 minutos con carga.
 Referencia normativa: fila de tarea y contrato de validación. Resultado de cierre ausente.
 Predecesoras de la fila: T132.

**[T134](specs/002-optimizacion-recursos/tasks.md#L261) · Hito físico pendiente.** El análisis necesita reloj de primera llegada y detección docente real. Usar poblaciones completas y mantener resultados faltantes identificados.
 Referencia normativa: fila de tarea y contrato de validación. Resultado de cierre ausente.
 Predecesoras de la fila: T133.

**[T135](specs/002-optimizacion-recursos/tasks.md#L262) · Hito físico pendiente.** Las cuatro mejoras requieren dirección favorable por par y magnitud superior al ruido. Una métrica ausente deja el criterio conjunto sin demostrar.
 Referencia normativa: fila de tarea y contrato de validación. Resultado de cierre ausente.
 Predecesoras de la fila: T134.

**[T136](specs/002-optimizacion-recursos/tasks.md#L263) · Hito físico pendiente.** El dictamen exige integrar calidad, recursos y resultados por perfil. No existe un informe de aceptación que pueda sustituirse con las sondas actuales.
 Referencia normativa: fila de tarea y contrato de validación. Resultado de cierre ausente.
 Predecesoras de la fila: T135.


### I8 · Supervisión y dictamen funcional

**[T137](specs/002-optimizacion-recursos/tasks.md#L269) · Marcada.** El conjunto de comparación preserva fuentes y versiones previas. La reversión debe cambiar únicamente el selector para altas nuevas.
 Código o prueba localizada: [catalogo_reversion.rs](backend/tests/catalogo_reversion.rs).
 Evidencia: [reversion-catalogo/informe.md](specs/002-optimizacion-recursos/evidencias/I8/reversion-catalogo/informe.md), [20261219-controles-aislados/informe.md](specs/002-optimizacion-recursos/evidencias/I8/20261219-controles-aislados/informe.md). Filas de matriz por ID: 2.
 Predecesoras de la fila: T026, T062.

**[T138](specs/002-optimizacion-recursos/tasks.md#L270) · Marcada.** Las pruebas de rúbrica y actividad formal respaldan aislamiento de decisiones. La rectificación docente no debe alterar otra actividad.
 Código o prueba localizada: [rubricas.rs](backend/tests/rubricas.rs), [actividad_formal.rs](backend/tests/actividad_formal.rs).
 Evidencia: [20261219-T138-preparacion/informe.md](specs/002-optimizacion-recursos/evidencias/I8/20261219-T138-preparacion/informe.md), [20261224-T138-2903c13f/informe.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T138-2903c13f/informe.md). Filas de matriz por ID: 4.
 Predecesoras de la fila: T102.

**[T139](specs/002-optimizacion-recursos/tasks.md#L271) · Marcada.** La evidencia tiene 17 referencias nuevas de entrevista y un ejemplo nuevo del Evaluador. Mantener sus identidades y objetivos de diagnóstico separados.
 Código o prueba localizada: [traza.rs](backend/src/modules/entrevista/traza.rs), [traza.rs](backend/src/modules/evaluacion/traza.rs).
 Evidencia: [20261219-T139-preparacion/informe.md](specs/002-optimizacion-recursos/evidencias/I8/20261219-T139-preparacion/informe.md), [20261224-T139-T143-funcional-3579dbc5/T139-informe.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T139-T143-funcional-3579dbc5/T139-informe.md). Filas de matriz por ID: 3.
 Predecesoras de la fila: T137, T138.

**[T140](specs/002-optimizacion-recursos/tasks.md#L272) · Marcada.** La activación y reversión están ejercitadas bajo fixture. Para adopción formal falta la cobertura general y sus familias inéditas.
 Código o prueba localizada: [catalogo_reversion.rs](backend/tests/catalogo_reversion.rs), [intenciones.json](backend/src/modules/entrevista/catalogo/intenciones.json).
 Evidencia: [20261220-T140-T141-preparacion-0610e8d2/informe.md](specs/002-optimizacion-recursos/evidencias/I8/20261220-T140-T141-preparacion-0610e8d2/informe.md), [20261224-T139-T143-funcional-3579dbc5/T139-informe.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T139-T143-funcional-3579dbc5/T139-informe.md). Filas de matriz por ID: 2.
 Predecesoras de la fila: T139, T069.

**[T141](specs/002-optimizacion-recursos/tasks.md#L273) · Marcada.** La rectificación motivada 1/1 conserva el fundamento anterior. Informar tamaño y universo de la muestra cuando se cite el porcentaje.
 Evidencia: [20261220-T140-T141-preparacion-0610e8d2/informe.md](specs/002-optimizacion-recursos/evidencias/I8/20261220-T140-T141-preparacion-0610e8d2/informe.md), [20261224-T141-integracion-b87a49e2/informe.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T141-integracion-b87a49e2/informe.md). Filas de matriz por ID: 3.
 Predecesoras de la fila: T140.

**[T142](specs/002-optimizacion-recursos/tasks.md#L277) · Marcada.** El navegador y las suites transversales están documentados en b87. Repetir escenarios sensibles al estado de despacho si se decide e1a.
 Código o prueba localizada: [recuperacion_e22.rs](backend/tests/recuperacion_e22.rs), [verificar-recorrido-modulo01.mjs](frontend/scripts/verificar-recorrido-modulo01.mjs).
 Evidencia: [20261220-T142-T143-preparacion-0d2091a8/audit.md](specs/002-optimizacion-recursos/evidencias/I8/20261220-T142-T143-preparacion-0d2091a8/audit.md), [20261224-T142-T143-b87a49e2/SHA256SUMS](specs/002-optimizacion-recursos/evidencias/I9/20261224-T142-T143-b87a49e2/SHA256SUMS). Filas de matriz por ID: 4.
 Predecesoras de la fila: T141.

**[T143](specs/002-optimizacion-recursos/tasks.md#L278) · Marcada.** CHK090 pasó con ocho testigos y el paquete escaneado en b87. Verificar auditabilidad de resultados y reconstrucción del paquete efectivamente distribuido.
 Evidencia: [20261220-T142-T143-preparacion-0d2091a8/audit.md](specs/002-optimizacion-recursos/evidencias/I8/20261220-T142-T143-preparacion-0d2091a8/audit.md), [20261224-T142-T143-b87a49e2/SHA256SUMS](specs/002-optimizacion-recursos/evidencias/I9/20261224-T142-T143-b87a49e2/SHA256SUMS). Filas de matriz por ID: 3.
 Predecesoras de la fila: T142.

**[T144](specs/002-optimizacion-recursos/tasks.md#L279) · Marcada.** La auditoría de 94 filas incluye R4 cotejada y 32 responsabilidades. Una fila parcial o histórica se mantiene como tal en el dictamen.
 Evidencia: [20261224-T144-T145-b87a49e2/T144-auditoria.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T144-T145-b87a49e2/T144-auditoria.md), [20261224-T144-T145-b87a49e2/SHA256SUMS](specs/002-optimizacion-recursos/evidencias/I9/20261224-T144-T145-b87a49e2/SHA256SUMS). Filas de matriz por ID: 2.
 Predecesoras de la fila: T143.

**[T145](specs/002-optimizacion-recursos/tasks.md#L280) · Marcada.** El suplemento e1a complementa b87 enfocándose en recursos y T128. Unificar la referencia en tablero, índice y expediente antes de la decisión.
 Evidencia: [20261224-T144-T145-b87a49e2/T145-informe-funcional.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T144-T145-b87a49e2/T145-informe-funcional.md), [20261224-T144-T145-b87a49e2/SHA256SUMS](specs/002-optimizacion-recursos/evidencias/I9/20261224-T144-T145-b87a49e2/SHA256SUMS). Filas de matriz por ID: 3.
 Predecesoras de la fila: T144.

**[T146](specs/002-optimizacion-recursos/tasks.md#L281) · Puerta funcional pendiente.** T145, T128 y T116 figuran cerradas en el tablero. El registro del revisor y el SHA admitido por el ejecutor siguen pendientes de reconciliación.
 Evidencia: [20261224-T146-preparacion-b87a49e2/registro.md](specs/002-optimizacion-recursos/evidencias/I9/20261224-T146-preparacion-b87a49e2/registro.md), [20261224-T146-preparacion-b87a49e2/SHA256SUMS](specs/002-optimizacion-recursos/evidencias/I9/20261224-T146-preparacion-b87a49e2/SHA256SUMS). Filas de matriz por ID: 3.
 Predecesoras de la fila: T145, T128, T116.

## Resultado de la auditoría

Existe soporte de implementación, integración funcional y preparación de recursos para una entrega avanzada del Módulo 02. La conclusión de que las 128 marcas están correctamente acreditadas en e1a exigiría una cadena de evidencia por revisión que hoy no existe. La documentación es suficiente para reproducir el estado de varias pruebas recientes y explicar sus restricciones. Su principal deuda es reconciliar el objeto del cierre y enlazar los controles exactos de cada fila. Las mejoras de RAM, latencia, inferencias por turno útil y capacidad de SC-15 siguen sin medición contractual. El siguiente corte debe mostrar por separado la decisión de T146, el estado de aceptación de Qwen y las series físicas comparables.
