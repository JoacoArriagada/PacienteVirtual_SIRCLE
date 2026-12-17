# Rendimiento, concurrencia y límites de hardware de Paciente Virtual

## 1. Introducción y resumen ejecutivo

Esta investigación mide una estación de Paciente Virtual que recibe a estudiantes durante una actividad clínica formativa, conserva intentos y responde o evalúa con un modelo local. Se reproduce la composición Docker, primero con su política de recursos normal y luego con 8 GiB repartidos entre todos los servicios. Un modelo residente puede prestar servicio a muchos intentos por turnos durante una clase. La cantidad de intentos que caben en la base, la cantidad de turnos que reciben respuesta válida dentro de cuarenta segundos y la cantidad de secuencias que ejecuta simultáneamente el motor son magnitudes diferentes.

El modelo es **Qwen3.5:4b, Q4_K_M en CPU**, cuyos blobs estaban presentes en un volumen de Docker. Se verificaron tamaño y SHA-256 de todas sus capas. El almacén existente contiene el manifiesto hijo que espera SIRCLE y lo referencia a través de un manifiesto exterior con otra huella. El laboratorio usó el manifiesto hijo exacto y los blobs existentes en solo lectura. El reconocimiento y la generación se realizaron sin descargar modelos. La imagen backend guardada anunciaba 4.096 tokens para entrevista, mientras que el código vigente fija 2.048. Por ello el contraste se realiza con el mismo backend reconstruido en ambas líneas, usando el Dockerfile original en otra etiqueta. El frontend y la inferencia se conservaron de las imágenes locales.

**La capacidad funcional repetida fue de tres estudiantes en ráfagas cortas por paciente y tres globales con la caché acotada.** Cinco confirmaron sus turnos, con p95 entre 56,7 y 66,3 s según actor y réplica, sobre la meta de 40 s. En la mezcla de referencia, el monitor detuvo Ollama al cruzar preventivamente el 95% de su cuota. La variante de caché de 256 MiB confirmó 22/22 turnos mixtos, con hasta tres en plazo en ambas repeticiones. La puerta de lecturas autenticadas alcanzó 100 sesiones en ráfaga, con p95 de 438 y 384 ms y los 100 IDs correctos en cada repetición.

Una entrega convivió con cuatro estudiantes que preguntaban en LR. Se leyó su evaluación terminada a los 155,8 s y tres entrevistas tardaron entre 117,6 y 132,7 s. En esa mezcla hubo seis turnos correctos, veinte accesos cruzados rechazados y conservación de todos los turnos conciliados. La configuración `OLLAMA_NUM_PARALLEL=1,2,4` produjo un único slot efectivo en todas las pruebas de Ollama 0.40.5 con qwen35.

**Un alumno activo por vez sostuvo 60 minutos** en una rotación por los tres pacientes, con 137/137 turnos correctos, p95 de 16,25 s, pico conjunto de 6.364,1 MiB y máximo térmico de 61 °C. Se completaron los cortes de 50 turnos por paciente. La primera corrida se detuvo por batería y las variantes en corriente externa toparon con el umbral térmico. La hora se completó con batería cargada, cuatro hilos y pausas de reflexión. En una corrida separada de 15 minutos, **dos alumnos activos** compartieron el único slot con pausas de 35 y 50 s y confirmaron 29/29 turnos con p95 de 30,526 s, incluida la espera.

La operación inicial propuesta es **una inferencia global y hasta dos entrevistas pendientes con plazo**, **un turno activo por intento** y evaluación durable en ventanas de menor carga. El perfil de memoria asigna 7.168 MiB a Ollama, 512 a Rust, 256 al frontend y 256 al inicializador, con swap de contenedor cero. Conserva caché de prompts de 256 MiB, un modelo residente, `OLLAMA_MAX_QUEUE=4`, contexto solicitado 2.048 para entrevista y 4.096 para evaluación, y residencia explícita de diez minutos. La medición térmica condiciona el uso prolongado de esa configuración en el notebook.

Un turno beneficia al estudiante cuando es clínicamente pertinente, pertenece a su intento, se confirma y sigue presente al consultar SQLite. La tasa de HTTP completados ayuda a diagnosticar una demora pero incluye respuestas negativas. En evaluación se distinguen una entrega durable, el resultado del trabajo y la publicación a la vista del estudiante. Los objetivos de latencia, calidad y memoria son criterios provisionales de la investigación. La aprobación docente de un requisito de servicio es un paso distinto.

## 2. Antecedentes

### 2.1 Expediente previo y trazabilidad

La primera auditoría investigó seis mecanismos que confluyen en el rendimiento. Separó la conversación confirmada de la ventana del modelo, cuantificó cambio de perfil al pasar de entrevista a evaluación, diagnosticó persistencia y reanudación, contrastó selección de hechos, exploró latencia de rutas libres y literales y describió cómo se instrumenta el aprendizaje. Los anexos D a F incluyen una conversación LR de treinta turnos con Qwen, una serie de prefijos, una evaluación E12 directa y un control de caché de prompts. La nueva campaña toma esos experimentos como antecedentes identificados por contexto y método, y añade la entrada por Docker Compose, una comparación efectiva de límites y pruebas de otros actores bajo el mismo entorno. [Primera auditoría](1%20-%20Investigaci%C3%B3n%20y%20Auditoria.md)

La segunda investigación aisló el comportamiento de Axum y SQLite mediante un doble HTTP. Sus ráfagas sintéticas alcanzaron cien identidades por paciente y la mezcla vio hasta tres chats activos con diferentes actores y cuatro permisos disponibles. Un actor solo mostró un chat simultáneo bajo el worker vigente. La prueba cerrada más larga completó 9.041 de 9.041 turnos en una ventana de admisión de 180 segundos. El simulador podía ejercer cola, semáforos y políticas de clase sin dependencia del presupuesto del modelo. Estos antecedentes sirven para diseñar los nuevos escalones. Sus tasas quedan circunscritas al servidor con servicio programado en el doble. Un mismo reparto de estudiantes aplicado a un motor cuyo turno dura segundos tiene otra dinámica de espera, incluso aunque haya coincidencia de API y esquema. [Segunda investigación](2%20-%20Investigacion%20capacidad%20m%C3%A1xima%20agentes.md) · [Evidencias de la segunda investigación](2%20-%20evidencias%20capacidad%20agentes.zip)

El archivo de evidencias de la segunda investigación se verificó y contiene el manifiesto fijado, el banco y sus resultados brutos, así como una consulta de Graphify. El manifiesto tiene la misma huella que el blob hijo disponible en Docker, una relación útil para recuperar el pin sin depender de la representación de un tag remoto mutable. El antecedente de acceso bloqueado al modelo se resuelve usando el estado real del host. Fuera de ese laboratorio la instalación conserva sus dos volúmenes originales y el nombre `sircle`.

La serie histórica LR con Qwen de la primera auditoría confirmó 30/30, con mediana de 14,252 s para dos intenciones alternadas, ventana de tres intercambios y tamaños registrados de entrada entre 193 y 414 tokens. El experimento de recarga alternó 2.048 → 4.096 → 2.048. E12 tomó 147,646 s y generó 905 tokens en su ejecución directa histórica. Una ráfaga histórica de dos LR mostró latencias de ~22 y ~44 s desde clientes casi simultáneos. Esos resultados motivan revisar el último de un par medido y dar a evaluación su propio objetivo. Son mecanismos y casos reales anteriores. Su número de réplicas, CPU disponible, camino HTTP y residencia del runner difieren de la nueva línea. [T052 simultáneas](specs/001-simulacion-clinica/evidencias/h3/T052/simultaneas.tsv) · [Entrevista real archivada](specs/001-simulacion-clinica/evidencias/auditoria-modulo01/entrevista-real.json) · [E12 real archivado](specs/001-simulacion-clinica/evidencias/auditoria-modulo01/e12-real.json)

En memoria, un pico histórico de ~6.382 MiB totales se obtuvo en una serie que incluyó recargas, prompts diversos y controles directos. También se observó que tras retirar el runner quedaban páginas de archivo aunque cayera la memoria anónima. El hecho ayuda a interpretar por qué el cierre de una sesión, la descarga del modelo y el vaciado de toda memoria cobrada son eventos distintos. Resulta especialmente relevante en Docker porque las pruebas sucesivas usan el mismo almacenamiento subyacente para el artefacto. El pasado abarca también ejecuciones Windows, Fedora y Podman cuyas cifras se mantienen identificadas a nivel de evidencia. La comparabilidad exige saber qué residente y prefijo tenía cada una.

### 2.2 Diagramas y alcance

El diseño del módulo muestra navegador y frontend, API con cuatro trabajadores, inferencia compartida, volumen persistente y un inicializador que termina antes de la actividad normal. El documento de requisitos contiene diagramas de bloques, flujo y casos de uso. El diagrama Excalidraw de Semana 17 incluye dos iteraciones de distribución entre estudiantes y agentes y entre agentes y Ollama. Se cotejaron dichas fronteras con el código: la ramificación hacia tres pacientes representa identidades y perfiles de actor, y su reunión representa un motor compartido. El evaluador añade trabajo de otra clase al mismo destino. Al analizar el balanceador, importa identificar destinos reales elegibles y el recurso físico que comparten. Un balanceador HTTP sobre un destino puede aportar control de tráfico, mientras que distribuir cómputo implica que haya otro destino ejecutor. Se puede distribuir espera entre intentos sin agregar un servidor de red. [Diseño del módulo](docs/modulo-01/diseno.md) · [Documento de requisitos](docs/requisitos/Documento%20de%20requerimientos%20-%20Paciente%20virtual%20en%20SIRCLE.md) · [Diagrama de Semana 17](../Semana%2017/dibujo%20excalidraw.svg)

El diagrama de la actividad docente separa recibir la entrega y revisar el resultado. En un sistema funcional, una evaluación larga comparte CPU con el backend pero permite a otros consultar vista o registrar información independiente mientras espera Qwen. La arquitectura dibujada permite esta propiedad en la medida en que la transacción SQLite termina antes de entrar al motor. Los resultados observados aportan un control para este recorrido. Las cifras de latencia de consultas de base bajo carga alta requerirían una serie propia, con suficientes lecturas por ventana y sus operaciones de control.

## 3. Hardware y entorno Docker

### 3.1 Equipo anfitrión

Anfitrión Intel Core i5-12500H x86_64, 12 núcleos físicos y 16 CPUs lógicas, arquitectura híbrida, un socket y un nodo NUMA. Docker anunció 16.420.814.848 B de memoria, aproximadamente 15,29 GiB. El repositorio reside en un volumen de almacenamiento NVMe con margen para logs y compilación. El kernel reporta Fedora `7.3.8-300.fc45.x86_64`. Cliente y servidor Docker `29.10.2`, API `1.57`, Compose `5.8.1`, containerd `2.4.3`, runc `1.5.3`, administrador de cgroups `systemd` y cgroup v2. El identificador de código fue **ee733de7a03083c3c1492aba041c21ed16ab37de**. El estado Git incluyó ediciones preexistentes de documentación y soporte de Graphify. El código de producción se conservó. [Inventario del anfitrión](3%20-%20evidencias%20rendimiento/bruto/anfitrion.txt)

Las CPU lógicas son unidades de planificación y de consumo inferido de `usage_usec`. Cuatro unidades de media pueden distribuirse en una combinación variable de núcleos de rendimiento y eficiencia. La asignación depende del planificador, ruido del escritorio, estados de ahorro y temperatura. Se conservaron la cuota y cpuset que el daemon aplicó, y no se eligió afinidad fija como factor de esta corrida. Los tiempos recogidos describen una CPU híbrida compartida. Incluso con el mismo chip, ejecutar con otra política térmica o en batería puede cambiar el servicio de prefill y decode. La comparación de cupo sin y con límites se interpreta con esa variabilidad, sobre todo por el número pequeño de muestras de línea base.

En el host estaba presente swap global de cerca de 8 GiB y ya se utilizaba antes del arranque del laboratorio. Se consultan disponibilidad, actividad de swap y PSI desde fuera de los servicios. Para las pruebas de 8 GiB la condición relevante es cero swap dentro de cada cgroup. Un cambio en la disponibilidad global puede corresponder al escritorio u otro proceso externo. Las herramientas de medición corren fuera de Compose. El límite suma servicios del proyecto y se conserva su huella separada de la del observador. La máquina así ensayada puede ofrecer al sistema operativo más espacio que un equipo con 8 GiB físicos.

La inferencia usó una configuración que oculta CUDA, HIP, ROCm y Vulkan, sin asignaciones de GPU de Docker. Se triangula el resultado con la información del inventario `/api/ps` y las líneas de ubicación de memoria y cómputo del runner. Que una imagen incluya bibliotecas para aceleración es una propiedad de empaquetado. Su uso efectivo exigiría el dispositivo y capas asignadas. Este control es importante para interpretar tasas de tokens y costos de concurrencia en un notebook donde puede existir GPU integrada.

### 3.2 Inventario, verificación e imágenes

Antes del laboratorio estaban detenidos los cuatro contenedores originales de SIRCLE y SonarQube. Los volúmenes originales de datos y pesos permanecieron registrados. Se lanzó un verificador efímero sin red, con el volumen de pesos en solo lectura y 256 MiB sin swap, para comprobar manifiestos y blobs. El volumen de base original se excluyó de los montajes experimentales. La primera generación comprobada utilizó el wrapper de inferencia original. Sólo tras comprobar el texto generado y el pin se abrió el proxy del motor. [Inventario de montajes](3%20-%20evidencias%20rendimiento/bruto/inventario-montajes.txt) · [Verificación de pesos](3%20-%20evidencias%20rendimiento/bruto/integridad-modelo.txt) · [Arranque de inferencia](3%20-%20evidencias%20rendimiento/bruto/base-arranque.log)

| Artefacto | Identificación |
| --- | --- |
| Tag | `qwen3.5:4b` |
| Manifiesto exterior del almacén | `e0b8c85c75aad2573ff49bec177ebb1013772fba665a53d64c04266439a2222d` |
| Manifiesto hijo seleccionado y reconocido por API | `d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04` |
| Artefacto según Ollama | GGUF, 4,2B, familia qwen35, Q4_K_M, 3.324.173.934 B |
| Capa modelo | 2.648.593.216 B, blob `a9d0a3e1…` |
| Capa proyector multimodal | 675.569.120 B, blob `e56a899b…` |
| Runtime | Ollama 0.40.5 con llamacpp |
| Backend local guardado | `94a600326cd6…`, contexto de entrevista anunciado 4.096 |
| Backend reconstruido | `sircle-rend26-backend:ee733de`, manifest de imagen `2b05e06019844a61fc1b97c6b1010db450a1345c314b8e6ef6226303b7ad7529` |
| Imágenes reutilizadas | Inferencia `56e637b23a4c…`, frontend `10da3790777b…` |

El inventario de arquitectura del modelo permite identificar familia, cuantización y tamaño. El contexto de entrenamiento declarado es 262.144 y queda separado del contexto de una operación o slot. La cantidad de activos también queda separada del número de parámetros. La construcción original valida un resultado breve `OK` con `num_ctx=2048`. En la primera puesta en marcha el runner anunció 4.096 efectivos para esa verificación y el log registró ~8,547 s en `/api/generate`, de los cuales 0,803 eran prefill y 0,105 eran decode de dos tokens. Esa combinación calienta el servicio. La primera entrada de cada voz puede seguir siendo fría de prefijo aunque la verificación inicial haya cargado el runner. [Registro Qwen3.5](https://registry.ollama.com/library/qwen3.5) · [Log de arranque](3%20-%20evidencias%20rendimiento/bruto/base-arranque.log)

El nuevo backend se creó con el Dockerfile y `Cargo.lock` vigentes, en otra etiqueta. El inicializador usa esa misma imagen para evitar diferencias de esquema. Se conservaron los estáticos del frontend existente y su Nginx para reproducir el acceso. La medida de esta interfaz consiste en su ruta HTTP de proxy. JavaScript, renderizado de activos y reintentos de navegador quedarían como otra dimensión de medida. El gestor de SQLite y el trabajo de inferencia sí se ejecutan realmente dentro del perfil. [Log de build](3%20-%20evidencias%20rendimiento/bruto/build-backend.log)

## 4. Arquitectura y dependencias

El recorrido de entrevista enlaza un estudiante identificado con el intento que le pertenece. `router.rs:15` declara sesiones, seguido por actividades e intentos. `turnos.rs:72` dirige el POST de turno. A partir de `turnos.rs:83` se comprueban autenticación, contexto, operación y ruta de motor. Un hecho sugerido literalmente puede resolver la pregunta sin inferir. La variante libre reserva operación, prepara la cabecera y envía el candidato por IPC al worker. Cada actor usa el contrato de su caso, junto a una ventana de intercambios confirmados. El motor selecciona un identificador limitado por el esquema. Tras devolverlo, se revalidan contexto, pertenencia, pertinencia, reserva y revisión antes de insertar el turno. La autorización de la traza docente se comprueba adicionalmente en el handler de traza. [Router](backend/src/app/router.rs) · [Control de turnos](backend/src/modules/entrevista/turnos.rs) · [Cliente Ollama](backend/src/modules/entrevista/ollama.rs) · [Trazas](backend/src/modules/entrevista/traza.rs)

~~~mermaid
sequenceDiagram
    participant A as Alumno
    participant N as Nginx frontend
    participant B as Axum
    participant D as SQLite
    participant W as Worker de actor
    participant Q as Ollama
    A->>N: POST, cookie y clave
    N->>B: API interna
    B->>D: Validar y reservar operación
    B->>W: Solicitud IPC correlacionada
    W->>Q: Chat con hechos y ventana
    Q-->>W: ID estructurado
    W-->>B: Resultado correlacionado
    B->>D: Revalidar y confirmar
    B-->>A: HTTP 201 con turno
~~~

El supervisor mantiene trabajadores para LR, Nannu, Dan y evaluación. El bloqueo de su canal por actor serializa el par de envío y recepción, incluyendo la espera por el trabajo de ese actor. Una reserva transaccional defiende otra frontera: reenvío de la misma operación y consistencia a nivel de intento. Un permiso global de inferencia resolvería una tercera: admisión bajo presión de CPU y memoria. Añadir slots al motor puede dejar intacto el límite de un único trabajo LR en tránsito por IPC. Añadir workers LR también puede desplazar el problema a la cola del motor. El coste de un trabajo pendiente incluye estado del request, socket, plazos, posible reserva e interacción con la revisión del intento. [Supervisor](backend/src/agentes/supervisor.rs) · [Contexto compartido](backend/src/shared/contexto.rs)

SQLite es biblioteca embebida. Se prepara en `sqlite-init`, utiliza archivo de volumen y opera con `busy_timeout` de 5 s y foreign keys activadas en el código. Su memoria está en el cgroup del proceso que lo llama. El tiempo de servicio del API incluye lecturas y transacciones que podrían contender con escrituras de otro intento, pero el número total de sockets no identifica un bloqueo SQLite. Se requieren errores, timeouts o instrumentación de conexiones para atribuirle el cuello de botella. Mantener el trabajo costoso fuera de transacciones duraderas permite que otras operaciones se completen mientras un turno espera el motor. La prueba correlaciona una fila confirmada con la respuesta para comprobar la frontera transaccional observable. [Configuración SQLite](backend/src/sqlite.rs)

La evaluación inicia tras una entrega aceptada. Hay cuatro instantes: aceptación, adjudicación del trabajo, término de cómputo y publicación. La vista de estudiante puede incluir controles pedagógicos adicionales como el post. Una cola de trabajo perenne puede hacer que el primer tiempo sea bajo mientras el tercero crece. Para acreditar una evaluación bajo carga se requiere su entidad, sus asociaciones y el estado final de trabajo. El perfil de evaluación solicita 4.096 tokens de contexto y hasta 1.400 de generación. El de entrevista pide 2.048 y hasta 72. Ambos eligen temperatura cero, deshabilitan generación de pensamiento para el request y mantienen diez minutos de residencia. Los tamaños consumidos y efectivos se verifican en logs y respuestas. [Trabajos](backend/src/modules/evaluacion/trabajos.rs) · [Entregas](backend/src/modules/evaluacion/entregas.rs) · [Inferencia de evaluación](backend/src/agentes/evaluador/inferencia.rs)

### Localización con Graphify

Se ejecutaron las consultas del grafo desde su entorno local. El camino corto de `api.ts` al tag Qwen incluye proxy frontend, backend Compose, binario y cliente de Ollama. La búsqueda por vecindario de supervisor, contexto, SQLite y evaluación sirve para abrir los atajos que aparecen en el grafo. El enlace directo desde el binario al cliente de estado representa el inventario. Un turno recorre además las verificaciones, reserva, canal IPC, selección y confirmación. Los límites y esperas se atribuyen leyendo el código y la ejecución. El grafo no contiene los eventos de control de Docker ni las marcas de tiempo de los slots. Recomponer una ruta de medida requiere sumar esas fuentes. [Ruta Graphify](3%20-%20evidencias%20rendimiento/bruto/graphify-ruta.txt) · [Consulta Graphify](3%20-%20evidencias%20rendimiento/bruto/graphify-consulta.txt)

~~~mermaid
flowchart TD
    B[Generador HTTP] --> F[Frontend Nginx]
    F --> A[Axum]
    A --> R[Sesión, intento y reserva]
    I[sqlite-init] --> DB[(SQLite sintético)]
    R --> DB
    R --> S[Supervisor IPC]
    S --> LR[LR]
    S --> N[Nannu]
    S --> D[Dan Sparks]
    S --> E[Evaluador durable]
    LR --> P[Nginx de inferencia]
    N --> P
    D --> P
    E --> P
    P --> Q[Ollama y runner CPU]
    Q --> W[(Blobs Qwen en solo lectura)]
~~~

## 5. Configuración efectiva de 8 GiB

La definición experimental conserva los entrypoints, dependencias y dirección interna de la inferencia y añade puertos aleatorios de loopback para observación. La red y cada base son específicas del proyecto de laboratorio. El modelo comparte su almacenamiento en solo lectura. La sobrecapa de 8 GiB fija topes para cada servicio. La sobrecapa de backend reconstruido cambia la etiqueta de dos contenedores que ejecutan el mismo binario. Se añade un perfil de motor sólo en la prueba de configuración correspondiente. Los comandos usan `pull_policy: never`, sin reemplazar las imágenes o volúmenes existentes.

| Servicio | MiB | Tope de RAM en bytes y memory+swap | Cobertura |
| --- | ---: | ---: | --- |
| inferencia | 7168 | 7516192768 | Entry point, Nginx, Ollama, runner, páginas y buffers de inferencia |
| backend | 512 | 536870912 | Axum, workers, SQLite embebido y páginas cobradas |
| frontend | 256 | 268435456 | Nginx, estáticos y proxy |
| sqlite-init | 256 | 268435456 | Inicialización sintética, migración e importación |
| **Total** | **8192** | **8589934592** | Cuatro presupuestos como máximo |

La prueba exige `HostConfig.Memory` positivo, `HostConfig.MemorySwap` igual a ese valor y suma exacta de 8 GiB. Desde el PID de los contenedores vivos se ubica el cgroup y se leen `memory.max` y `memory.swap.max`. El inicializador había terminado cuando ya se podían realizar preguntas. En ese punto se conserva su inspección Docker con límites y estado, mientras que su cgroup ya no está accesible. Medir su pico y obtener la lectura viva requiere iniciar el capturador antes del arranque del trabajo. La suma cubre incluso los momentos transitorios en que pudiera solaparse con inferencia. Docker interpreta igualar memoria más swap con memoria como deshabilitar el intercambio del contenedor. Linux cgroup v2 diferencia RAM máxima de la cuota de swap. Las lecturas de los servicios del cupo se incluyen en el registro de inspección. [Docker inspect y cgroups](3%20-%20evidencias%20rendimiento/bruto/cupo-base/docker.jsonl) [Límites Docker](https://docs.docker.com/engine/containers/resource_constraints/) · [Cgroup v2](https://docs.kernel.org/admin-guide/cgroup-v2.html)

La suma por servicio evita depender del alivio que dan proyectos inactivos. Un cgroup padre común podría permitir que inferencia tomara temporalmente margen de otros servicios. A cambio exigiría administrar garantías y comportamiento durante reclaim, especialmente si coinciden importación y arranque de varias aplicaciones. El reparto experimentado aísla más estrictamente la cuota dedicada a backend frente a un pico de inferencia. Es una asignación operativa defendible porque el presupuesto de Ollama se puede verificar individualmente; queda abierta su optimización si se mide qué reserva necesita cada servicio durante una clase y durante el inicio.

Un segundo control del inicializador se realizó en un contenedor de una sola ejecución, con la misma imagen, servicio y presupuesto, preparando una base temporal. El cgroup activo mostró `memory.max=268435456`, `memory.swap.max=0` y pico de 5.394.432 B después de la importación. El servicio inicializador normal ya había terminado. La corrida adicional ocupa su presupuesto durante la comprobación. [Cgroup activo del inicializador](3%20-%20evidencias%20rendimiento/bruto/sqlite-init-cgroup-activo.txt)

El techo de servicios de 8 GiB se ensaya en una estación con ~15,29 GiB. El sistema operativo, Docker daemon, navegador y monitor externo disponen del espacio del anfitrión. En una máquina de 8 GiB físicos esos participantes disputan la memoria instalada. El estado de páginas compartidas de los blobs también afecta qué cgroup recibe la carga efectiva. Comparar memoria de archivo, anónima y PSS aporta información que un único porcentaje de `docker stats` pierde. El uso de SSD, la latencia de la CPU, el tamaño de páginas y el estado térmico también constituyen componentes de una réplica de hardware. [Métricas de Docker](https://docs.docker.com/engine/containers/runmetrics/)

## 6. Metodología y criterios de aceptación

### Población, latencia y calidad

Una cuenta registrada existe independientemente de un login. Una sesión abierta es una credencial emitida. Un intento está abierto según su estado pedagógico. Una persona activa puede leer o medir sin consultar Qwen. Las peticiones en vuelo incluyen espera en API, IPC y motor, y la ocupación real del runner exige observar una tarea de slot. El banco registra fase, identidad sintética, intento, actor, clave de operación, origen, inicio, fin y estado de respuesta. La latencia de POST termina al recibir su cuerpo. La traza docente se consulta por separado y se conserva para comprobar procedencia y selección. El identificador del turno enlaza el resultado HTTP a la fila durable.

El umbral provisional de 40 s p95 se registró antes del arranque, a partir de un servicio histórico de ~14 s para LR y margen para colas y variación. Se exigió ≥95% de confirmación y de selección clínica de controles etiquetados, cero contaminación y cero confirmaciones perdidas. Con menos de veinte muestras un fallo basta para caer debajo de 95%. Un 100% en controles pequeños sigue siendo un tamiz. Una métrica de calidad pedagógica exige más preguntas, otras fases y un corpus de abstenciones. Las consultas sintéticas de marcador son útiles porque agregan una identidad observable al contexto, y se eligen junto con preguntas que sí corresponden a hechos aprobados. El evaluador tiene un objetivo de 240 s desde entrega hasta trabajo durable visible. El estado de publicación posterior depende también del flujo pedagógico. [Criterios fechados](3%20-%20evidencias%20rendimiento/criterios.md)

Los percentiles se calculan por rango más próximo. Con dos o tres observaciones p95 y p99 valen el máximo. Se incluyen fallos rápidos en la distribución de todas las respuestas y se publica, aparte, la serie de éxitos. Throughput de una ráfaga es el total de respuestas completadas en la ventana, mientras que el goodput cuenta las confirmaciones correctas. En salida de laboratorio el goodput técnico usa 201; para un goodput clínico se filtra también por evidencia de selección esperada. El primer envío y último fin delimitan la ventana de una ráfaga. Una tasa de ráfaga no sustituye la tasa ofrecida en una ventana sostenida. En pruebas pequeñas se conserva la variación y los eventos de arranque para explicar los máximos observados. Para una operación estacionaria, la ley de Little relaciona promedio de trabajo en el sistema, tasa efectiva de paso y tiempo medio de permanencia. La relación requiere fronteras coherentes y promedios estables. Aplicarla durante una sola ráfaga de cuatro confundirá transitorios, drenaje y el régimen de servicio de una clase. Los trabajos que rechaza la admisión permanecen en la población de oferta, y las esperas se informan para la población que cruzó ese límite. [Little, 1961](https://pubsonline.informs.org/doi/10.1287/opre.9.3.383)

### Progresión y controles

Se planificaron 1, 2, 3, 5, 10, 15, 20, 30, 50, 75 y 100. Se detiene crecimiento de una clase con incumplimiento repetido del objetivo o fallo grave. El monitor interrumpe el motor si el host cae por debajo de 2 GiB disponibles, CPU alcanza 92 °C, PSI full avg10 llega a 5% en dos muestras, inferencia supera 95% del tope en dos muestras, o hay OOM o swap del laboratorio. Estas reglas evitan confundir fallo absoluto con un objetivo de investigación. El límite funcional puede llegar mucho antes de que falte RAM. El máximo absoluto queda censurado por la condición de parada y se nombra de esa manera.

Una prueba cerrada ofrece la próxima consulta tras confirmar la anterior y pausar para reflexión. Es adecuada para comprobar un estudiante en interacción y tendencia de memoria. Una prueba abierta introduce llegadas por reloj al margen del ritmo de respuesta. Sirve para descubrir crecimiento de cola y necesita limitar las pendientes. Una micro-ráfaga fuerza simultaneidad por barrera y representa alumnos comenzando juntos, incluso si el ritmo promedio de una clase es bajo. Los escalones de cuenta o lectura y los escalones de chat libre son poblaciones distintas. Mantener abierta una tasa de llegada mientras se degrada la aplicación muestra un backlog que un circuito cerrado puede ocultar. [Schroeder, Wierman y Harchol-Balter](https://www.usenix.org/conference/nsdi-06/open-versus-closed-cautionary-tale)

Los contrastes entre actores reutilizan la base del laboratorio dentro de una campaña y pueden conservar historia en la cuenta, por lo que el tipo de solicitud y el estado de calentamiento se reportan juntos.

La pared de cliente incluye Nginx, Axum, contexto, espera del canal, inventario, posible cola de motor, carga, prefill, generación, validación y escritura. Algunos componentes se solapan. Una resta entre una solicitud directa y un turno con otra historia no identifica la espera por IPC. Los requests directos conservan contadores y nanosegundos que devuelve Ollama y el primer fragmento en modo streaming. La ruta de producto espera la confirmación completa, de modo que el TTFT directo informa el motor, mientras que la pared HTTP informa lo que ve el flujo actual. Los logs del runner sirven para ver anuncios de contexto, KV, caché, inicio y fin de tarea, y algunos mensajes de recorte. Para un desglose exacto de colas de un turno común se necesitaría observar con la misma clave la llegada al motor y el inicio de slot.

El intervalo de reserva del turno se renueva cada 10 s mientras el API espera al supervisor. El timeout IPC de un paciente es 192 s y se activa una vez adquirido el mutex. El cliente Ollama tiene 5 s para conectar, 180 s en el caso habitual y 520 s para evaluación. El timeout de lectura del Nginx frontend es 570 s y el del proxy Ollama 600 s. El banco limitó un POST de turno a 165 s para acotar observación. Por ello un timeout visto por el cliente experimental es una observación de su calle de acceso, con posible trabajo servidor aún pendiente. Se reconcilian estados e IDs antes de contabilizarlo como pérdida. Una cola antes del mutex puede exceder la parte de servicio que gobierna el timeout IPC. [Timeout y cliente Ollama](backend/src/modules/entrevista/ollama.rs#L70) · [Canal supervisor](backend/src/agentes/supervisor.rs#L88) · [Reserva periódica](backend/src/modules/entrevista/turnos.rs#L204) · [Proxy frontend](frontend/servidor.conf#L7) · [Proxy de inferencia](inferencia/servidor.conf#L11)

La serie de cgroups tiene muestra periódica de memoria, anónima, archivos, eventos y CPU. PSS se lee ocasionalmente de `smaps_rollup` para procesos dentro de cada contenedor. El total de máximo muestreado de memoria se obtiene sumando los cgroups vivos en el mismo instante. Sumar máximos individuales independientes sirve como envolvente y puede dar una cifra superior al consumo simultáneo. `memory.peak` puede cubrir tiempo anterior a una fase y `memory.current` representa la foto de un instante. El coste del observador se distingue mediante el RSS del proceso externo y los comandos ocasionales dentro de contenedor. El host aporta sus propios swap y presión.

La semilla se genera por `sqlite-init`. El banco detiene el backend propio mientras incorpora identidades sintéticas a la copia de esa base. Devuelve el archivo preparado sólo al volumen de laboratorio, arranca el backend y crea sesiones e intentos por el recorrido habitual. Los turnos y entregas pasan por API. Para reconciliar confirmados, vuelve a parar el backend al final de cada campaña y verifica mediante SQL los ID, `integrity_check` y `foreign_key_check`. Las cookies y la base quedan excluidas de los artefactos entregados. Las lecturas controladas ajenas prueban autorización por aplicación, y los marcadores ofrecen observación adicional sobre el contenido y la memoria visibles al docente.

## 7. Resultados E01–E10

### E01 · Funcionamiento individual

El primer contraste utiliza el backend vigente en ambas ramas, una cuenta nueva por voz, el mismo texto de control y un marcador. LR se pregunta por el inicio de la dificultad informada, Nannu por dolor al respirar con destinatario Nannu y Dan por temporalidad de la falta de aire. Ninguno recibe una sugerencia literal. La traza docente confirma que los turnos llegaron a Ollama y qué hecho se seleccionó. La prueba captura una observación por celda de la línea base y sirve para acreditar funcionamiento mínimo, no para estimar una distribución de cada paciente.

| Paciente | Caso | Sin tope explícito, s | Con 8 GiB, s | Salida |
| --- | --- | ---: | ---: | --- |
| LR | P01 | 13,255 | 13,191 | 201 en ambas, `lr-inicio` |
| Nannu | P02 | 7,424 | 7,252 | 201 en ambas, `p02-dolor` |
| Dan Sparks | P03 | 7,363 | 7,304 | 201 en ambas, `p03-inicio` |

La primera llamada de LR en la rama de 8 GiB tuvo 198 tokens registrados al abrir el slot y 12 tokens de salida registrados en la traza. El motor informó ~13,161 s de duración y ~5,392 s de carga. Nannu y Dan se beneficiaron de tener el runner con perfil de entrevista disponible, y llegaron al runner con 178 tokens cada uno. En el arranque original se anunció 4.096 efectivos, y la primera entrevista abre un runner en 2.048. La similitud de tiempos entre ramas hace viable la comparación de capacidad a corto plazo. Las diferencias de décimas en una observación por celda son del mismo orden que cambios de sistema y cacheo. Atribuirlas al límite exigiría alternancia aleatoria y más n. [Turnos del backend vigente sin tope](3%20-%20evidencias%20rendimiento/bruto/base-vigente-real/turnos.jsonl) · [Turnos con tope](3%20-%20evidencias%20rendimiento/bruto/cupo-base/turnos.jsonl)

La serie adicional de cinco turnos cortos por paciente con 8 GiB añadió quince confirmaciones. A este tamaño el p95 y el p99 coinciden con el máximo.

| Actor | n | 201 | p50 s | p95 s | p99 s | 201/min |
| --- | --- | --- | --- | --- | --- | --- |
| LR | 5 | 5 | 13,408 | 16,497 | 16,497 | 4,453 |
| Nannu | 5 | 5 | 13,551 | 14,617 | 14,617 | 5,045 |
| Dan Sparks | 5 | 5 | 13,241 | 15,696 | 15,696 | 4,784 |

La prolongación incorporó historia en los tres actores. La campaña de §7 E07 aporta los cortes superiores y comprueba referencias explícitas en turnos de control. La serie de cinco anterior permanece como línea corta con las mismas preguntas de inicio.

La conversación de Nannu reúne 14 turnos de la fase conectada de dos hilos y 36 turnos de la fase con pausas, unidos por el mismo intento. La petición interrumpida por la guardia térmica se conserva como 503 en su fase de origen. Las filas de la tabla son cortes de los turnos confirmados y la latencia de servicio excluye cualquier tiempo de desmontaje entre fases. Dan completó 50 turnos íntegros en la fase pausada, con oráculos de cronología y preguntas explícitamente referenciales. LR usa la primera serie de 97 respuestas. Los tres grupos conservaron 50 hechos esperados en los primeros 50 turnos confirmados.

| Corte acumulado de turnos | LR p95 s | Nannu p95 s, combinación de perfiles | Dan Sparks p95 s |
| ---: | ---: | ---: | ---: |
| 1 | 13,334 | 23,657 | 7,064 |
| 5 | 15,683 | 39,483 | 15,100 |
| 10 | 16,661 | 80,101 | 16,142 |
| 20 | 16,661 | 42,901 | 15,986 |
| 30 | 16,804 | 42,901 | 15,986 |
| 50 | 16,804 | 41,553 | 15,907 |

La parte pausada de Nannu por sí sola tuvo 36/36 hechos correctos y p95 de 15,187 s. En dos consultas de los turnos 20 y 30 se cambió de destinatario a acompañante, y se confirmó `p02-tos-productiva` dos veces con la voz correcta. El p95 acumulado de 41,553 s a los 50 turnos conserva la penalización de CPU y temperatura de la primera parte. Dan completó 50 en ~21,79 min de pared de fase incluidos los intervalos de reflexión, con p95 15,907 s. Este contraste distingue la calidad del hecho y la continuidad durable de la comparabilidad de velocidad. [Cortes de actor](3%20-%20evidencias%20rendimiento/bruto/resistencia-pausada/cortes-actor.jsonl) · [Turnos pausados](3%20-%20evidencias%20rendimiento/bruto/resistencia-pausada/turnos.jsonl)

La memoria de un estudiante puede seguir creciendo en SQLite mientras la ventana de conversación que se envía al modelo es acotada. Al pasar de los primeros intercambios a una meseta de 3 filas, el número de tokens todavía varía según longitud de preguntas, contenido de los hechos y campo de correlación. La evolución de latencia en los cortes por turnos se contrasta con el número real de tokens y el uso de prefijo en el log. Fijar el número de turnos sin fijar el siguiente prompt sirve para observar el efecto de un recorrido natural, y deja un confusor para atribuir diferencias a `num_ctx`. La prueba histórica de treinta turnos LR es un antecedente distinto de cualquier corte no alcanzado en Docker.

### E02 · Concurrencia de un agente

En un escalón, cada solicitud parte con una cuenta, intento y cookie propios. Se emite una pregunta por estudiante a la vez. Las claves de operación son locales al intento y el marcador hace observable la identidad en pregunta e historial. El pico de peticiones de cliente se reconstruye a partir de sus intervalos. El runner y la traza se enlazan dentro de una estrecha ventana de retorno si hay una única tarea candidata. Las llamadas cuyos eventos no pueden enlazarse quedan con valores de runner vacíos. El caso de uso distingue el número confirmado del que cumplió p95, para evitar anunciar como capacidad funcional un número de peticiones que eventualmente drenaron.

| Caso | N | Réplicas | 201 | Total | p50 s | p95 s | p99 s | 201/min | Pase técnico en réplicas |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| LR | 1 | 2 | 2 | 2 | 8,043/10,358 | 8,043/10,358 | 8,043/10,358 | 7,46/5,79 | Sí |
| LR | 2 | 2 | 4 | 4 | 7,161/10,869 | 19,963/26,623 | 19,963/26,623 | 6,01/4,51 | Sí |
| LR | 3 | 2 | 6 | 6 | 20,230/24,767 | 37,487/39,408 | 37,487/39,408 | 4,80/4,57 | Sí |
| LR | 5 | 2 | 10 | 10 | 44,038/35,882 | 59,235/66,260 | 59,235/66,260 | 5,06/4,53 | No |
| Nannu | 1 | 2 | 2 | 2 | 7,495/9,913 | 7,495/9,913 | 7,495/9,913 | 8,01/6,05 | Sí |
| Nannu | 2 | 2 | 4 | 4 | 7,252/9,040 | 19,787/22,051 | 19,787/22,051 | 6,07/5,44 | Sí |
| Nannu | 3 | 2 | 6 | 6 | 19,696/24,359 | 34,323/38,796 | 34,323/38,796 | 5,24/4,64 | Sí |
| Nannu | 5 | 2 | 10 | 10 | 35,041/34,138 | 56,699/63,498 | 56,699/63,498 | 5,29/4,72 | No |
| Dan Sparks | 1 | 2 | 2 | 2 | 8,172/9,074 | 8,172/9,074 | 8,172/9,074 | 7,34/6,61 | Sí |
| Dan Sparks | 2 | 2 | 4 | 4 | 7,285/9,859 | 19,916/24,646 | 19,916/24,646 | 6,03/4,87 | Sí |
| Dan Sparks | 3 | 2 | 6 | 6 | 28,048/30,063 | 35,476/39,792 | 35,476/39,792 | 5,07/4,52 | Sí |
| Dan Sparks | 5 | 2 | 10 | 10 | 30,757/39,619 | 60,383/65,299 | 60,383/65,299 | 4,97/4,59 | No |

Los tres pacientes confirmaron **22/22** turnos de la escalera individual, con 22, 22 y 22 hechos esperados respectivamente. El último nivel que pasó dos réplicas fue **3 estudiantes por actor**, de uno en uno en el motor. Para cinco, los máximos por réplica se situaron entre **56,699 y 66,260 s**, con todos los turnos confirmados. El escalón de diez de chat libre se suspendió por latencia. El intervalo estrecho entre el peor p95 de tres y el objetivo explica la recomendación inicial de operación con margen. La figura usa el mayor p95 de las dos réplicas, y las cuatro líneas se leen como LR, Nannu, Dan y objetivo de 40 s en ese orden.

~~~mermaid
xychart-beta
    title "Peor p95 de dos ráfagas por actor"
    x-axis "Estudiantes que preguntan a la vez" [1, 2, 3, 5]
    y-axis "Segundos" 0 --> 75
    line [10.358, 26.623, 39.408, 66.260]
    line [9.913, 22.051, 38.796, 63.498]
    line [9.074, 24.646, 39.792, 65.299]
    line [40, 40, 40, 40]
~~~

Ejecución con el modelo real, dos réplicas por escalón, una fase por actor. Las preguntas se reusaron para comparar intensidad y la historia de una cuenta evolucionó durante el ensayo. [Fases de concurrencia](3%20-%20evidencias%20rendimiento/bruto/concurrencia-real/resumen.jsonl)

El cuello de un mismo actor empieza antes del motor si el worker mantiene el mutex mientras espera el resultado. Para n respuestas parecidas de duración s, la última puede aproximarse a n × s aun cuando la memoria se mantenga plana y el acceso a base resulte rápido. Esa relación sólo sirve como intuición de una fila serial con arranque y servicio homogéneo: aquí el primer turno puede pagar una recarga, y la validez posterior puede cambiar con la historia. La comparación entre actores separa muestras de preguntas de inicio y dolor y utiliza el mismo motor. Si se requiere demostrar que elevar el paralelismo ayuda a LR, hay que mostrar que llegan dos solicitudes LR simultáneamente al motor con orden y aislamiento conservados, o medir un escenario controlado donde el cuello se desplace realmente. La prueba de slots de E10 permite caracterizar al motor sin adjuntarle automáticamente una mejora de ese actor.

### E03 · Concurrencia global de pacientes

El perfil global rota LR, Nannu y Dan. Una prueba de tres estudiantes puede tener una petición por canal, lo que permite tráfico en paralelo hacia el motor aun con un solo slot. Hasta ese punto, que su HTTP se solape mide demanda y que cada canal acepte trabajo mide conectividad. El estado de slot muestra qué se ejecuta a la vez. Los ensayos con evaluador y LR son una mezcla de clases diferente, tratada en E04. Ratear con los tres pacientes en una misma clase de latencia evita sumar tres capacidades individuales como si cada una contara con su propio Qwen.

**Caché por defecto.** La tabla muestra las dos réplicas consecutivas de cada nivel. Los percentiles incluyen todas las respuestas, y en la segunda réplica N=3 corresponden a tres 503 por detención preventiva.

| Caso | N | Réplicas | 201 | Total | p50 s | p95 s | p99 s | 201/min | Pase técnico en réplicas |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Mixto | 2 | 2 | 4 | 4 | 15,954/14,356 | 31,367/30,191 | 31,367/30,191 | 3,83/3,98 | Sí |
| Mixto | 3 | 2 | 3 | 6 | 29,856/4,469 | 44,701/4,480 | 44,701/4,480 | 4,03/0,00 | No |

Dos estudiantes heterogéneos pasaron con 4/4 confirmaciones y p95 máximos de 30,191 a 31,367 s. Con tres, la primera réplica confirmó 3/3 y rebasó la latencia con 44,701 s. En la segunda se activó la regla de memoria. Inferencia llegó a **6846,7 MiB** en muestras consecutivas, por encima de 6.809,6 MiB (95% de 7.168 MiB). El conjunto llegó a **6.886,7 MiB**. Los logs registraron hasta **29 prompts y 3.297,194 MiB** de caché frente a un límite interno por defecto anunciado de **8.192 MiB**. El perfil había acumulado contextos durante aproximadamente 18,1 minutos de trabajo con los tres actores. Ninguna muestra registró swap del proyecto ni OOM. El monitor paró deliberadamente el motor, los 503 quedaron explícitos, y las 88 confirmaciones de la campaña se reconciliaron con la base. [Serie y alarma](3%20-%20evidencias%20rendimiento/bruto/concurrencia-real/recursos.jsonl) · [Caché del runner](3%20-%20evidencias%20rendimiento/bruto/concurrencia-real/inferencia.log) · [Verificación SQLite](3%20-%20evidencias%20rendimiento/bruto/concurrencia-real/integridad.jsonl)

**Caché fijada a 256 MiB.** Tras la parada se recreó sólo el motor con el perfil experimental y se reinició el backend del laboratorio conservando la base. Se crearon intentos 15–19 independientes, empezando con historiales nuevos. Se fijaron además 1 modelo residente y cola de motor de 4. Los logs del runner certifican el límite anunciado de 256 MiB, un máximo observado al final de 228,617 MiB para dos prompts y un slot efectivo. El pico simultáneo del proyecto fue 6.059,6 MiB. Se confirmaron y reconciliaron 22/22 nuevos turnos, todos con el hecho esperado. La primera entrevista vuelve a contar el arranque del perfil de 2.048. Los cambios de historial y estado de caché impiden asignar por resta de tiempos un efecto puro al tamaño de caché.

| N mixto | Réplicas | 201 | p50 s por réplica | p95 y p99 s por réplica | 201/min por réplica |
| ---: | ---: | ---: | --- | --- | --- |
| 1 | 2 | 2/2 | 14,036 / 10,309 | 14,036 / 10,309 | 4,275 / 5,820 |
| 2 | 2 | 4/4 | 7,595 / 13,992 | 20,460 / 23,682 | 5,865 / 5,067 |
| 3 | 2 | 6/6 | 27,229 / 24,635 | 34,577 / 39,420 | 5,206 / 4,566 |
| 5 | 2 | 10/10 | 35,687 / 35,578 | 58,263 / 65,250 | 5,149 / 4,598 |

Tres fue el último escalón funcional repetido con este perfil, a 0,58 s de la meta en la segunda réplica. Cinco llegó a confirmarse completo, y volvió a fallar por latencia. El orden de turnos de los alumnos se obtiene de la combinación de correlación y eventos de slot. La carga no incluye evaluación en esa escalera. Las 22 selecciones exactas corresponden a los oráculos de control anunciados. [Ráfagas](3%20-%20evidencias%20rendimiento/bruto/mixto-cache256/resumen.jsonl) · [Integridad](3%20-%20evidencias%20rendimiento/bruto/mixto-cache256/integridad.jsonl) · [Log de perfil](3%20-%20evidencias%20rendimiento/bruto/mixto-cache256/inferencia.log)


Las voces también pueden reutilizar el mismo proceso de paciente, como las dos voces de Nannu. Por eso una futura prueba con acompañante varía la carga clínica sin suponer un cuarto canal de entrevista. Una prueba de carga uniforme por actor dice poco acerca de una clase que todos deben iniciar por LR. Un perfil complementario debería usar el sesgo de cohortes real y una mezcla de actividades con huecos de reflexión. La capacidad global que se recomienda es la de un presupuesto compartido, con margen para esperar menos, y se distingue de la cantidad de activos en el resto de la aplicación.

### E04 · Evaluador bajo carga

Cinco estudiantes sintéticos comparten LR. Uno completa la medición y el razonamiento y entrega. Otro recién pregunta. Un tercero realiza una medición intermedia, otro envía tres consultas sucesivas y el quinto envía una pregunta compleja sobre antecedentes. La entrega de LR se confirmó HTTP 201 en **0,011 s** y nació con estado pendiente. El motor recibió después la evaluación en 4.096. El runner registró 647 tokens de entrada, unos **22,570 s** de prefill, **590 tokens** de salida y **65,961 s** de decode, unos **8,93 tokens/s**. El estado durable `terminado` se leyó con un ID de evaluación asignado a la misma entrega y estudiante. La primera consulta docente del banco ocurrió a **155,776 s** de la petición de entrega, después de esperar a las restantes entrevistas. El motor terminó aproximadamente 104,0 s después de la confirmación según su timestamp. La transición a durable se encuentra entre ese retorno de trabajo y la lectura que lo confirmó. La lectura docente posterior confirmó que el resultado todavía era un borrador de evaluación, sin publicación.

La traza docente recuperada agregó validación de procedencia. Los cinco criterios aplicables fueron entrevista, valoración, decisiones, evidencias e hipótesis. El borrador dio acierto en tres, omisión en decisiones y error en hipótesis. Sus citas usaron sólo los dos IDs del turno y la medición que figuran en la entrega. La entrevista y la valoración citaron sus registros respectivos. El escenario había omitido una orden, por lo que la omisión en decisiones tiene anclaje en la actividad. El juicio sobre hipótesis requiere anotación docente y se mantiene separado del éxito técnico. El tiempo de motor que informó esa traza fue 103,903 s, incluidos 15,361 s en la fase de carga informada. [Detalle de evaluación](3%20-%20evidencias%20rendimiento/bruto/resultado-evaluacion/evaluacion.jsonl)

| Paso o operación | Latencia o resultado |
| --- | --- |
| Medición del estudiante que entrega | 201 |
| Razonamiento y entrega | 200 y 201 |
| Evaluación en runner | 647 tokens entrada, 590 salida, ~88,53 s de prefill más decode |
| Entrega → detección docente | 155,776 s, estado terminado en la primera lectura |
| Pregunta compleja que ganó turno antes de evaluación | 10,202 s |
| Estudiante que empezaba | 117,568 s |
| Estudiante de actividad intermedia | 125,059 s |
| Estudiante frecuente, consulta inicial | 132,708 s |
| Estudiante frecuente, consultas siguientes | 10,172 s y 12,870 s |
| Goodput técnico en la ventana | 6/6, 2,311 turnos por minuto |
| Coherencia de controles de entrevista | 6/6 selecciones de hecho esperadas |
| Autorización cruzada | 20/20 negativas 403 |

El p95 de entrevista de 132,708 s supera el objetivo de 40 s en una muestra de seis. Tres turnos tardaron más de 100 s. Este perfil sí supera la meta de tiempo del trabajo de evaluación porque se leyó terminado antes de 240 s. En los logs se observa la secuencia 2.048 → 4.096 → 2.048 y KV anunciada 64 → 128 → 64 MiB. La traza de una de las entrevistas sorteadas después del comienzo de la evaluación reporta `carga_modelo_ns` cerca de **99,198 s**. Ese valor corresponde a lo que el motor incluyó en su fase de carga en presencia de espera y cambio de perfil. Interpretarlo como 99 s de lectura física del GGUF sería incompatible con la evidencia de otras recargas y el detalle del log. La duración total interna de aquella entrevista fue ~107,361 s, mientras los HTTP posteriores siguieron acumulando espera antes de consultar motor.

El punto crítico combina dos colas. El actor LR deja un turno en el canal. Si el motor recibe una evaluación y cambia a 4.096, un siguiente chat LR queda expuesto a espera y recarga. Mientras ese segundo chat conserva el canal, algunos HTTP LR reciben tiempo de servicio de otros turnos en su latencia. El filtro de latencia interactiva así falla aun cuando SQLite confirma todas las filas y la inferencia no agota RAM. Intercalar evaluaciones cuando la cola de entrevista está vacía mitigaría ciertos casos. Una evaluación que ya empezó sigue ocupando el slot durante su decode completo, de modo que una reserva temporal o un destino aparte son condiciones que necesitarían validación para proteger una meta estricta. [Entradas de mezcla](3%20-%20evidencias%20rendimiento/bruto/mezcla/mezcla.jsonl) · [Consulta docente](3%20-%20evidencias%20rendimiento/bruto/mezcla/evaluacion-docente.jsonl) · [Log Ollama de mezcla](3%20-%20evidencias%20rendimiento/bruto/mezcla/inferencia.log)

### E05 · Saturación de contexto

La prueba de aplicación alterna una breve general, una alusión ambigua, repetición del mismo criterio, una entrada cerca del máximo de caracteres y una entrada por encima de dicho límite. Los marcadores se añaden antes de enviar. El banco registra cuerpo de error, procedencia y latencia, de modo que es posible ver si el servidor rechaza un tamaño antes de conectar con el motor. El ensayo directo modifica palabras sintéticas y `num_ctx` y registra TTFT, contadores, tiempos y fin. Se mantiene una finalidad neutral y se analiza el log de truncamiento. El ensayo directo indaga presupuesto del runner y la ruta de aplicación indaga comportamiento ante controles clínicos y de tamaño. Ambas medidas se complementan.

**Aplicación.** Dos preguntas de control ambiguas devolvieron 503 y dos que explicitan cronología conservaron `lr-inicio`. Una pregunta de 980 caracteres tardó 44,789 s con un sólo estudiante. La entrada por encima de 1.000 caracteres se rechazó en la aplicación. Se excluye esa negativa esperada al valorar turnos elegibles.

| Entrada | Caracteres con marcador | HTTP | Pared s | Hecho publicado |
| --- | ---: | ---: | ---: | --- |
| Breve general | 22 | 503 | 16,242 | — |
| Alusión ambigua | 42 | 503 | 17,669 | — |
| Repetición de criterio | 745 | 201 | 20,935 | lr-inicio |
| Cercana al límite de caracteres | 980 | 201 | 44,789 | lr-inicio |
| Excede el límite de caracteres | 1236 | 422 | 0,003 | — |

El p95 de la tanda exploratoria completa fue 44,789 s, y ambos turnos confirmados se conservan. La tasa de hechos exigida para entrevistas de control se calculó en la escalera de preguntas claras. E05 muestra deliberadamente cómo cambia al incluir ambigüedad y longitud alta. La meta de 40 s requiere identificar estas clases incluso al admitir un usuario único. Los rechazos de las dos preguntas ambiguas quedaron registrados por el control `seleccion_lr_rechazada` del backend. [Trazas de selección rechazada](3%20-%20evidencias%20rendimiento/bruto/resultado-evaluacion/contexto-rechazos.jsonl) [Respuestas brutas](3%20-%20evidencias%20rendimiento/bruto/contexto/turnos.jsonl)

**Motor directo.** Se midió TTFT con streaming hasta el primer fragmento de contenido. Las fases del motor proceden de la respuesta final. Los prompts directos contienen un control neutral, con el mismo número de símbolos y longitud similar en los dos casos grandes.

| Caso | Símbolos/palabras | ctx | Hilos | HTTP | Pared s | TTFT s | Entrada | Salida | Carga s | Prefill s | Decode t/s |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| contexto-0 | 0 | 2048 | default | 200 | 4,220 | 1,813 | 43 | 24 | 0,001 | 1,659 | 9,970 |
| contexto-1 | 760 | 2048 | default | 200 | 36,709 | 34,137 | 1026 | 24 | 0,002 | 34,043 | 9,334 |
| contexto-2 | 760 | 4096 | default | 200 | 81,560 | 78,091 | 2050 | 24 | 5,342 | 72,729 | 6,916 |
| contexto-3 | 0 | 2048 | 2 | 200 | 12,923 | 9,235 | 43 | 24 | 6,386 | 2,844 | 6,508 |
| contexto-4 | 0 | 2048 | 4 | 200 | 9,385 | 6,895 | 43 | 24 | 5,343 | 1,547 | 9,638 |
| contexto-5 | 0 | 2048 | default | 200 | 9,401 | 6,989 | 43 | 24 | 5,323 | 1,661 | 9,949 |

El log informó **4.603 tokens antes del recorte** y conservó 1.026 a 2.048 de contexto y 2.050 a 4.096. En ambos casos hubo HTTP 200. El contexto mayor conservó el doble de tokens aproximados y elevó el prefill a 72,729 s. La prueba no limita la investigación a entradas que cabrían como pregunta normal del producto. Sirve para observar la frontera del motor cuando el prompt ensamblado la supera. La palabra sintética fragmenta mucho más que una palabra natural y la cantidad es un parámetro de creación, no una estimación de tokens.

Dos y cuatro hilos registraron 6,508 y 9,638 tokens/s de decode en un control breve. Ambas solicitudes pagaron recarga y el orden fue fijo. El resultado orienta mantener cuatro hilos efectivos, con una comparación por pares aleatoria y repetida todavía necesaria para recomendar forzar ese parámetro de modo permanente. Para el piloto de 8 GiB conviene conservar los tamaños de contexto ya declarados por la aplicación mientras se instrumenta el presupuesto en tokens. Aumentarlo requiere reevaluar pertinencia, prefill, slots y presupuestos. [Respuestas directas](3%20-%20evidencias%20rendimiento/bruto/contexto/motor.jsonl) · [Alertas de recorte](3%20-%20evidencias%20rendimiento/bruto/contexto/inferencia.log)

El límite de caracteres comprueba la petición individual de estudiante. El límite de tokenización se aplica al prompt final que incluye serialización JSON, instrucciones, IDs de hechos, alusión e intercambios recientes. Dos preguntas de 990 caracteres pueden producir consumos muy distintos si contienen español común, códigos fragmentados o repetición atípica. Un prefijo recortado podría conservar los últimos caracteres y dejar afuera la intención inicial. El resultado estructurado seguiría teniendo una forma JSON válida, por eso hay que instrumentar recorte y validar el hecho recuperado contra un oráculo. El antecedente del primer informe registró un prompt estimado en 2.911 y un recorte a 1.026 con slot de 2.048. Ese caso histórico se generó en camino directo con tres filas sintetizadas. En una entrevista normal la tasa de truncamiento se estima recién al tener una muestra de historiales reales sintéticos persistidos que cubra diversas longitudes.

### E06 · Saturación, duplicados y ráfagas

La campaña usa micro-ráfagas en los escalones de E02/E03 y una carrera controlada con dos solicitudes idénticas para un solo intento. En el primer ensayo de recuperación, ambas salieron juntas. Una devolvió 202, que representa operación pendiente, y la otra 201 al confirmar. El intercambio tomó 0,023 s y 9,833 s respectivamente. El reenvío posterior de la misma clave devolvió HTTP 200, mientras que cambiar el contenido conservando esa clave produjo 409. La reconciliación halló la fila confirmada y sólo una operación nueva en esa carrera. El pico HTTP fue dos y eso representó dos observadores de la misma operación. Contarlos como dos inferencias habría alterado tanto la métrica de carga como el juicio de idempotencia. [Turnos y duplicación](3%20-%20evidencias%20rendimiento/bruto/recuperacion/turnos.jsonl)

La definición de oferta de trabajo debe distinguir reenvío simultáneo con la misma clave, clave nueva con intención idéntica y edición con clave anterior. El primero permite obtener el estado de una operación existente. La segunda categoría puede iniciar trabajo y entrar en conflicto de revisión. La tercera indica un error del cliente que no se soluciona esperando más. El cliente puede recibir un error de red después de una confirmación; la estrategia de recuperación tiene que preservar clave e intención para interrogar el estado anterior. La asignación de IDs es parte de la medición, porque un total de respuestas 201 sin mirar IDs no detectaría una operación aplicada dos veces. Se mantiene el ensayo de llegada constante y cola acotada como dimensión distinta del gran número de pestañas abiertas.

**Lecturas concurrentes.** Se completaron dos réplicas en todos los niveles hasta 100. Se crearon cuentas e intentos sintéticos, se abrieron sesiones y cada barrera envió una consulta autenticada a su vista, repartida entre los tres casos. El criterio previo para esta prueba fue p95 ≤1 s, todos 200 y cero cruces. El endpoint lee SQLite sin chat. La escalera terminó con 622/622 HTTP 200 y 622 IDs de intento coincidentes. Las dos réplicas de 100 tuvieron p95 de 438 y 384 ms.

| N de sesiones activas en lectura | HTTP 200 / total | p95 ms de las dos réplicas | IDs verificados |
| ---: | ---: | --- | ---: |
| 1 | 2/2 | 4 / 3 | 2 |
| 2 | 4/4 | 5 / 4 | 4 |
| 3 | 6/6 | 11 / 11 | 6 |
| 5 | 10/10 | 23 / 21 | 10 |
| 10 | 20/20 | 69 / 73 | 20 |
| 15 | 30/30 | 124 / 89 | 30 |
| 20 | 40/40 | 143 / 95 | 40 |
| 30 | 60/60 | 179 / 128 | 60 |
| 50 | 100/100 | 267 / 191 | 100 |
| 75 | 150/150 | 357 / 267 | 150 |
| 100 | 200/200 | 438 / 384 | 200 |

Los cuerpos se leyeron de la interfaz en todos los casos y se registró su ID de intento. Esta población verifica capacidad de sesión y lectura. La frecuencia de chat libre y el tamaño de las ráfagas determinan el presupuesto de inferencia. [Criterio de lecturas](3%20-%20evidencias%20rendimiento/criterios-lecturas.md) · [Ráfagas](3%20-%20evidencias%20rendimiento/bruto/conectados/escalera.jsonl) · [Lecturas individuales](3%20-%20evidencias%20rendimiento/bruto/conectados/lecturas.jsonl)

El control de admisión de §7 E10 efectuó seis llegadas idénticas en clase, con un puesto activo y dos plazas pendientes. Admitió tres y rechazó inmediatamente tres de forma local. Las admitidas se ejecutaron con Qwen real y quedaron completadas con HTTP 200 del motor. Las esperas de despacho fueron aproximadamente 0,000, 4,217 y 8,449 s. El control ejemplifica el efecto del límite de cola incluso cuando no cambia la velocidad de generación. Un límite duro requiere además verificar si las dos plazas adicionales caben en el plazo clínico cuando cada turno tarda más que el prompt directo de control. [Registro de admisión](3%20-%20evidencias%20rendimiento/bruto/perfil-1/admision.jsonl)

### E07 · Resistencia e inactividad

El banco de resistencia realiza turnos elegibles de LR con preguntas de cronología y antecedentes alternadas y una pausa declarada. Cuenta toda la ventana y conserva puntos de progreso, memoria, swap, PSS y CPU. El control representa un actor en uso continuo y cambios de prefijo acotados, mientras que una clase con alternancia de voces y evaluación incluiría otro patrón de cambios de perfil y de estados de prompt. El horizonte de 15 minutos detecta tendencias de primera hora, sin proporcionar por sí mismo un certificado para 30 o 60. Un aumento de memoria anónima que baja al descargar el runner se diferencia de pérdida de memoria retenida por el backend después de reposo. También se distingue el caso de páginas de archivo que permanecen tras descarga.

Durante la segunda ventana apareció un cambio de régimen. A partir de ~25,6 minutos se observaron varios turnos de 27–29 s, con tiempo casi íntegro dentro del motor y carga del modelo de unos milisegundos. La toma de diagnóstico a los 30 min mostró el anfitrión descargando batería y un máximo de CPU anunciado de 2.500 MHz, frente a 4.500 MHz en el inventario inicial. Al mismo tiempo bajó la temperatura de paquete y CPU de cgroup siguió consumiendo ~3,5 núcleos equivalentes, con cero períodos de throttling de cuota. Esta evidencia es compatible con sensibilidad al régimen energético y de frecuencia. La telemetría de alimentación comenzó tras detectar el cambio, así que su transición exacta y una prueba contrafactual con alimentación estable quedan pendientes. Se incorporó una parada preventiva al 12% en descarga para reservar energía al anfitrión y preservar las confirmaciones. [Serie de alimentación](3%20-%20evidencias%20rendimiento/bruto/energia-resistencia.csv)

**Serie inicial LR, con transición a batería.** El horizonte planificado era de 60 min. Los cortes de 15 y 30 se completaron. A los **35,44 min de telemetría de carga** se detuvo preventivamente la ejecución con un 12% de batería y sin conexión de red eléctrica. Se preservaron **97 turnos con HTTP 201, 97 hechos esperados y cero cruces**. La reconciliación encontró las 97 filas y un turno adicional confirmado por el backend, sin respuesta capturada tras el corte del cliente. Se conservó su orden 98, identidad de intento y operación. Los chequeos de integridad y claves foráneas terminaron correctamente. [Guardia de energía](3%20-%20evidencias%20rendimiento/bruto/energia-parada.txt) · [Reconciliación](3%20-%20evidencias%20rendimiento/bruto/resistencia-3600/reconciliacion-final.json)

| Ventana de admisión | HTTP 201 observados | p50 s | p95 s | p99 s | Confirmados/min | Pico conjunto MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0–15 min | 47 | 15,609 | 16,804 | 16,893 | 3,106 | 3816,9 |
| 0–30 min | 88 | 15,654 | 27,976 | 29,477 | 2,897 | 3845,4 |
| Hasta la parada | 97 | 15,744 | 28,532 | 29,477 | 2,767 | 3845,4 |

Los cortes agrupan solicitudes iniciadas antes del plazo y admiten que su respuesta drene después. La tasa divide confirmados por pared hasta la última confirmación en ese corte, con pausas de reflexión incluidas. Por ventanas no acumuladas, las primeras 47 confirmaciones tuvieron p95 de 16,804 s, las siguientes 41 de 29,035 s y las últimas nueve de 28,532 s. En la misma secuencia el pico de memoria del proyecto fue de ~3,76 GiB y el contenedor de inferencia utilizó de media ~3,35 CPUs lógicas. Cero bytes de swap del proyecto y cero eventos OOM. [Cortes y ventanas](3%20-%20evidencias%20rendimiento/resistencia.json) · [Detalle del ensayo](3%20-%20evidencias%20rendimiento/bruto/resistencia-3600/turnos.jsonl)

**Reanudación con alimentación externa.** Después de conectar el cargador se reinició una ventana de resistencia con un estudiante activo por fase y rotación por actor. La primera configuración sin cuota de CPU alcanzó 92 °C durante el primer turno. Se probó asignar CPU 8–11 con cuota de tres. El runner eligió automáticamente doce hilos y los contadores de Docker registraron 1.399 períodos con throttling de 1.495, con más de 81 s de observación en esa fase sin confirmación capturada. Se interrumpió esa variante para diagnosticar los hilos. Cuatro hilos explícitos con afinidad a CPU 8, 9, 12 y 13 llegaron a 93 °C en el primer turno. La opción final usó dos hilos explícitos con CPU 8 y 12, cuota de dos CPUs, mismo Qwen, 8 GiB y caché de 256 MiB. Se verificaron el `cpuset.cpus.effective`, la cuota y el número real de hilos en el runner. [Arranque conectado](3%20-%20evidencias%20rendimiento/bruto/resistencia-ac-3600/recursos.jsonl) · [Control de 12 hilos automáticos](3%20-%20evidencias%20rendimiento/bruto/resistencia-ac-ef/inferencia.log) · [Control de 4 hilos](3%20-%20evidencias%20rendimiento/bruto/resistencia-ac4/recursos.jsonl) · [Configuración de 2 hilos](3%20-%20evidencias%20rendimiento/configuracion/cpu-eficiencia-2h.yaml) · [Selección de hilos en Ollama](https://github.com/ollama/ollama/blob/v0.40.5/llm/llama_server.go#L407)

Con dos hilos, se confirmaron **14/14** turnos recibidos de Nannu y el turno siguiente obtuvo 503 por la detención del motor a los **10,71 min**, al alcanzar nuevamente 92 °C. La p95 del tramo fue **80,101 s**, y el tiempo del componente de carga del modelo de ese turno largo fue ~0,002 s. El pico del proyecto fue **3.829,0 MiB**. La matriz de contadores registró cero swap del grupo y cero OOM. Los 14 turnos confirmados fueron reconciliados. El límite de temperatura y el p95, ambos fuera de sus metas, cortaron esta configuración como candidata al piloto. El siguiente ensayo redujo el ritmo de llegada bajo una condición energética distinta.

| Corte Nannu conectado en 2 hilos | Confirmados | p50 s | p95 s |
| ---: | ---: | ---: | ---: |
| 1 | 1/1 | 23,657 | 23,657 |
| 5 | 5/5 | 32,121 | 39,483 |
| 10 | 10/10 | 38,548 | 80,101 |

Los perfiles anteriores al ensayo pausado no completaron el horizonte de 60 minutos. La primera serie mantuvo capacidad funcional para LR durante 35,44 min, mientras que la réplica AC con dos hilos sólo sostuvo una fase breve, con 14 confirmaciones de Nannu antes del disparo térmico. La siguiente serie retoma el mismo intento de Nannu y usa un patrón distinto de llegadas, por lo que su medición debe leerse con condiciones propias. [Ráfaga sostenida AC y guardia](3%20-%20evidencias%20rendimiento/bruto/resistencia-ac2/resumen.jsonl) · [Integridad](3%20-%20evidencias%20rendimiento/bruto/resistencia-ac2/integridad.jsonl) · [Banco enlazado](3%20-%20evidencias%20rendimiento/banco/resistencia_continua.py)

**Ensayo con reflexión y admisión térmica.** Al retomar el trabajo, el host estaba en batería al 100% y frío. El presupuesto de 8 GiB, el slot único y la caché de 256 MiB se conservaron. Ollama se fijó en cuatro hilos, con el conjunto de CPUs del host disponible dentro del cgroup y la política energética del portátil observada desde fuera. Se eligieron al menos 12 s de reflexión entre turnos, una condición de 65 °C o menos antes de cada despacho y la misma guarda de 92 °C. La medición parte de un único estudiante con turno activo por fase. Primero se completó el caso Nannu 15–50, después Dan 1–50 y luego LR. Se registraron las fronteras de la sesión y el estado de alimentación del equipo por muestras. [Reglas archivadas](3%20-%20evidencias%20rendimiento/criterios-pausa.md) · [Perfil de CPU](3%20-%20evidencias%20rendimiento/configuracion/cpu-bateria.yaml) · [Banco de carga espaciada](3%20-%20evidencias%20rendimiento/banco/resistencia_pausada.py)

Se completó una **hora continua** con drenado del último turno a los 3.609,243 s. Los **137/137** turnos nuevos seleccionaron el hecho esperado. La conciliación encontró 137 confirmaciones nuevas y 151 filas totales, que incluyen las 14 del intento retomado. Cero cruces, pérdidas, OOM, swap o alarmas. El pico de proyecto fue 6.364,1 MiB y la temperatura máxima 61 °C. Los despachos se iniciaron a 52 °C o menos. La batería pasó de 100% a 53%. Es una medición con reflexión y un único turno activo, bajo alimentación por batería y con CPU en cuatro hilos. La selección del presupuesto de memoria sigue siendo válida como techo mientras que la conclusión térmica depende del perfil de uso y de alimentación.

| Corte programado, min | HTTP 201 | p50 s | p95 s | p99 s | Confirmados/min con reflexión |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 15 | 35/35 | 14,212 | 15,187 | 21,521 | 2,334 |
| 30 | 69/69 | 14,413 | 15,907 | 21,521 | 2,310 |
| 60 | 137/137 | 14,605 | 16,250 | 16,903 | 2,277 |

Durante el ensayo, los subtotales fueron 36 Nannu, 50 Dan y 51 LR. La serie cubrió los casos de historia y referencia planificados y conservó el presupuesto de potencia y el digest. LR volvió a llegar a 50 en su intento del control de una hora. La tasa de 2,277 confirmaciones/min se calcula con las pausas, no sólo sobre tiempo de motor. El p95 de servicio se mantuvo por debajo de 17 s en cada corte. [Resumen y calidad](3%20-%20evidencias%20rendimiento/resistencia-pausada.json) · [Recursos y temperatura](3%20-%20evidencias%20rendimiento/bruto/resistencia-pausada/recursos.jsonl) · [Integridad](3%20-%20evidencias%20rendimiento/bruto/resistencia-pausada/integridad.jsonl)

En los 30 s de reposo quedó un runner residente de Qwen y `size_vram=0`. Una orden de descarga explícita devolvió `done_reason=unload` en HTTP 200 y el inventario posterior quedó vacío. En las últimas cinco muestras del reposo la memoria anónima media del cgroup de inferencia fue 3.689,5 MiB y después de la orden quedó en 15,6 MiB. El archivo se mantuvo en 2.402,7 MiB en ambos cortes. Eso separa de forma empírica la memoria privada del runner de las páginas de archivo que siguen cobradas al grupo. El plazo natural de diez minutos quedó fuera de ese control de inactividad. [Inventarios antes y después de la descarga](3%20-%20evidencias%20rendimiento/bruto/resistencia-pausada/reposo.jsonl)

**Dos estudiantes activos durante 15 minutos.** Después de verificar y cerrar la hora, se retomó la pila con dos intentos nuevos, LR y Dan, y el mismo presupuesto. La oferta fue cerrada, con 35 s de reflexión para LR y 50 s para Dan. La puerta experimental deja una inferencia activa a la vez, al menos cuatro segundos entre un fin y el siguiente despacho y temperatura inicial ≤65 °C. Se midió la latencia desde la llegada a la puerta, con la espera incluida. Hubo un máximo de un turno pendiente. No se despachó evaluación en este tramo. [Criterios previos](3%20-%20evidencias%20rendimiento/criterios-dos-activos.md) · [Banco de dos alumnos](3%20-%20evidencias%20rendimiento/banco/dos_activos.py)

| Participantes | Confirmaciones y hechos | p50 / p95 / p99 de llegada a fin | p50 / p95 / p99 de espera | Tasa en ventana |
| --- | --- | --- | --- | --- |
| 2, LR y Dan | 29/29, 29 hechos esperados | 15,403 / 30,526 / 30,651 s | 0,001 / 16,384 / 16,691 s | 1,933 turnos/min en 900 s |

LR recibió 15 confirmaciones y Dan 14. El peor tiempo de respuesta fue 30,651 s en LR y 17,771 s en Dan. Los ritmos distintos forman parte de la oferta del ensayo. Ambas personas recibieron cada turno admitido y conservaron sus asociaciones. El proyecto registró un pico de 4.785,6 MiB, máxima de 61 °C, swap cero y cero OOM. La batería pasó de 52% a 42%, y todas las 29 filas aparecieron en el intento esperado. Este resultado establece un punto funcional sostenido para dos estudiantes bajo esa cadencia y una duración preliminar. El goodput refleja sus tiempos de reflexión, que son más largos que los del ciclo individual de 12 s. [Salida y tiempo de cola](3%20-%20evidencias%20rendimiento/bruto/dos-activos/dos-activos.jsonl) · [CSV de admisión](3%20-%20evidencias%20rendimiento/admisiones.csv) · [Integridad](3%20-%20evidencias%20rendimiento/bruto/dos-activos/integridad.jsonl)



Los cortes por cantidad de turnos del LR de la serie inicial muestran continuidad más allá de 50 y preservación del oráculo bajo dos temas alternados.

| Corte LR | 201 | Hechos exactos | Mediana s | Máx. s | Pared acumulada s |
| --- | --- | --- | --- | --- | --- |
| 1 | 1 | 1 | 13,334 | 13,334 | 13,334 |
| 5 | 5 | 5 | 13,334 | 15,683 | 84,444 |
| 10 | 10 | 10 | 15,394 | 16,661 | 182,660 |
| 20 | 20 | 20 | 15,473 | 16,843 | 379,426 |
| 30 | 30 | 30 | 15,618 | 16,843 | 576,104 |
| 50 | 50 | 50 | 15,640 | 16,893 | 968,600 |

~~~mermaid
xychart-beta
    title "p95 acumulado de la resistencia LR"
    x-axis "Corte de admisión en minutos" ["15", "30", "35,44"]
    y-axis "Segundos" 0 --> 45
    bar [16.804, 27.976, 28.532]
    line [40, 40, 40]
~~~


Una prueba de resistencia con reflexión diferente por estudiante puede diseñarse sobre el mismo banco conservando un semáforo real de admisión. Lo esencial es no continuar lanzando trabajo después de la hora límite mientras quedan otros requests, y contabilizar el drenado. La tasa de servicio sólo resulta sostenible si el backlog no crece y si las latencias en la mitad final siguen dentro de la meta. Para esa comparación conviene inspeccionar las medianas y el porcentaje de tiempo por encima de umbral de memoria, por tercios de la corrida. La demanda estimada es una unidad de planificación para futuras pruebas. Un período largo con un patrón repetido que más tarde se sustituye por prompts muy distintos cambia su coste de prefijo y memoria.

### E08 · Aislamiento extremo

Los roles de la mezcla ejercen cinco estados de uso de LR. La barrera configurada para cinco participantes incluye una entrega, un primer turno, una medición intermedia, una serie de preguntas y una pregunta compleja. Se constataron 20 negativas 403 al recorrer todos los pares ordenados de intentos diferentes. Se examinan pregunta, resultado y traza docente para marcadores ajenos. Todos los turnos confirmados en la mezcla quedaron reconciliados con el intento propio. El evaluador mantuvo la asociación de entrega e identidad en la lectura docente. El conjunto combina control de acceso a la ruta, contenido visible, vista de operación y persistencia. Es una muestra útil para detectar un cruce reproducible y carece de la diversidad necesaria para acreditar toda una cohorte y todas las condiciones de recuperación. [Resultado de la mezcla](3%20-%20evidencias%20rendimiento/bruto/mezcla/integridad.jsonl)

La correlación comprende estudiante sintético, intento, actor, clave de idempotencia y `operacion_id` de la traza. El marcador exclusivo se introduce dentro de pregunta, de modo que un historial construido con filas del otro intento quedaría expuesto por sus tokens o por el registro del payload. Validar la salida del actor no basta para verificar aislamiento si el motor devuelve sólo un ID de hecho que podría ser perfectamente correcto para ambos casos. Examinar el payload ofrece una superficie más informativa. Cuando la salida clínica es literal o renderizada desde hechos, una filtración de contexto podría pasar inadvertida en el texto final. Por eso se examina además `intercambios_confirmados`. El cotejo de autorización y asociación de evaluación es independiente del prompt.

La capacidad de aislamiento observada también depende de reclutamiento. Los marcadores se generaron sintéticamente y las cuentas se construyeron bajo reglas de roles. Dos casos de los mismos recursos aprobados pueden compartir un texto canónico legítimo. Una coincidencia de frase canónica sin marcador ajeno no constituye cruce. Un marcador ajeno en la traza de otra sesión sí sería una evidencia directa que obliga a investigar, aun sin aparecer en respuesta que ve el estudiante. Una prueba futura pertinente debe agregar reanudación, otra voz, distinta etapa clínica, reenvío y cancelación en el calendario de cinco estudiantes. Las comparaciones se reportarían con subtotales para identificar qué frontera del sistema produjo el cruce.

### E09 · Fallos y recuperación

Se detiene el contenedor del motor en el proyecto de laboratorio, se solicita un turno válido y se vuelve a iniciar el motor. El fallo de disponibilidad devolvió 503. El primer intento de automatización exploró el puerto dinámico anterior después del reinicio y su comprobación local no leyó un objeto `models`. El cliente experimental se corrigió para consultar de nuevo la publicación del motor antes de verificar el digest y volver a medir. Este error afectó al banco y la primera serie de recuperación quedó parcial. El caso de duplicados anterior a ese corte quedó registrado y se verificó en SQLite. El volumen Docker original y los datos de aplicación no participaron.

La réplica corregida confirmó el reintento con la misma clave después de la caída. El reinicio del backend conservó la vista anterior y posterior, ambas 200, incluida la nueva confirmación. El estado de arranque comprobó de nuevo el digest fijado. Se preservó la base en el mismo volumen experimental durante los reinicios.

| Paso de recuperación | HTTP | Pared s |
| --- | ---: | ---: |
| Concurrencia con la misma clave | 202 | 0,023 |
| Concurrencia con la misma clave | 201 | 12,208 |
| Misma clave tras confirmar | 200 | 0,004 |
| Misma clave con contenido distinto | 409 | 0,003 |
| Ollama detenido | 503 | 5,054 |
| Ollama recuperado y misma clave | 201 | 20,736 |

La recuperación práctica muestra dos fronteras. La sesión e intento duran más que los procesos Docker. La reserva liberada luego de una indisponibilidad deja repetir el intento de operación con la misma clave. Las pruebas de corte de conexión cliente se evalúan aparte porque pueden conservar una toma viva y responder 202. [Reinicio y recuperación](3%20-%20evidencias%20rendimiento/bruto/recuperacion-completa/recuperacion.jsonl) · [Turnos de recovery](3%20-%20evidencias%20rendimiento/bruto/recuperacion-completa/turnos.jsonl)

En un control adicional, se cerró el socket después de un timeout de lectura de 300 ms. El reenvío inmediato obtuvo 202 y el reenvío final 200 a los 14,337 s, con el mismo `operacion_id` y un identificador de turno. El primer cliente quedó desconectado mientras el servidor completaba trabajo visible para la siguiente petición. El recuento textual de la vista incluyó referencias pedagógicas. El control posterior de SQLite verificó exactamente una fila de turno y una operación con la clave y el intento correspondientes. [Confirmación durable](3%20-%20evidencias%20rendimiento/bruto/timeout-cliente/durable.json) [Timeout de cliente](3%20-%20evidencias%20rendimiento/bruto/timeout-cliente/desconexion.jsonl)

Un test de desconexión durante un turno costoso debe capturar tres hechos. Primero, que la reserva se creó antes de cerrar el socket. Segundo, que la operación brindó una respuesta terminal o quedó recuperable después del cierre. Tercero, que un reintento con la misma clave recuperó el resultado o ejecutó el trabajo una sola vez. Un timeout del consumidor puede coexistir con inferencia que continúa, sobre todo si el sistema decide completar y conservar el trabajo. En un corte de contenedor pueden perderse colas en memoria y seguir presentes entradas de SQLite. Validar el número y pertenencia de las confirmaciones brinda un control fuerte para ese escenario, distinto de validar si el runner quedó caliente después del nuevo proceso.

### E10 · Configuraciones y admisión

Los perfiles fijan explícitamente un máximo de uno, dos o cuatro cupos solicitados a Ollama, con un modelo residente permitido y caché de prompts de 256 MiB mediante el argumento de llama.cpp. El máximo de cola del motor se fija en cuatro. El contexto de diagnóstico directo es 2.048, salida hasta 24 tokens, CPU y keep alive de diez minutos. Se compara la misma oferta de cuatro prompts distintos en dos tandas por perfil. El slot efectivo se consulta en log porque una restricción del motor o tipo de modelo puede reducir el paralelismo pedido. No se trasladan las cifras de latencia directa a turnos clínicos: las entradas directas son más pequeñas y omiten historia, autorización y validación.

| Cupos solicitados | Slots activos máximos | HTTP / ofrecidos | Pared de ráfaga 1 / 2, s | KV en 2048 | RAM inferencia media / pico, MiB |
| ---: | ---: | --- | --- | --- | --- |
| 1 | 1 | 8/8 | 17,242 / 16,739 | 64 MiB | 3459,1 / 3704,5 |
| 2 | 1 | 8/8 | 17,755 / 17,271 | 64 MiB | 3409,2 / 3702,2 |
| 4 | 1 | 8/8 | 17,247 / 17,034 | 64 MiB | 3400,9 / 3702,4 |

La comparación encontró una restricción del motor de la versión fijada. Ollama 0.40.5 aceptó las variables de entorno del contenedor, registró que `qwen35` se carga con paralelismo uno y lanzó el runner con `n_slots = 1` también en los perfiles de dos y cuatro. El código fuente de esa versión limita el paralelismo para esta familia antes de iniciar el runner. El máximo solapamiento observado fue uno en los tres perfiles. En la primera tanda del perfil de un cupo, los TTFT escalonados fueron 1,844, 6,171, 10,447 y 14,759 s. Su tasa de decode fue 9,54–9,71 t/s por solicitud. Los cuatro prompts llegaron juntos pero el inicio de generación esperó su turno. El contraste prueba la reducción de cupos de esa combinación de motor y arquitectura. Medir beneficio real de dos slots exige un runtime que los habilite para ese modelo y revalidación de RAM, aislamiento y clima térmico. [Limitación de Ollama 0.40.5](https://github.com/ollama/ollama/blob/v0.40.5/server/sched.go#L515) · [Respuestas y fases](3%20-%20evidencias%20rendimiento/motor.csv) · [Tareas de runner](3%20-%20evidencias%20rendimiento/runner-intervalos.csv)

Un control local con un permiso ejecutor y dos pendientes, cuando se pasa por el motor real, caracteriza la admisión y su coste. Tiene una barrera de seis pedidos y conserva rechazo local, llegada, despacho y respuesta. La reducción de cola se obtiene rechazando oferta por encima de la admitida, por lo que se reportan aceptadas y rechazadas respecto de las seis. Su función es demostrar cómo backpressure cambia la espera de lo admitido, y no determinar un porcentaje de rechazo aceptable en sesiones docentes. Probar Round Robin o prioridades exige diferentes clases, largos sojourn de evaluación y distribución de llegadas. El informe anterior tiene ese control de mecanismo por simulación. Su resultado es material para definir ensayos posteriores con Qwen real y no una tasa observada aquí.

## 8. Análisis de memoria y CPU

### 8.1 Qué se carga y a quién se cobra

El modelo pesa más de tres mil millones de bytes según el inventario de Ollama, pero ese valor representa capas de modelo y componentes. El proceso también necesita buffers anónimos, pilas, estructuras del runtime y estados para atención y recurrencia. Parte de los pesos puede mapearse como archivo. Los cgroups contabilizan memoria privada y páginas de archivo siguiendo reglas del kernel. Las páginas mapeadas también cuentan en PSS según cuántos procesos las comparten. Sumar PSS de Ollama y el archivo de modelo produciría doble conteo. Sumar memoria en almacenamiento con RAM presupuestada también. Para evaluar si el límite de 7.168 MiB se acerca se considera primero `memory.current` y su techo, luego el desglose y las señales de reclamo y los eventos.

En el arranque Docker con límite se declaró CPU como dispositivo. La comprobación cruzada de inventario y cgroup muestra que Ollama conoce el entorno restringido. El runner cargó KV en CPU. Los perfiles con cambio a 4.096 tuvieron el doble de KV estática registrada que el perfil de 2.048 en un cupo. Esa cifra excluye el estado recurrente y la caché de prompts. En el log aparece el tamaño de buffer persistente de 64 MiB de KV para 2.048 y el de 128 MiB para 4.096. Al cambiar slots, un aumento de KV no traduce por sí mismo todo el aumento de RAM. La fase de inicialización puede asignar buffers por contexto agregado y estructuras recurrentes por secuencia. El archivo de pesos puede permanecer mapeado. La cifra que decide la seguridad de la máquina es el conjunto de todas estas cargas con la concurrencia real y el margen del sistema. [Código del lanzador Ollama](https://github.com/ollama/ollama/blob/v0.40.5/llm/llama_server.go) · [Reglas de cgroup v2](https://docs.kernel.org/admin-guide/cgroup-v2.html)

| Fase | Inferencia RAM media/pico MiB | Inferencia anónima/archivo pico MiB | PSS inferencia pico MiB | CPU media de inferencia | Pico del proyecto MiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| Base vigente sin tope | 3601,9 / 3969,3 | 3546,8 / 410,8 | 3527,2 | 3,47 núcleos equivalentes | 3991,9 |
| Base 8 GiB | 3226,8 / 3557,4 | 3546,1 / 0,1 | 3526,7 | 3,49 | 3579,8 |
| Mezcla 8 GiB | 3487,3 / 3719,1 | 3707,0 / 0,1 | 3745,5 | 3,81 | 3741,9 |

La diferencia en archivo entre ramas es grande mientras la memoria anónima y el PSS de la línea base tienen picos casi iguales. La corrida sin tope vino antes y compartió los mismos blobs. Por ello se interpreta la diferencia de carga de archivo como un efecto de contabilidad y residencia que necesita un control equilibrado, y no como demostración de que el límite ahorre cientos de MiB del modelo. El gap entre PSS y cgroup en la mezcla también ilustra sus dominios diferentes. PSS reporta mapeos de procesos observados, alguna parte de cuyas páginas puede estar cobrada por fuera del grupo. Las dos magnitudes se toman en momentos y cadencias diferentes. El sistema conserva la capacidad para establecer el tope aunque las cifras no sean intercambiables. [CSV de memoria](3%20-%20evidencias%20rendimiento/memoria.csv) · [Serie agregada](3%20-%20evidencias%20rendimiento/serie-ram.csv)

Los picos de frontend y backend de las líneas de referencia estuvieron en decenas bajas de MiB. Cargando recursos HTML desde HTTP y recibiendo peticiones Ajax grandes pueden cambiar la memoria de Nginx. Las CPU de backend y frontend medidas en esa línea quedaron muy por debajo de la del motor. Es congruente con un sistema con unos pocos POST que esperan en IPC. A tasas mucho mayores o en composición con escritura, el gasto en Rust y transacciones aumenta proporcionalmente al trabajo propio, incluso si Qwen se retira por usar rutas literales. La conclusión de la línea de 8 GiB es que el motor domina el presupuesto de los turnos libres medidos, y la reserva de los otros servicios es una provisión para contingencias de pico. Reducir mucho su cuota para ganar 128 MiB a Ollama merece una nueva comprobación de arranque y de estrés local.

En la escalera original el mínimo de memoria disponible del host fue aproximadamente 4.777 MiB y la temperatura máxima de paquete fue 65 °C. El máximo sincronizado del proyecto fue 6.886,7 MiB. La memoria de inferencia activó su propio umbral antes que el resto del host. Ese orden favorece limitar explícitamente estados de prompt y acotar cambios de perfil antes de tocar memoria del backend. En la misma pista, `memory.events.max` y `oom_kill` quedaron en cero al disparo. El monitor fue la causa directa del cierre. La relación entre diversidad, puntos de control del runner y memoria anónima se verificó bajo una ejecución de aplicación, ampliando así la evidencia directa de prefijos del primer informe.

La tabla agrupa las muestras de varios perfiles. Las columnas de memoria agregada suman contenedores existentes en el instante. En recuperación parte de la serie tiene Ollama detenido, y su media refleja esa fracción de tiempo. Las filas de intentos parciales ilustran la necesidad de acompañar el consumo con duración, temperatura y estado final. La medición de cola de usuarios se interpreta por clase de operación, nunca por el máximo de RAM aislado.

| Campaña | Muestras | Media total MiB | Pico total MiB | Host mín. disponible MiB | Temp. máx. °C | Pico swap B | OOM kill | Alarmas |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| base-vigente-real | 14 | 3623,9 | 3991,9 | 8263,9 | 57 | 0 | 0 | 0 |
| concurrencia-real | 513 | 5212,3 | 6886,7 | 4776,7 | 65 | 0 | 0 | inferencia_ge_95pct |
| conectados | 9 | 3627,2 | 3652,7 | 8161,2 | 48 | 0 | 0 | 0 |
| contexto | 120 | 3497,3 | 3888,2 | 7793,6 | 67 | 0 | 0 | 0 |
| cupo-base | 14 | 3248,4 | 3579,8 | 8153,0 | 61 | 0 | 0 | 0 |
| dos-activos | 423 | 4689,4 | 4785,6 | 8130,2 | 61 | 0 | 0 | 0 |
| mezcla | 74 | 3510,8 | 3741,9 | 8202,7 | 60 | 0 | 0 | 0 |
| mixto-cache256 | 126 | 5891,6 | 6059,6 | 8126,8 | 65 | 0 | 0 | 0 |
| perfil-1 | 27 | 3478,8 | 3723,6 | 8061,3 | 62 | 0 | 0 | 0 |
| perfil-2 | 21 | 3428,6 | 3721,5 | 8047,0 | 60 | 0 | 0 | 0 |
| perfil-4 | 21 | 3420,3 | 3722,2 | 7995,8 | 62 | 0 | 0 | 0 |
| principal | 1 | 3577,5 | 3577,5 | 8526,5 | 42 | 0 | 0 | 0 |
| recuperacion | 12 | 1498,2 | 3598,9 | 8449,2 | 59 | 0 | 0 | 0 |
| recuperacion-completa | 23 | 2856,6 | 6062,0 | 8067,6 | 64 | 0 | 0 | 0 |
| resistencia-3600 | 999 | 3683,5 | 3845,4 | 7895,6 | 67 | 0 | 0 | 0 |
| resistencia-ac-3600 | 3 | 2501,5 | 3483,3 | 8440,9 | 92 | 0 | 0 | thermal_ge_92c |
| resistencia-ac-ef | 39 | 3267,7 | 3538,8 | 8495,1 | 85 | 0 | 0 | 0 |
| resistencia-ac2 | 301 | 3694,9 | 3829,0 | 8298,6 | 92 | 0 | 0 | thermal_ge_92c |
| resistencia-ac4 | 4 | 2438,1 | 3481,4 | 8494,3 | 93 | 0 | 0 | thermal_ge_92c |
| resistencia-pausada | 1715 | 6185,4 | 6364,1 | 7986,7 | 61 | 0 | 0 | 0 |
| timeout-cliente | 7 | 2552,0 | 3601,2 | 8273,7 | 52 | 0 | 0 | 0 |

### 8.2 Historial, caché y permanencia

Los intercambios de estudiante, la KV de secuencia y la caché de prompts tienen propietarios y ciclos de vida distintos. SQLite hace durable la conversación confirmada. La ventana de contexto recopila un subconjunto por voz e intento. La memoria temporal de atención permite continuar una secuencia. Una caché de prefijos permite ahorrar prefill si coinciden tokens, y un checkpoint recurrente puede retener un coste del que hay pocas pistas en el tamaño de GGUF. El runner puede retener prefijos hasta su límite o seleccionar el que más coincide. Desactivar el estado del proceso afectaría latencia, mientras que borrar SQLite implicaría pérdida de trabajo. Medirlos por separado permite ajustar el primero sin afectar el segundo.

En producción tanto entrevista como evaluación mandan `keep_alive=10m`. La variable global de Ollama vista al arrancar refleja un valor por defecto de 5 minutos, que un valor de petición reemplaza. Una política de servicio de 5 minutos sólo tendrá efecto sobre las llamadas que omitan `keep_alive` o que lo cambien en el cliente. Descarga explícita y propagada a un vértice del sistema se verifica en `/api/ps` y uso de memoria anónima, en lugar de inferirse sólo por expiración del tiempo. Una prueba de control térmico con el mismo prompt y runner descargado se diferencia de una prueba de prefijo caliente; ambas pueden exhibir latencia distinta por razones separables. Alojar Qwen inicialmente a pedido de un healthcheck cambia cómo se interpreta el primer turno medido.

El estimador de CPU del cgroup resta `usage_usec` entre muestras del mismo contenedor y divide por microsegundos de pared. Una media de ~3,8 para inferencia es compatible con tramos que usan cuatro hilos la mayor parte del tiempo, mezclados con espera, recarga y cambios de fase. Permite comparar consumo de núcleo equivalente de labores de distinta duración, y no convierte una tarea larga en una tasa de cuatro estudiantes. Durante una pausa de reflexión la CPU podría bajar, aunque la RAM siga alta por residencia. Registrar ambos ejes evita recomendar `keep_alive` como si afectara por igual tiempo de cómputo y memoria. [API de chat Ollama](https://docs.ollama.com/api/chat)

## 9. Rendimiento por agente

### LR

LR ofrece el control más detallado. El hecho de inicio y el de antecedentes familiares permiten evaluar un cambio semántico, más allá de elegir el único ID posible. En la línea individual confirmó el hecho de inicio. En la mezcla también confirmó la pregunta elaborada sobre antecedentes de un alumno, y preservó ritmo y marcador pese al cuello global. LR presenta dos tipos de costo. Primero, su historial hace crecer el prompt hasta la ventana de últimas filas. Segundo, varias solicitudes compiten por un canal antes de inferir. Un estudiante frecuente puede recuperar muchos turnos mientras otro todavía ocupa su primer clic, según orden de llegada y tiempos de respuesta. Un límite por intento ayuda a impedir que un solo cliente adelante varias operaciones mientras los demás esperan. El punto de parada acota qué tamaños de cohorte se probaron con ritmos distintos.

### Nannu

La entrada Nannu se enruta con destinatario explícito, dato que forma parte del contexto y de la política de selección. El control de dolor al respirar produjo el hecho correcto en la línea de un estudiante. La otra voz exige su propio escenario de calidad y carga. Refleja el punto de que un proceso puede atender varias voces de un mismo caso, con distinción semántica y competencia por IPC. Para decidir si conviene separar voces en procesos también haría falta conocer cuánto del tiempo está ya consumido globalmente y cuántos alumnos alternan voces. Duplicarlas mientras hay un slot sólo puede anticipar demanda a la cola del motor salvo una mejora demostrada en orden o en preparación. La comparación de caso conserva actor y ventana en su población inicial.

### Dan Sparks

Dan selecciona el hecho inicial con contexto y validación propios. Confirmó las líneas base y su costo es del mismo orden que Nannu en la primera pregunta. El tamaño del catálogo de hechos del ensayo condiciona la dificultad de elegir ID. Para que su goodput clínico se pueda comparar exactamente con LR habría que contrapesar preguntas fuera de guion, casos de ausencia, narrativas ambiguas y preguntas que piden antecedentes de continuidad. El banco actual es una medición sobre controles comparables de integración. Diferencias de segundos en los picos pueden deberse al orden de runner, historial, el tamaño de lote y el conjunto de candidatos. La decisión de cupo por agente es una administración de riesgo sobre todo el sistema y se separa de sugerir que el caso Dan sea intrínsecamente fácil.

### Evaluador

La siguiente parte del rendimiento del evaluador es discutir su calidad aparte de que concluyó. El esquema exige resultados por criterio, formato y citas permitidas. El material examinado incluye una medición sintética y la explicación del alumno. La verificación de estabilidad compara ID de evaluación, intento y entrega. La decisión clínica docente sobre suficiencia de evidencia y adecuación de recomendaciones requiere una rúbrica de anotación externa. El experimento certifica un trabajo durable en una mezcla con entrevista y una interferencia importante de latencia. Ese par de resultados es más informativo para el dimensionamiento que una única cifra de solicitudes por minuto para todas las clases. Un supervisor debe exponer cola de evaluación separada y el momento más antiguo de ingreso, para poder diferenciar una carga naturalmente larga de una evaluación que nunca recibe cupo.

## 10. Rendimiento global

La aplicación tiene tres tipos de concurrencia simultánea. Puede servir varios GET o transacciones cortas; puede mantener varios canales de actor activos en IPC; y puede asignar uno o más slots de ejecución de inferencia. La cantidad de estudiantes registrados queda separada de todas. Medir un escalón con tres actores y pico HTTP de tres prueba que el cliente los solicitó juntos. Si el log sólo muestra slot cero, el resultado confirma que la simultaneidad del usuario se transforma en espera, y la distribución observada se debe leer con ello. Un motor con dos slots puede procesar dos trabajos reales a la vez si ambos son elegibles para la misma asignación y hay margen de RAM y CPU. Cuando el perfil del evaluador difiere del de entrevista, el número anunciado de slots no resuelve por sí mismo la recarga.

La capacidad global interesa por clase y por mezcla. Un turno de inicio cercano a ocho segundos en residente entrega unos siete por minuto bajo hipótesis de serialidad estable y espera nula. Un turno de varios mensajes de trece a dieciséis segundos entrega del orden de cuatro a cinco por minuto en un circuito cerrado que siempre pregunta. Estos cálculos son tasas condicionadas por servicio y no predicen capacidad de cola con ráfagas. La evaluación de aproximadamente cien segundos absorbe hasta esa duración de disponibilidad del slot y deja menos margen para el aire entre llegadas. Si una escuela estima que cien estudiantes necesitan un turno por minuto, eso propone una llegada de cien por minuto. Ninguna multiplicación por cantidad de actores podría cubrirla con una estación que confirma alrededor de unos pocos turnos por minuto en los controles. Cambiando la actividad, cien conectados podrían constituir menos demanda de chat libre. Esa hipótesis debe medirse con frecuencia, mezcla, intervalos de clase y admisión observada.

Ni el rendimiento de cola ni la equidad pueden deducirse de throughput agregado. En una cola FIFO de trabajos pesados, cientos de solicitudes pueden completar correctamente y aun así dejar una mala experiencia para la mitad. Para comparar políticas en sistema real, interesa medir latencia por actor y posición, envejecimiento, rechazos controlados, goodput de contenido válido y temporización de los casos largos. El índice de Jain puede usar turnos a tiempo por usuario, con una ventana y denominador uniformes. Comparar tasas obtenidas en ventanas pequeñas con tres turnos solicitados por quien es frecuente y sólo uno por quien reflexiona exige normalizar por oportunidades. También conviene informar cero-servicio y máxima espera por estudiante. El índice agregado puede ocultar a la persona que esperó una evaluación completa. [Jain, Chiu y Hawe](https://arxiv.org/abs/cs/9809099)

## 11. Contexto, coherencia y aislamiento

El contexto clínico de origen limita candidatos por escenario, fase y voz. La memoria de conversación se obtiene de SQLite para el intento propio, con un conjunto acotado de intercambios confirmados. El actor puede devolver un ID definido por el esquema o la abstención, y el caller valida el contexto vigente. La coherencia que se mide en esta campaña es la pertinencia del hecho esperado y su voz, más la consistencia de las asociaciones en base. Un modelo genuino puede elegir un ID legal pero semánticamente incorrecto, especialmente en una alusión ambigua, una consulta que cambia de perspectiva o un historial truncado. En esos casos la validación posterior puede rechazar el resultado. Este rechazo implica que la defensa funcionó y que la experiencia del alumno incluye respuesta fallida. Se registra tanto calidad del filtro como goodput.

La sensibilidad de una prueba de marcadores crece cuando se vuelve a preguntar reiteradamente a los mismos alumnos y el prompt ya contiene marcadores de turnos previos. Una serie de una pregunta por cuenta y un candidato por caso verifica entrada y retorno, pero apenas ejerce historial. El banco real combina estudiantes con diferentes etapas y se examina su traza docente. Los resultados de acceso cruzado agregan controles independientes de los marcadores. Para un criterio de aceptación formal podrían utilizarse los límites de probabilidad binomial de cero casos bajo un supuesto de observaciones independientes. Aquí la repetición de preguntas, entornos y procesos produce dependencia, así que una cota calculada como tres dividido por n sólo ilustra por qué una muestra pequeña no demuestra ausencia general de contaminación.

Resultados clínicos y métricas de integración deben permanecer etiquetados. Selección correcta de hecho no prueba cobertura de un programa clínico. La evolución de LR, voces de Nannu, repertorio de Dan y citas de una evaluación larga precisan una matriz humana con juicio, justificación, procedencia y gravedad de desviación. Un buen control contiene pares mínimos: consulta respondible frente a alusión sin referente; pregunta de la familia biológica frente a acompañante; temporalidad de la falta de aire frente a otra etapa clínica. Se añaden entradas deliberadamente largas que caben en caracteres para ver si se pierde una entidad decisiva. El banco sólo solicita contenidos sintéticos y consulta datos de evaluación derivados del material de ensayo. No se atribuyen juicios clínicos sobre personas reales.

## 12. Saturación y casos extremos

La saturación de servicio aparece cuando crece la cantidad de trabajo ofrecido por unidad de tiempo o el coste medio del trabajo hasta ocupar el runner. Un síntoma característico es el tiempo extra de la última solicitud de cada cohorte, aun con memoria plana. El umbral funcional de 40 s puede rebasarse con todos los turnos confirmados y sin síntomas de OOM. La mezcla evaluada da un ejemplo bajo 4 GiB cobrados al proyecto y con una espera superior a tres veces esa meta. El exceso de RAM que quedaba libre no habría acelerado en forma automática al hilo de decode ni cambiado el orden del mutex. Por eso la gestión de espera es la primera palanca bajo carga normal de presupuesto.

Hay también saturación de memoria. Con más slots, crece el espacio de secuencias, la caché de prompts puede mantener estados diversos y un perfil de 4.096 consume buffers distintos de 2.048. Añadir funciones que compiten por CPU puede inducir colas aunque exista capacidad de memoria para cargar todas. Para distinguir estas saturaciones se confronta el tiempo de procesamiento puro del motor con `cpu.stat`, el mínimo de `MemAvailable`, PSI, swap y eventos cgroup. Si la latencia empeora con picos de `memory.events.max` sin OOM, el reclaim también puede explicar el nuevo costo. Que una máquina haya respondido cuatro requests directos de texto corto con cuatro slots no garantiza una mezcla sostenida de 4.096 y contextos cerca del límite.

Los límites de entrada y de petición son otro tipo de saturación, con efectos útiles si son explícitos. El backend puede preservar trabajo válido rechazando una solicitud que supera sus condiciones de forma, una clave incompatible o una fase caducada. Debe registrarse tal rechazo al lado de un fallo persistente de motor para evitar convertir el código de estado en una tasa genérica de error. Las reglas de parada previas admiten el caso de falla pedagógica con buenos recursos y el caso opuesto de presión con ventanas HTTP todavía buenas. En ambos se conserva el último nivel medido sin aumentar hasta buscar OOM. Escalones mayores significan cargas definidas diferentes y obligan a replantear qué usuarios son concurrentes, qué peticiones van al motor y qué se puede distribuir.

## 13. Comparación de configuraciones

| Configuración | Uso de la medición | Variables críticas |
| --- | --- | --- |
| Original histórica en Docker | Examen previo del backend guardado y arranque real de Qwen | Backend anuncia 4096. Mismo volumen de blobs con manifiesto de laboratorio |
| Vigente sin tope explícito | Contraste de primer turno por paciente | Backend de commit reconstruido, default de Ollama, CPU |
| Vigente con reparto de 8 GiB | Línea base principal e integración clínica | Misma imagen y modelo, topes reales, sin swap del proyecto |
| Perfiles aislados de cupos | Servicio del motor ante una oferta fija | Cupos solicitados 1, 2 y 4, caché a 256, cola de motor a 4 |
| Control directo de contexto e hilos | Sensibilidad en endpoint del motor | Cambios explícitos de 2048/4096, longitud, hilos y residencia |
| Admisión externa acotada | Diferencia entre rechazo rápido y cola de espera | 1 en servicio, 2 pendientes, solicitud directa real |

Ollama y llama.cpp pueden cambiar el número de slots y su ámbito conforme a la versión y al tipo de runner. Para interpretar cualquier comparación de solicitudes, se contrastan capacidad solicitada, configuración anunciada, asignación efectiva de slot, número de tareas que recibieron servicio y total ofrecido. Una mejora de goodput en la micro-ráfaga directa puede traducirse en mayor capacidad mixta cuando varios agentes llegan simultáneamente y la carga real cabe en la RAM. Si una voz permanece serializada, la prueba de motor no da evidencia de que aumente esa capacidad individual. De igual modo, la variante de cuantización KV sólo sería comparable si se verifica en la configuración efectiva del runner, cuyo soporte puede depender de configuración de atención y backend. Esta campaña conserva f16 en el perfil y trata otra cuantización como factor pendiente. [FAQ Ollama](https://docs.ollama.com/faq) · [Opciones de llama-server](https://github.com/ggml-org/llama.cpp/blob/master/tools/server/README.md)

No se duplicó el proceso del modelo en la misma estación. Dos instancias pueden compartir páginas de archivo según la plataforma pero normalmente conservan buffers privados, estados recurrentes y cachés por su cuenta. Para evaluar la opción se necesita memoria total simultánea, incluyendo el caso frío, ambos modelos cargados y recuperación tras falla. La comparación conceptual contra dos destinos físicos distingue capacidad adicional real de redundancia de un mismo sistema. Bajo 8 GiB y con modelo local, primero se aprovecha compartir el modelo, encapsular admisión y medir si dos slots son compatibles a la vez con la latencia y el presupuesto. Un segundo destino justifica costes de despliegue, observabilidad y procedimientos de aislamiento.

Bibliografía de serving como PagedAttention y Orca propone mejor aprovechamiento de caché y planificación por iteración. Las métricas de sus estudios pertenecen a sus motores, modelos y hardware. Son útiles para identificar por qué fragmentación, recálculo, batching y empleo de prefijo afectan capacidad. Cambiar a esos motores en esta etapa alteraría el modelo de despliegue, la compatibilidad y la latencia del equipo CPU, y eliminaría el control de comparar la implementación vigente. El aprendizaje inmediato es distinguir servicio de solicitud completa y trabajo intercalado por iteraciones. Un planificador en Axum puede decidir cada siguiente solicitud a través de un API de caja negra. La intercalación por token requiere soporte del motor. [PagedAttention](https://arxiv.org/abs/2309.06180) · [Orca](https://www.usenix.org/conference/osdi22/presentation/yu)

## 14. Capacidad mínima, máxima y óptima

| Flujo | Mínimo funcional | Máximo observado | Mayor escalón funcional repetido | Evidencia de sostenibilidad | Latencia, consumo y calidad | Cupo recomendado |
| --- | --- | --- | --- | --- | --- | --- |
| LR | 1 en Docker bajo 8 GiB | 5 preguntando, 10/10 al drenar dos ráfagas | 3, p95 37,487 y 39,408 s | 1 estudiante, 35,44 min y 97 turnos recibidos. Otros 51 en la rotación de una hora | 22/22 exactos en E02. Un solo canal LR. Cinco llegó a 66,260 s | 1 interactivo inicial, comparte permiso global |
| Nannu | 1 con voz paciente | 5, 10/10 al drenar dos ráfagas | 3, p95 34,323 y 38,796 s | 50 en el mismo intento, de los que 36 nuevos en 15,43 min con pausas | 22/22 exactos en E02. Acompañante correcto en dos controles del recorrido de 50 | 1 interactivo inicial, comparte permiso global |
| Dan Sparks | 1 | 5, 10/10 al drenar dos ráfagas | 3, p95 35,476 y 39,792 s | 50 continuos en 21,79 min con pausas | 22/22 exactos en E02. Máximo de cinco 65,299 s | 1 interactivo inicial, comparte permiso global |
| Tres pacientes, caché por defecto | 1 | 3 confirmados en una réplica, 503 en la segunda por guarda | 2, p95 30,191 y 31,367 s | Parada preventiva tras ~18,1 min en la escalera combinada | Pico conjunto 6.886,7 MiB, cero OOM. Carga de prefijos diversa | Fijar caché y puerta de admisión |
| Tres pacientes, caché 256 MiB | 1 | 5, 10/10 al drenar dos ráfagas | 3, p95 34,577 y 39,420 s | 1 estudiante durante 60 min rotando pacientes. Mayor concurrencia en §7 | Pico conjunto de la ráfaga 6.059,6 MiB. 22/22 exactos en E03 | Un slot efectivo, una plaza activa y hasta dos pendientes con plazo |
| LR y Dan en circuito cerrado | 1 por agente en línea base | 2 alumnos activos | 2 en una ventana de 15 min y 1 slot | 29/29 correctos, cero pérdidas | p95 30,526 s con cola incluida, pico 4.785,6 MiB | 2 en el piloto si mantienen la cadencia medida |
| Evaluación concurrente | 1 entrega durable | 1 trabajo en mezcla de 5 alumnos | 1 evaluación completa. Incumplimiento de entrevista simultánea | Serie repetida y sostenida pendiente | 155,776 s hasta detectar borrador, p95 entrevista 132,708 s. Vínculos válidos | 1 trabajo ejecutor, durable. Despachar en otra franja si hay SLO interactivo |
| Lecturas autenticadas | 1 | 100, 200/200 entre dos ráfagas | 100, p95 0,438 y 0,384 s | Ventana larga de lecturas pendiente | 622/622 en toda escalera, cero IDs cruzados, cero chat | Admitir por límites de API, sin cobrar un slot de Qwen |

El mayor tamaño **corroborado de ráfaga funcional** fue 3 por voz y 3 globales en la mezcla con caché fijada. Ambas cifras suponen preguntas cortas y ninguna evaluación en esa tanda. El mayor horizonte sostenido acreditado fue **una hora con un solo estudiante activo por fase**, rotando los tres pacientes. Los cortes individuales acreditan 50 turnos por paciente, con un cambio de perfil durante la conversación retomada de Nannu. **Dos alumnos activos durante 15 minutos** también cumplieron el objetivo, con 29/29 confirmaciones y p95 de 30,526 s incluida la espera. La capacidad a 60 minutos queda acreditada para uno activo por vez. Tres en circuito cerrado y dos durante una hora son niveles pendientes de validación. La latencia de la prueba conectada en dos hilos y la parada térmica impiden elevar la recomendación para ese perfil.


El mínimo funcional observado se define por una confirmación real y pertinente por voz en línea base. El máximo funcional observado conserva a qué escenario, tiempo y oráculo corresponde. La última ráfaga observada puede ser mayor que el máximo funcional si se confirmó completa fuera de p95. El máximo absoluto requeriría llegar a falla persistente o agotamiento crítico, cuya exploración se evita por el plan de seguridad. El máximo sostenible necesita una prueba de duración con población, ritmo, configuración y presupuesto fijados. Un número óptimo se elige para capacidad y margen conjunto, no como promedio de cuatro máximos independientes. Tales distinciones evitan asignar cinco estudiantes permanentes a un actor por motivo de que en aislamiento extremo hubiera cinco personas, sólo cuatro con chat y una con entrega.

Para el despliegue CPU de 8 GiB se propone un **cupo global inicial de una inferencia interactiva**, con **un turno activo por intento** y una capacidad de inicio de **un estudiante interactivo por agente**. Un piloto de dos estudiantes activos globales es defendible con pausas equivalentes al experimento y una puerta de admisión que mida el plazo de cada turno. Ésta es una recomendación conservadora de aplicación y protege la latencia en las coincidencias de perfiles; quienes están leyendo o resolviendo mediciones son elegibles para el resto de la actividad sin ocupar cupos de Qwen. Las ráfagas aprobadas de mayor tamaño son evidencia para un piloto acotado, no un derecho permanente a un slot por persona. El evaluador se admite durablemente y se despacha por presupuesto, inicialmente de a uno y preferiblemente fuera de ventanas interactivas que deban mantener la meta de 40 s. Permitir ambas clases a la vez en la misma instancia implica comunicar la medida real y observar si aparece degradación por bloqueo.

## 15. Arquitectura recomendada

El componente de admisión en Rust debe resolver presupuesto del motor y diferenciar separación de intentos. Una cola acotada global para el dispatch por estación, con máximo un trabajo en curso al comienzo, puede conservar una cola corta de hasta dos entrevistas esperando. Un turno nuevo aceptado por intento mantiene orden local. La entrega evaluable permanece durable y reclamable por identificador, con un único trabajo de evaluación ejecutable. La política compara el trabajo más antiguo de cada clase y su plazo. La edad de una evaluación puede promover su próxima ejecución durante una ventana configurada. Dentro de entrevistas la rotación por intento evita que el usuario más rápido monopolice la cola. Con un solo slot, despachar una evaluación larga irreversiblemente al mismo motor hace inevitable que alguna llegada posterior espere hasta su final. Las ventanas de evaluación al final de una práctica o un motor dedicado evitan ese problema operativo bajo metas estrictas.

~~~mermaid
flowchart LR
    A[Sesión e intento validado] --> G{Clase y capacidad}
    G -->|Literal o lectura| S[Ruta de aplicación sin motor]
    G -->|Entrevista| H[Cola corta por intento]
    G -->|Entrega| D[(Trabajo de evaluación durable)]
    H --> R[Despacho global y plazo]
    D --> R
    R --> Q[Ollama CPU con un permiso inicial]
    Q --> V[Validar y confirmar por operación]
    G -->|Cola llena| U[Respuesta de saturación con reintento]
~~~

Para estimar necesidades a cien estudiantes se puede usar como entrada la frecuencia de preguntas libres de una sesión de aula instrumentada. Por ejemplo, si cien estudiantes ofrecieran en promedio un turno libre cada cuatro minutos, se ofrecerían 25 turnos/min. Si una prueba por estación con la mezcla escolar validara 4 turnos/min y se escogiera 70% de utilización, el presupuesto sería 2,8 turnos/min por estación y redondearía a nueve estaciones para esa llegada media. Es un ejemplo de cálculo sobre supuestos, con comprobación adicional para ráfagas y tiempo máximo. Una fracción menor de chat libre, trabajos literales y actividades espaciadas cambiaría la llegada sin cambiar el número de usuarios. Una publicación de objetivo para cien requiere medir ambos extremos del calendario real. [Teorema de Little](https://pubsonline.informs.org/doi/10.1287/opre.9.3.383)

El control de admisión necesita diferenciar semáforo y cola. El semáforo cuenta inferencias admitidas en ejecución. Una cola acotada cuenta trabajo aceptado y aún no despachado. Una puerta HTTP protege franjas donde no se acepta nuevo trabajo y especifica política de reintento. Si la reserva durable se escribe antes de decidir capacidad, la saturación debe cerrar o dejar reutilizable esa reserva de forma definida, sin confundir al cliente con una operación eterna. Si se decide capacidad antes de reserva, debe conservar coherencia cuando otra operación gana el mismo intento entre admisión y validación. Una estrategia con reserva y expiración se adapta al diseño presente, y su implementación requeriría revisar la semántica de cancelación y observabilidad de ambos lados.

FIFO conserva orden de llegada y es fácil de auditar. Mantener sólo FIFO global haría que evaluaciones largas retengan un sitio delante de entrevistas y ocultaría la diferencia de coste. Round Robin por intento da un turno a cuentas con oferta pendiente. Puede ser adecuado cuando los costes son relativamente próximos, pero una evaluación extensa consume más pared que un turno y requiere evitar distorsión entre clases. Un esquema ponderado aproxima reparto de tiempo de motor mediante tamaños estimados de entrada y salida, con errores de estimación por caché y longitud real. Least Connections es útil si existen varios destinos y la cantidad de conexiones abiertas se correlaciona con espera. Con un único Qwen pondría énfasis en sockets, incapaz de cambiar la ejecución física. Si hay destinos alternativos, medir posición de cola y saldo de trabajo por tipo de perfil puede resultar más expresivo que el número de conexiones.

Fijar una configuración concreta significa dar sus unidades y condiciones. Se propone mantener el presupuesto comprobado de 7.168 MiB a inferencia, 512 al backend, 256 al frontend y 256 a inicialización, swap de cgroup cero, CPU y modelo exacto verificado. `OLLAMA_NUM_PARALLEL=1`, `OLLAMA_MAX_LOADED_MODELS=1`, `OLLAMA_MAX_QUEUE=4` y caché de 256 MiB son el perfil inicial de validación. La cola local corta de dos plazas limita espera anterior a dicha cola del motor y requiere respuesta explícita cuando se llena. Mantener entrevista en 2.048 y evaluación en 4.096 tal como solicita el código y registrar el efectivo. Mantener `num_predict` 72/1.400, `keep_alive` 10 min explícito y caché KV f16. El perfil de operación medido con pausas usó cuatro hilos explícitos. Mantener ese valor en el perfil ensayado y revalidar temperatura y latencia si cambia la política de energía. En corriente externa se observaron guardas térmicas incluso con menos hilos. La versión ensayada fija un slot efectivo para qwen35. La próxima comparación de concurrencia real de slots depende de una versión que habilite esa arquitectura y de una revalidación con mezcla clínica.

## 16. Plan de optimización

1. **Exponer y reconciliar eventos.** Registrar reserva, entrada y salida IPC, envío a Ollama, tiempo informado por el motor, validación, commit y respuesta. Cada media debe poder enlazarse a la misma operación con IDs de actor e intento. Registrar slot, prefill, tokens decodificados, contexto, recargas, OOM y rechazo por clase en las trazas de investigación. Medir por separado navegador y backend. Validar en pruebas sintéticas que las marcas se mantengan tras reinicio y en llamadas repetidas. Medir el coste de observación comparando ejecuciones con capturador habilitado y deshabilitado.

2. **Acotar admisión antes de intentar más paralelismo.** Usar un permiso global, límite por intento, unas pocas pendientes y respuesta con orientación de estado. Añadir la verificación de que una cola llena no retiene una toma operativa sin salida. Ensayar las seis llegadas de una micro-ráfaga, turnos espaciados y una evaluación en la misma ventana. Evaluar goodput, rechazo, espera y equidad. Integrar FIFO de tipo corto primero como política medible y luego rotación por intento y envejecimiento documentado. Exigir que las operaciones deterministas y lecturas sigan disponibles durante incertidumbre del motor.

3. **Probar contexto y residencia de uno en uno.** Repetir 2.048 y 4.096 con prompts iguales, oráculos aprobados y temperatura comparable. Cambiar cuota de caché con orden equilibrado y medir cuánto prefill se repite o se ahorra. Para mantener una residencia común, estimar costo de la KV y de memoria de archivo, y cuantos cambios de perfil se ahorrarían en la mezcla. Medir `keep_alive=0` y residencia explícita en controles directos antes de cambiar el cliente. Una reducción de latencia a costa de descarte de información clínica no satisface el criterio de goodput, aunque devuelva más HTTP por minuto.

4. **Validar un segundo slot de forma controlada.** Primero prompts directos reproducibles. Luego dos actores de entrevista, y después evaluación junto a una entrevista con el mismo presupuesto. Medir el solapamiento efectivo por slot, la variación de tokens/s individual y agregado, RAM y PSI, y tiempos de los casos mezclados. Si un mismo actor sigue serializado, evaluar en una rama experimental un segundo worker del mismo actor detrás del orden por intento. Comparar con un trabajo por canal. Probar cuatro cupos cuando dos hayan pasado los objetivos de servicio en mezcla y queden recursos de CPU y margen para el host.

5. **Dimensionar hacia 100 usuarios contra demanda observada.** Medir tiempos de reflexión y fracción de rutas de chat libre, literal, lectura y evaluación. Escalonar cohortes o separar turnos en la actividad. Si la carga a tiempo requiere mayor capacidad física, repartir intentos por estaciones de inferencia y conservar una cola de admisión por destino. Registrar qué intenta migrar y en qué momento se puede recuperar sin duplicar un turno. Compartir un SQLite único por múltiples hosts no es requisito inherente de la distribución de inferencia. Mantener el punto autoritativo de cada intento mientras se retiene el derecho de continuar en el mismo repositorio de datos. Medir tasa por estación y aplicar factor de utilización conservador antes de extrapolar un número de estaciones.

6. **Hacer aceptación prolongada en estaciones objetivo.** Congelar versión, digest, etiquetas e inventario. Ejecutar de quince a sesenta minutos de mezcla, con cohortes definidas y control de desconexión, caída de motor y reinicio de backend, y después un bloque de inactividad para leer residencia y liberación. Verificar persistencia, p95 por clase, cero marcadores cruzados, cero OOM y estabilidad posterior al pico. El criterio de capacidad global requiere repetibilidad en día distinto y una muestra clínicamente anotada.

## 17. Limitaciones y conclusiones

La prueba cubre un notebook, un sistema operativo, una revisión de SIRCLE, un motor y un digest exacto de Qwen. Las lecturas incluyen valores bajo un presupuesto de servicios reproducible y especificaciones del daemon, con el host libre para uso ordinario. El orden de experimentos deja variar la contabilidad de páginas compartidas y temperatura. Los cuantiles de pocas réplicas describen muestras, y los controles de actor representan una parte limitada de la actividad clínica. La evaluación observada se validó en entrega, asociación y estado durable. Falta doble anotación clínica de su contenido y una cohorte representativa de evaluaciones. El timer de primera lectura de dicho trabajo mide un extremo superior para el dato durable, y el log de motor un punto anterior.

Los cuatro procesos de agente están incluidos en el cgroup de backend. El trabajo de `sqlite-init` se inspecciona por separado y su pico en la importación completa requiere muestreo desde antes del arranque. Los contadores de cgroup cubren la prueba tomada, y el host conserva swap y procesos externos. El sensor térmico utilizado informa temperatura de paquete CPU, que es suficiente para la regla de interrupción escogida y carece de resolución por core. El runner se verificó en CPU en la aplicación medida. La disponibilidad de otro equipo como destino de inferencia, el consumo GPU y la distribución por redes de aula quedan fuera de la intervención actual.

Un resultado observable de esta etapa es que Qwen real pudo ejecutarse desde la pila Docker con topes verificables de 8 GiB y atender a cada voz de la aplicación. En la mezcla con evaluación, la degradación interactiva precedió al límite de memoria. Cómo se organizan las ventanas de entrevistas y evaluaciones es por ello una decisión de capacidad tan importante como el número de slots. Un aumento de cupos exige comparar la mezcla clínica bajo el mismo límite y rehacer la serie por actor. Se recomienda comenzar con el perfil de un permiso global, controlar pendientes por intento y confirmar la capacidad propuesta en ventana prolongada antes de abrir un escalón superior.

El máximo absoluto quedó sin medir porque cinco turnos simultáneos ya excedieron latencia y la guardia suspendió la combinación con caché grande antes del OOM. Con alimentación externa se llegó a 92 °C o más, incluso en la variante de dos hilos de eficiencia. La hora medida corresponde al perfil de batería y reflexión. La versión fijada de Ollama suprime el paralelismo de dos y cuatro slots en qwen35, verificado por comportamiento y código. La prueba de 100 lecturas caracteriza la capacidad de la API y SQLite. La estimación de infraestructura para 100 estudiantes que usen chat necesita su tasa de llegada y la medida por estación indicada en §15.

En una réplica posterior, conservar la cuota de memoria, el digest y el perfil de un slot y variar por separado alimentación, afinidad, hilos y reflexión, con medida de temperatura y frecuencia. Validar períodos largos con varios alumnos, mix clínico diferente y más evaluaciones. Probar dos slots sólo en una versión que los configure efectivamente para la familia. La exigencia de cero datos perdidos permanece comprobable por la reconciliación de claves y turnos.

## 18. Referencias y anexos

### 18.1 Reproducción del entorno

Desde la raíz, construir el backend bajo una etiqueta nueva. Los hashes de imágenes observados se conservan en la inspección bruta. El laboratorio declara como dependencia que ya están disponibles las imágenes de frontend e inferencia y el volumen de pesos verificado. Docker publica sólo loopback. Los comandos requieren una sesión que tenga acceso autorizado a Docker y loopback. El directorio de salida de cada ejecución debe ser nuevo.

~~~sh
docker build -t sircle-rend26-backend:ee733de -f backend/Dockerfile .
cd '3 - evidencias rendimiento'
sha256sum configuracion/qwen-4b-manifest.json

docker compose -p sircle-rend26-replica -f configuracion/compose.yaml \
  -f configuracion/backend-vigente.yaml up -d --no-build --pull never
python3 -u banco/campana.py sircle-rend26-replica bruto/base-replica base --study-turns 1
docker compose -p sircle-rend26-replica -f configuracion/compose.yaml \
  -f configuracion/backend-vigente.yaml down

docker compose -p sircle-rend26-8g-replica -f configuracion/compose.yaml \
  -f configuracion/backend-vigente.yaml -f configuracion/8g.yaml up -d --no-build --pull never
python3 -u banco/campana.py sircle-rend26-8g-replica bruto/cupo-replica base --study-turns 1
docker start sircle-rend26-8g-replica-backend-1
python3 -u banco/campana.py sircle-rend26-8g-replica bruto/pico-replica principal --study-turns 5
python3 banco/resumir.py bruto
~~~

Para repetir la ventana con pausas en un volumen sintético nuevo, puede usarse el mismo presupuesto y una etiqueta de proyecto distinta. Conservar margen térmico y registrar el tipo de alimentación al iniciar. El script varía la cuota de CPU según ese dato, guarda la evidencia en el directorio de salida y detiene su Compose al terminar.

~~~sh
LAB_PROJECT=sircle-rend26-8g-e07-replica \
LAB_OUT=bruto/resistencia-pausada-replica \
LAB_PRIOR=bruto/semilla-vacia \
sh banco/resistencia_pausada.sh
~~~

La prueba de dos estudiantes se ejecuta con `banco/dos_activos.py` y el perfil verificado de la hora en un proyecto ya levantado. La orquestación `banco/dos_activos.sh` valida los cortes, calidad, guardas y batería de la corrida anterior antes de arrancar el tramo. La puerta se ensayó en Python y deja la implementación de producción para una etapa posterior.

El banco admite modos `mezcla`, `contexto`, `recuperacion`, `global`, `perfiles` y `resistencia`. La escalera se controla con `--max-level` y `--max-mixed`, con interrupción al incumplir el criterio. La resistencia admite `--duration 900`, `1800` o `3600`. Para cambiar de modo, arrancar el backend propio si se detuvo al verificar SQLite. Mantener una sola instancia de inferencia de laboratorio durante las comparaciones. Correr perfiles con el script dedicado en un espacio de resultados vacío, después de detener el proyecto anterior. Los nombres operativos de las continuaciones están restringidos al prefijo de laboratorio. La disposición de llamadas, los cortes y las reglas de seguridad se pueden inspeccionar en el script. Comparar los tiempos de prefill no requiere activar depuración con contenidos reales, porque la campaña prepara exclusivamente preguntas, entregas e identidades sintéticas. El contenido del caso se mantiene en los materiales autorizados del repositorio.

~~~sh
docker inspect --format '{{.Name}} {{.HostConfig.Memory}} {{.HostConfig.MemorySwap}} {{.State.Pid}}' \
  sircle-rend26-8g-replica-inferencia-1 sircle-rend26-8g-replica-backend-1 \
  sircle-rend26-8g-replica-frontend-1 sircle-rend26-8g-replica-sqlite-init-1
docker exec sircle-rend26-8g-replica-inferencia-1 sh -c '
  for key in memory.max memory.swap.max memory.current memory.events memory.stat cpu.stat; do
    echo "$key"
    cat "/sys/fs/cgroup/$key"
  done'
docker logs --timestamps sircle-rend26-8g-replica-inferencia-1
docker compose -p sircle-rend26-8g-replica -f configuracion/compose.yaml \
  -f configuracion/backend-vigente.yaml -f configuracion/8g.yaml down
~~~

### 18.2 Índice de evidencia y referencias primarias

- Resultados crudos de solicitudes y métricas por fase. El índice JSON conserva conteo de estados, cruces, coincidencias de oráculo, asociación con slots y reconciliación de SQLite. [Índice de campañas](3%20-%20evidencias%20rendimiento/indice-campanas.json) · [Turnos](3%20-%20evidencias%20rendimiento/turnos.csv) · [Fases](3%20-%20evidencias%20rendimiento/fases.csv) · [Memoria](3%20-%20evidencias%20rendimiento/memoria.csv)
- Banco, configuración y cálculo de tablas. Las respuestas HTTP y trazas completas se conservan por corrida junto a muestras y logs del motor. [Banco real](3%20-%20evidencias%20rendimiento/banco/campana.py) · [Agrupación](3%20-%20evidencias%20rendimiento/banco/resumir.py) · [Compose](3%20-%20evidencias%20rendimiento/configuracion/compose.yaml) · [Overlay de 8 GiB](3%20-%20evidencias%20rendimiento/configuracion/8g.yaml)
- Docker Compose y cgroup v2 para interpretar memoria y swap. [Especificación Compose](https://docs.docker.com/reference/compose-file/services/) · [Límites del Engine](https://docs.docker.com/engine/containers/resource_constraints/) · [Contabilidad del kernel](https://docs.kernel.org/admin-guide/cgroup-v2.html)
- API de Ollama, detalles de concurrencia y cache. La versión efectiva se observa en el runner y en su respuesta de versión. [Chat API](https://docs.ollama.com/api/chat) · [FAQ de configuración](https://docs.ollama.com/faq) · [Código 0.40.5](https://github.com/ollama/ollama/tree/v0.40.5) · [llama.cpp server](https://github.com/ggml-org/llama.cpp/blob/master/tools/server/README.md)
- Bibliografía para límites de servicio y equidad. Sus valores absolutos pertenecen a sus propios sistemas. [PagedAttention](https://arxiv.org/abs/2309.06180) · [Orca](https://www.usenix.org/conference/osdi22/presentation/yu) · [Índice de equidad de Jain](https://arxiv.org/abs/cs/9809099)
