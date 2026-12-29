# Investigación de capacidad máxima de agentes de Paciente Virtual

## 1. Resumen ejecutivo

Paciente Virtual SIRCLE comparte un modelo entre tres actores de entrevista y un evaluador. Axum admite solicitudes de varios estudiantes, pero el supervisor lleva un solo intercambio JSON por vez por cada agente. Por consiguiente, una ráfaga de preguntas libres a LR acumula espera en el canal de LR aunque Ollama tenga capacidad para recibir otro trabajo. Las consultas literales aprobadas circulan por el backend sin usar el canal de inferencia. Nannu, Dan, LR y el evaluador sí pueden poner trabajo simultáneamente ante la misma instancia de Ollama.

La unidad de dimensionamiento debe ser el **trabajo de inferencia por minuto y por clase**, junto con un objetivo de latencia y coherencia. Un estudiante que lee la ficha, toma una medición o elabora una hipótesis puede tener una sesión y un intento abiertos sin ocupar un slot. Una entrega puede en cambio añadir un trabajo costoso a la cola aun después de cerrar el navegador. Cinco iconos en un diagrama no expresan un rendimiento. La matriz de §13 indica tamaño de cohorte, topología, denominador, carga, consumo y alcance de cada conclusión.

La recomendación inicial es conservar el enrutamiento clínico y el modelo compartido, añadir control explícito de admisión y de orden por intento en Rust, y certificar **un estudiante interactivo por vez como punto de arranque** con el motor real antes de elevar el cupo. El cupo es global y provisional, porque los agentes compiten por la misma CPU y memoria. Una réplica de worker puede retirar la restricción del IPC sólo si el motor tiene capacidad restante. Dos perfiles de contexto simultáneos o en alternancia pueden causar efectos de residencia que deben medirse. El evaluador requiere un plazo propio y garantía de progreso dentro del presupuesto global.

Esta etapa se limita a investigación. Las pruebas emplearon identidades ficticias, SQLite temporal, sockets en loopback y artefactos de inferencia separados. El guion y la rúbrica constituyen el criterio de fidelidad pedagógica del simulador. Se distinguen mediciones propias, resultados históricos, límites estructurales y estimaciones.

## 2. Antecedentes de la auditoría

Se consultó [1 - Investigación y Auditoria.md](<1 - Investigación y Auditoria.md>), incluido el detalle de los seis problemas, las tablas consolidadas y los anexos D–F. El commit de referencia coincide con el árbol de código de esta investigación, **ee733de7a03083c3c1492aba041c21ed16ab37de**. Las modificaciones preexistentes de documentación y herramientas Graphify se conservaron. La coincidencia de commit habilita comparación de código. El estado de memoria, compilación, orden de solicitudes, prefijo y condiciones de CPU pueden diferir.

| Problema de la auditoría | Contraste con la implementación | Efecto sobre capacidad |
| --- | --- | --- |
| P01 · Ventana de contexto | El SQL recupera tres intercambios confirmados por intento, versión, voz y fase. Las filas varían en tamaño | Tres filas no equivalen a presupuesto en tokens. El prefill y la probabilidad de truncamiento dependen del tamaño de pregunta, memoria, plantilla y salida reservada |
| P02 · RAM | Cuatro procesos Rust y una instancia Ollama. La residencia solicitada es de diez minutos. Entrevistas y evaluación usan contextos distintos | Medir por separado PSS de workers, estado del runner, caché de archivo, KV y caché de prompts. Una réplica de worker y una réplica de modelo tienen costes distintos |
| P03 · Persistencia | La base contiene sesión, propietario, intentos, turnos, idempotencia, entregas y evaluación. El worker recibe un snapshot | Sustituir un worker es conceptualmente posible con reconstrucción desde SQLite. Los intentos abiertos sobreviven a reinicio sin ocupar memoria de contexto individual del runner |
| P04 · Calidad | El motor selecciona un ID. Rust comprueba el conjunto candidato y la pertinencia antes de publicar el hecho aprobado | Un rechazo puede consumir una inferencia completa. Es preciso separar exactitud de selección, pertinencia y aceptación HTTP |
| P05 · Latencia | Dos consultas de inventario y un chat por turno libre. Rutas literales y reenvíos confirmados pueden hacer cero chats | Reducir llamadas evitables cambia la distribución de demanda. El coste del backend se mide con doble y con literal |
| P06 · Aprendizaje | Las revisiones docentes no cambian automáticamente pesos ni instrucciones de futuras sesiones | Una rectificación conserva datos y trazabilidad. Cualquier cambio de política de selección pasa por corpus, versión y regresiones |

El antecedente real de LR consistió en **30/30 turnos secuenciales confirmados**, mediana **14,252 s**, mínimo 9,225 y máximo 15,962 s. El motor informó 193–414 tokens evaluados de entrada. El prefill explicó la mayor parte del tiempo en los cortes publicados. Una carga larga de 1133 tokens tardó 36,720 s en el motor. La prueba directa de frontera de 2048 observó recorte de 2911 a 1026 tokens. Esa pérdida ocurrió aun partiendo de preguntas sintéticas individuales admitidas por el límite de caracteres. Conviene establecer el presupuesto tokenizado antes del motor y medir varios tamaños de historial.

La auditoría repitió inmediatamente seis payloads de entrevista y encontró mediana de 2,145 s con runner residente, frente a 19,248 s descargado. Esa diferencia reúne residencia y coincidencia exacta de prefijo. Una clase concurrente tiene preguntas, historiales y marcadores distintos. La cifra favorable de repetición exacta sirve como control de caché, mientras que la serie de preguntas diferentes aproxima mejor el servicio ordinario.

Para evaluación E12, el replay directo histórico midió 1083 tokens de entrada, 905 de salida, 41,519 s hasta el primer contenido y 147,646 s total. El cambio 2048 → 4096 → 2048 recargó el runner en ese experimento y acompañó cambios de KV de 64 → 128 → 64 MiB. El máximo de cgroup llegó a 6382,1 MiB en una campaña ampliada y, tras descargar, persistieron cerca de 1976 MiB de caché de archivo con 16,1 MiB anónimos. Está documentado crecimiento de caché de prompts con entradas diversas. Son antecedentes para una hipótesis sobre residencia y presupuesto de memoria. Por sí solos no indican qué memoria marginal se requiere por slot o cuántos estudiantes puede atender simultáneamente la estación.

## 3. Arquitectura actual y contraste de ambas iteraciones

Se abrió y renderizó [dibujo excalidraw.svg](<../../Semana 17/dibujo excalidraw.svg>), del directorio hermano Semana 17. Su SHA-256 es 446eb242eabd5fa44cbea7b409a7dedd81fef0860a3c2499818db5a090dd423c. La primera iteración muestra Axum, cuatro agentes y un único Ollama Qwen 3.5 4B. La segunda añade frontend, cuatro grupos de cinco estudiantes, cuatro rombos entre actores y grupos y un quinto rombo común entre Ollama y los agentes. Las flechas ascendentes representan retorno de resultados. En runtime las solicitudes bajan desde el navegador y regresan por la conexión HTTP y el acuse correlacionado del worker.

La primera iteración representa bien el motor compartido. Para analizar capacidad faltan la cola duradera de evaluación, SQLite, rutas literales, estado por sesión y la frontera IPC. En la segunda iteración, un rombo superior entendido como distribuidor de resultados ya está representado por la sesión, autorización del intento, correlación y conexión de respuesta. Si se entiende como repartidor de cómputo, cada agente hoy tiene un solo canal y conserva el tipo de caso asignado. Su interpretación útil es ordenar trabajo por intento y controlar admisión. En el rombo inferior, con un destino físico para Ollama, la función decisiva es dosificar inferencias y clases. Los cinco iconos sirven para pensar en simultaneidad en el aula. El diseño no aporta plazo, tasa de llegada o medida de que cinco sea el nivel óptimo.

```mermaid
flowchart LR
    UI["Frontend y Nginx"] --> A["Axum y sesión"]
    A --> D[("SQLite · intentos, turnos, operaciones y entregas")]
    A --> L["Sugerencias y hechos aprobados"]
    L --> D
    A --> S["Supervisor · mutex por agente"]
    D --> E["Cola persistente de evaluación"]
    E --> S
    S --> LR["Worker LR"]
    S --> NA["Worker Nannu"]
    S --> DA["Worker Dan Sparks"]
    S --> EV["Worker evaluador"]
    LR --> O["Ollama · Qwen3.5 4B"]
    NA --> O
    DA --> O
    EV --> O
    S --> V["Correlación, revisión y validación"]
    V --> D
```

### 3.1 Procesos, dependencias y ruta crítica

[compose.yaml](../compose.yaml) inicia el frontend, un preparador SQLite que termina, Axum y el contenedor de inferencia. El frontend publica 8080 en loopback y remite /api al backend interno 8081. Hay volúmenes separados para datos y pesos. [sircle.rs:100](../backend/src/bin/sircle.rs#L100) crea listener, supervisor, cliente de estado y tarea evaluadora. Los cuatro hijos ejecutan el mismo binario con subcomando trabajador. [trabajadores.rs:18](../backend/src/app/trabajadores.rs#L18) consume peticiones de su canal y espera una inferencia antes de procesar la siguiente. [supervisor.rs:160](../backend/src/agentes/supervisor.rs#L160) enmarca JSON por línea, con límite de lectura de 1 MiB por mensaje. Ese límite contiene un mensaje individual. Las tareas que esperan el mutex no tienen un cupo de admisión equivalente.

[state Rust](../backend/src/app/estado.rs#L43) abre una conexión SQLite por cierre y despacha las consultas a spawn_blocking. [sqlite.rs:44](../backend/src/sqlite.rs#L44) configura cinco segundos de busy_timeout y activa claves foráneas. El código no establece WAL. La auditoría observó el journal delete. La reserva inicial y la confirmación final usan transacciones independientes. El tiempo de procesamiento del modelo queda fuera de ambas. Bajo ráfaga hay contención de escritor, de hilos bloqueantes y de conexiones. La presión visible en latencia puede empezar aunque Ollama permanezca desocupado, especialmente con sugerencias literales, escrituras de valoración y finalizaciones simultáneas. WAL permitiría probar mayor coexistencia de lectura/escritura en disco local y sigue permitiendo un solo escritor. Un experimento serio registra SQLITE_BUSY, duración de transacciones, checkpoints y crecimiento del journal. [SQLite WAL](https://www.sqlite.org/wal.html)

[supervisor.rs:82](../backend/src/agentes/supervisor.rs#L82) crea una tarea separada para terminar el intercambio aunque se cancele la espera del cliente. Consumir su acuse protege el siguiente mensaje del canal de una respuesta pendiente. El timeout empieza después de tomar el mutex. En consecuencia, el plazo que percibe el estudiante puede agotarse mientras la solicitud aún espera el canal. La conexión Reqwest declara 5 s, el chat normal 180 s y su IPC 192 s. Evaluación usa 520 s de chat y 532 s de IPC. Los inventarios previos/posteriores tienen hasta 5 s por solicitud y el proxy interno tiene 600 s entre lecturas. El método inventario del supervisor toma esos mismos mutexes, pero el router vigente no lo llama. /api/estado consulta SQLite y /api/tags. Un diseño futuro debe mantener la sonda de salud fuera de la espera del carril IPC y distinguir vida del proceso, disponibilidad de aceptación y saturación.

[entregas.rs:44](../backend/src/modules/evaluacion/entregas.rs#L44) confirma una entrega congelada y sus referencias. [trabajos.rs:28](../backend/src/modules/evaluacion/trabajos.rs#L28) procesa un elemento por vuelta con un segundo de sueño, reclama un trabajo elegible por creación e ID, y deja una toma con vencimiento. [trabajos.rs:88](../backend/src/modules/evaluacion/trabajos.rs#L88) reprograma a 15 s cuando corresponde. La visita de SQLite parte de la rúbrica y evidencia congeladas. El acuse al entregar y el resultado evaluado tienen ID, estado y reloj distintos. Un reintento debe conservar la identidad de entrega y obtener su propio token de toma. Un error semántico permanente merece política distinta de una caída de red transitoria para evitar reintentos que consuman el único presupuesto.

## 4. Graphify y trazabilidad

Se consultó el mapa Graphify disponible con su entorno local. El informe [GRAPH_REPORT.md](../graphify-out/GRAPH_REPORT.md) registra **1913 nodos, 4908 aristas y 111 comunidades**. Los nodos y aristas representan código, configuración y dependencias estáticas. La latencia, condición de carrera y cantidad de procesos concurrentes se corroboran con ejecución o por inspección de controles específicos.

```sh
.graphify-venv/bin/graphify path 'api.ts' 'qwen3.5:4b'
.graphify-venv/bin/graphify query 'Supervisor WorkerClient entrevista ollama evaluador contexto SQLite'
```

La ruta mínima extraída contiene cinco saltos: api.ts → Nginx del frontend → servicio Compose backend → sircle.rs → ollama.rs → Qwen3.5:4b. Graphify informó dos rutas igualmente cortas y clasificó la mostrada como EXTRACTED. La consulta BFS con profundidad dos localizó 520 nodos antes del recorte de impresión. Entre ellos aparecen Proceso, Peticion, Acuse, ContextoEntrevista, invocar, contexto_vigente y confirmar_actor. El atajo sircle.rs → ollama.rs incluye el cliente de estado. Para explicar entrevista se expande con el controlador Axum, reserva, supervisor, trabajador y validación.

| Tramo | Fuente | Afirmación comprobable |
| --- | --- | --- |
| Sesión | [sesiones.rs:26](../backend/src/modules/acceso/sesiones.rs#L26), [sesiones.rs:57](../backend/src/modules/acceso/sesiones.rs#L57) | Cookie, identidad y expiración se resuelven en SQLite |
| Reserva | [turnos.rs:72](../backend/src/modules/entrevista/turnos.rs#L72), [operaciones.rs:34](../backend/src/shared/operaciones.rs#L34) | Se identifica por ámbito, propietario, clave y huella |
| Contexto | [contexto.rs:35](../backend/src/shared/contexto.rs#L35), [hechos.rs](../backend/src/modules/entrevista/hechos.rs) | Hasta tres intercambios por dueño, intento, agente, caso, versión, fase y voz |
| Transporte | [mensajes.rs:31](../backend/src/agentes/mensajes.rs#L31), [supervisor.rs:88](../backend/src/agentes/supervisor.rs#L88) | Cabecera tipada y mutex mantenido durante el RPC |
| Motor | [ollama.rs:89](../backend/src/modules/entrevista/ollama.rs#L89), [ollama.rs:132](../backend/src/modules/entrevista/ollama.rs#L132) | Dos inventarios, un chat, huella verificada, salida de ID |
| Confirmación | [turnos.rs:228](../backend/src/modules/entrevista/turnos.rs#L228), [turnos.rs:319](../backend/src/modules/entrevista/turnos.rs#L319) | Acuse, revisión, pertinencia y persistencia controlan publicación |
| Evaluador | [trabajos.rs:37](../backend/src/modules/evaluacion/trabajos.rs#L37), [inferencia.rs:20](../backend/src/agentes/evaluador/inferencia.rs#L20) | Cola durable, toma, evaluación de evidencia y persistencia del resultado |

Para actualizar el mapa reproduciendo el inventario de archivos, se puede ejecutar la herramienta de README en una copia temporal y registrar el tamaño y tipo de aristas. Un cambio de densidad al agregar documentos no demuestra que haya cambiado el camino del turno. El diagrama Mermaid de §3 representa relaciones operativas comprobadas en código y complementa la ruta estática mínima.

## 5. Bibliografía aplicada

### 5.1 Qwen, prefill, generación y estados de memoria

El artefacto de Ollama es Qwen3.5 4B GGUF Q4_K_M, tag 4b y digest de repositorio fijado. La ficha del modelo abierto documenta un contexto arquitectónico mucho mayor que los perfiles de servicio y una arquitectura híbrida. El peso del archivo de registro, el contexto entrenado y el contexto entregado al slot son dimensiones diferentes. La cuantización de pesos afecta almacenamiento, transferencia y calidad. La cuantización del estado KV depende además del runtime y requiere una regresión del conjunto de clasificación y citas. [Qwen3.5-4B](https://huggingface.co/Qwen/Qwen3.5-4B) · [Ollama Qwen 4B](https://ollama.com/library/qwen3.5%3A4b)

En prefill se procesa el prefijo de entrada y se construye estado intermedio. En decode se emiten elementos uno a uno. Dos trabajos con igual número de conexiones pueden tener cantidades de entrada y salida dispares. El evaluador genera varios campos y citas por criterio, mientras que los actores generan un ID. El backend pide stream:false y la UI espera confirmación. La API Ollama informa prompt_eval_count, prompt_eval_duration, eval_count, eval_duration y load_duration. TTFT es útil en una prueba directa con streaming y no equivale al tiempo hasta el turno confirmado. Una resta entre tiempo de API y total de motor puede incluir IPC, inventarios, espera, red, SQLite y reloj. Para atribuir cada fase hay que añadir eventos en las fronteras. [Ollama API Chat](https://docs.ollama.com/api/chat)

Hay memoria mapeada de pesos, estado activo por secuencia, buffers de procesamiento, caché de prefijos, historial y páginas de archivo del SO. RSS suma mapas por proceso, PSS reparte mapas compartidos y la cuenta de cgroup añade categorías anónimas y de archivo. Las cifras no se agregan directamente como mediciones intercambiables. PagedAttention ilustra reducir fragmentación y compartir bloques KV por prefijos comunes. Los resultados provienen de un sistema con otra gestión y otros aceleradores. La lección local es acotar contexto, medir asignación real y no ligar slots a sesiones abiertas. Para atención estándar, una aproximación por token es dos estados por capa, por cabezal KV, por dimensión y bytes por elemento. A eso hay que sumar buffers, arquitectura híbrida y estado recurrente. El log y PSS son la comprobación para Qwen. [Kwon et al., SOSP 2023](https://arxiv.org/abs/2309.06180)

La caché ayuda cuando el prefijo coincide de manera exacta en tokens, plantilla y modelo. Reglas estables del actor ofrecen oportunidad de reutilización. Los antecedentes privados deben provenir de la consulta por propietario, intento y fase. Una caché de aplicación que almacene selección o respuesta requiere claves con versión, prompt, voces y límites de privacidad. Medir la eficacia bajo payload repetido y bajo payload alternante evita atribuir la deduplicación de estado a una reducción de coste de una clase completa. Medir memoria tras descargar distingue residencia de pesos y caché de archivo. Durante una clase son relevantes la disponibilidad y el límite de memoria al cabo de muchos prefijos. [Ollama FAQ](https://docs.ollama.com/faq)

llama-bench permite medir prompt processing y decode variando hilos, profundidad, lote y tokens. llama-server documenta slots, caché y continuous batching. Los benchmarks de otros modelos, de ejecución directa o de GPU sirven para elegir hipótesis. Se necesita conservar el GGUF, digest, plantilla, contexto y gramática para aproximar el camino del producto. DistServe mide interferencia prefill/decode y optimiza goodput bajo SLO. Introducir pools físicos para cada fase en una sola CPU añadiría transferencia y coordinación. Para esta investigación su contribución útil es justificar métricas separadas y la réplica real con mezcla de evaluaciones y entrevistas. [llama-bench](https://github.com/ggml-org/llama.cpp/tree/master/tools/llama-bench) · [llama-server](https://github.com/ggml-org/llama.cpp/blob/master/tools/server/README.md) · [Zhong et al., OSDI 2024](https://www.usenix.org/conference/osdi24/presentation/zhong-yinmin)

### 5.2 Equidad, scheduling y worker pools

FIFO preserva la antigüedad en la cola definida. Un trabajo evaluador largo delante de muchas preguntas cortas causa bloqueo de cabecera. Round Robin por intento corta la ventaja del alumno que emite más rápido, pero turnos con trabajos de coste desigual producen distinta ocupación. Weighted Fair Queuing ordena por etiqueta virtual de finalización que considera peso y coste. Deficit Round Robin carga coste a un saldo que se acumula entre rondas, lo que ayuda a admitir trabajos indivisibles de tamaño diferente. Los trabajos que ya cruzaron hacia Ollama pueden no ser expropiables. Con un slot, elegir cuándo empezar una evaluación constituye la principal decisión. El punto de partida menos complejo es FIFO por clase con orden por intento, cota de pendientes, envejecimiento y un presupuesto global. [Demers, Keshav y Shenker](https://doi.org/10.1145/75246.75248) · [Shreedhar y Varghese](https://www.cs.bu.edu/fac/matta/Teaching/cs655-papers/DRR.pdf)

Virtual Token Counter propone contabilizar trabajo por tokens input y output para medir equidad entre clientes. La equivalencia local puede estimar coste de prefijo más un presupuesto de salida por clase y corregirse con métricas del motor. Un índice de Jain sobre fracción atendida vale más que contar turnos brutos cuando dos alumnos tienen reflexiones distintas. Deben conservarse p95 y máximo por estudiante, antigüedad de la cabeza de cada clase, proporción de alumnos dentro del SLO y duración de períodos sin progreso. Una media homogénea de toda la clase puede encubrir esperas agudas de una voz. [Sheng et al., OSDI 2024](https://www.usenix.org/conference/osdi24/presentation/sheng)

Tokio provee un canal mpsc acotado y un semáforo FIFO. El canal puede ejercer backpressure y suspender al productor, pero miles de productores esperando su propio envío también acumulan estado. La admisión debe limitar antes de construir prompts completos y decidir qué respuesta visible usar al llenarse. El semáforo contabiliza concurrencia y no constituye planificación de equidad por alumno. Un acquire_many delante de otros trabajos puede bloquear la cabeza aun con algún permiso libre. Un pool de workers limita tareas equivalentes y prepara sustitución o reinicio, pero el permiso de worker sigue siendo distinto de un permiso del motor. En un servicio con un solo runner conviene registrar qué buffer acumula, reducir capas de cola y mantener un presupuesto de punta a punta. [Tokio mpsc](https://docs.rs/tokio/latest/tokio/sync/mpsc/index.html) · [Tokio Semaphore](https://docs.rs/tokio/latest/tokio/sync/struct.Semaphore.html)

### 5.3 Protocolo, idempotencia y pruebas

El propietario, ámbito, clave y huella de contenido identifican una intención. Una repetición confirmada devuelve su resultado y una repetición con cuerpo diferente debe producir conflicto. Un trace ID vincula observabilidad entre procesos y no concede autorización. El token de toma del evaluador distingue ejecuciones de una entrega durable. Cuando el navegador pierde su clave y repite con otra, puede emitir una nueva intención pese a que el usuario vea el mismo texto. Sincronizar estado pendiente y acuse cambia el contrato de recuperación y requiere pruebas de navegador y servidor. [W3C Trace Context](https://www.w3.org/TR/trace-context/) · [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110.html#name-idempotent-methods)

El modelo cerrado refleja que el estudiante piensa y espera el turno antes de preguntar de nuevo. Ante degradación, ese mismo patrón baja la demanda ofrecida y puede ocultar saturación. La prueba abierta genera llegadas según calendario independiente de latencia. Un pool de cliente finito puede añadir cola del generador y conviene registrar su retraso o iteraciones descartadas. Las ráfagas representan el inicio de una práctica o una instrucción docente común. Capacidad sostenible exige una prueba prolongada con mezcla estable y ventanas para detectar colas y memoria crecientes. Percentiles de éxito y tasa de error deben salir juntos, y una prueba con cinco observaciones tiene p99 empírico igual al máximo con rango más próximo. [Grafana k6, carga abierta y cerrada](https://grafana.com/docs/k6/latest/using-k6/scenarios/concepts/open-vs-closed/) · [Grafana k6, pruebas automatizadas](https://grafana.com/docs/k6/latest/testing-guides/automated-performance-testing/)

## 6. Metodología, hipótesis y criterios previos

Se distinguen **registrados** (identidades), **sesiones abiertas** (tokens vigentes), **intentos abiertos** (estado pedagógico), **activos** (identidades con actividad en una ventana), **pendientes** (solicitudes aceptadas que aún carecen de resultado terminal) e **inferencias simultáneas** (trabajo ejecutado por el motor). El número de POSTs simultáneos en un proxy mide trabajo ofrecido. Para saber cuántos están ejecutándose y cuántos esperan se requieren eventos de slot del runner. Un chat activo en el doble sólo mide ejecución bajo sus permisos.

| Hipótesis | Predicción y comprobación |
| --- | --- |
| H1 · El IPC del agente es serial | Ráfagas LR tendrán un único chat activo incluso con cuatro permisos en el doble. Antes del motor crecerá la espera |
| H2 · Distintos actores se solapan | Tres agentes producirán hasta tres chats de entrevista en paralelo. Un permiso en el doble trasladará espera hacia su cola |
| H3 · La persistencia cruza reinicios | Misma cookie y nueva cookie del mismo alumno obtendrán la misma vista confirmada. Identidades ajenas obtendrán 403 |
| H4 · El mismo intento usa concurrencia optimista | Dos claves pueden preparar la misma revisión. La confirmación revalida el contexto y puede rechazar la segunda |
| H5 · Evaluación compite globalmente | Sus trabajos pueden coexistir con HTTP y workers de entrevista a la vez. Con un único slot, su coste aplaza el siguiente despacho |
| H6 · Capacidad funcional precede a fallo absoluto | Una ráfaga puede confirmar todas las operaciones y aun exceder p95, p99 o el presupuesto de recursos |
| H7 · Un proxy con un upstream no produce cómputo | La tasa máxima depende del recurso y de la agenda. Una réplica física exige medir un destino adicional real |

**Objetivos provisionales.** Turno libre breve p95 ≤25 s y p99 ≤40 s, p95 previo a inferencia ≤10 s, confirmación técnica ≥99% en consultas válidas. Estos límites discuten una experiencia interactiva basada en la referencia de aproximadamente 14 s y reservan para cola menos que el coste del propio servicio. Literal p95 ≤0,5 s y p99 ≤1 s. Complejo p95 ≤45 s, con calificación aparte. Evaluación p95 ≤1 s de acuse y ≤5 min desde entrega a resultado como objetivo de revisión asincrónica. Detener escalado real por error, primer tramo p95 >40 s o memoria disponible <2 GiB. Margen operativo propuesto ≥3 GiB disponibles, sin swap activo sostenido, OOM, datos perdidos ni pendiente creciente tras drenar. Un piloto funcional exige cero cruces observados y conservación de 100% de confirmaciones. Son criterios de investigación y requieren aprobación docente antes de adquirir carácter de SLO.

**Calidad.** Para una prueba futura de aceptación, exigir ≥95% de hechos esperados en consultas respondibles etiquetadas, ≥95% de abstenciones correctas en las de fuera de guion y cero contradicciones graves publicadas. Fijar juicio, evidencia y voz/versiones esperadas por ficha. Dos anotadores para el evaluador leen evidencia congelada y comparan exactitud de citas y pertinencia de mejoras. Cero contaminaciones en n ensayos independientes admite aproximadamente 3/n como límite superior de una proporción al 95%. El patrón repetido del banco genera dependencia entre muestras. El cálculo sólo da una noción de órdenes de magnitud y justifica variar estudiante, caso, reinicio y ruta.

**Escalera.** Probar 1, 2, 3, 5, 10, 15, 20, 30, 50, 75 y 100 con el doble, hasta tres réplicas por tamaño. El intento y la cuenta se crean antes del tramo. Los estudiantes vuelven a aparecer en escalones siguientes, acumulando historia. Las réplicas mantienen backend, DB y código, y varían ruido de perfil y tiempo de llegada. Los percentiles se calculan con rango más próximo entre éxitos. Throughput de la ráfaga se calcula como 60 por confirmados dividido por intervalo entre primera salida de cliente y última respuesta. Es un pico de ventana corta. Throughput sostenible procede de tiempo transcurrido de ventanas de mezcla estable.

**Instrumentación.** Registrar comienzo y fin de HTTP desde reloj monotónico. El doble registra llegada a /api/chat, adquisición de permiso, fin, operación, bytes y marcadores. El pre-engine incluye recepción Axum, reserva, IPC e inventario anterior. Atribución exacta de espera en el lock requeriría timestamps Rust adicionales. El banco prueba un permiso y cuatro permisos en el doble con el mismo binario. El estimador de CPU por ticks tiene resolución de 10 ms típica y se expresa como núcleos lógicos equivalentes por intervalo. RSS, PSS, SwapPss y MemAvailable se muestrean periódicamente. Los máximos son máximos muestreados. Se registra además el entorno del cargador y memoria del motor cuando hay un runner real.

**Diseño de pruebas adicionales.** Reflejar cargas abiertas, cerradas y un escalón de alumnos que sólo consultan vista sin inferencia. Intercalar varios perfiles de longitud y una pregunta de frontera sin publicar respuesta fuera de guion. Ensayar runner descargado y residente con prefijo diverso, además del control de repetición. Variar workers (1 por voz, después 2 para LR en un artefacto experimental), slots reales (1 → 2 y 4 sólo si hay margen), número de hilos y perfil de 2048/4096. Mantener en cada comparación un factor de cambio o explicitar confusores. Probar una entrega que coincide con una ráfaga y otra fase con lotes de evaluación independientes. Las horas de resistencia forman parte de la validación de capacidad sostenible, mientras las ventanas breves caracterizan picos, límites de la herramienta y regresiones.

## 7. Agentes y subcargas

**LR** contiene dos hechos iniciales de ensayo. La intención principal selecciona lr-inicio para cronología de falta de aire y la compleja del banco solicita antecedentes familiares. La sugerencia literal inicio activa una ruta sin chat cuando coincide exactamente. La pertinencia de una alusión puede fallar con un ID válido porque la pregunta actual carece de las raíces que el validador espera. Más memoria por sí sola no elimina ese fallo. Cada estudiante necesita correlación y una cadencia viable. Todos los estudiantes de LR comparten un mutex aun si sus intentos son independientes.

**Nannu** permite dos voces, paciente y acompañante, dentro del mismo canal. El caso positivo de paciente ejercita dolor y la segunda voz puede responder tos productiva. Las dos voces se separan en el contexto y compiten por el mismo worker. Cambiar de voz en la misma entrevista puede excluir los intercambios de la primera por decisión de alcance y no implica pérdida de filas. La prueba principal de capacidad con Nannu conserva su voz paciente. La matriz clínica posterior debe incluir ambas voces y preguntas que confundan condición y destinatario.

**Dan Sparks** tiene un hecho inicial en el ensayo. Se usa la pregunta de inicio de dificultad respiratoria. Para calidad en Qwen, se requieren negativos y paráfrasis que distingan actividad inicial, tiempo de aparición y antecedentes ajenos. Que sólo haya un candidato facilita una prueba de integración y puede elevar el acierto aparente con un selector sintético. El tamaño de historia y la carga del equipo siguen siendo factores en la latencia.

**Evaluador** procesa entregas por unidad de tiempo. El estado de un estudiante puede seguir siendo activo en interfaz mientras espera la publicación, y el cálculo conserva su propio ciclo de vida. La mayor salida histórica explica por qué hace falta comparar coste de token de salida, tiempo de cola y ocupación. La puntuación y citas requieren verificación contra el material congelado. La respuesta sintética sirve para comprobar que la forma JSON llega al worker y que las escrituras de resultado pueden coexistir con las de entrevista.

## 8. Aislamiento, orden y recuperación

Una sesión dirige a una identidad, el intento liga identidad con caso y versión y la cabecera IPC incluye intento, operación, agente, fase y voz. El motor recibe X-Sircle-Operacion. El servidor distingue entrega_id y toma_id para evaluación. El callback correlaciona antes de publicar y vuelve a verificar revisión y estado. El ID de operación pertenece a dominio e idempotencia. Un ID de traza por ejecución serviría como observación adicional y facilita detectar duplicados reales en el motor.

```mermaid
sequenceDiagram
    participant E as Estudiante
    participant A as Axum
    participant D as SQLite
    participant W as Worker
    participant Q as Ollama
    E->>A: Turno con cookie y clave
    A->>D: Autoriza, recupera o reserva y lee memoria
    alt Turno libre
        A->>W: Cabecera y memoria por IPC
        W->>Q: Inventario, chat y control de digest
        Q-->>W: ID estructurado
        W-->>A: Acuse correlacionado
    else Literal
        A->>A: Hecho aprobado
    end
    A->>D: Revalida y confirma turno, traza y acuse
    A-->>E: 201 nuevo o 200 recuperado
```

La prueba de cinco alumnos asigna E1 a preparar y finalizar, E2 a iniciar con memoria vacía, E3 a medición intermedia y turno, E4 a preguntas sucesivas, y E5 a consulta extensa de antecedentes. Los turnos libres se marcan con un nonce sintético por sesión, del patrón PVXddddZ. Para cada operación se compara marcador de pregunta, memoria saliente, ID de operación, intento devuelto y fila. Las respuestas aprobadas pueden coincidir textualmente entre intentos porque provienen de un hecho compartido. Una coincidencia de texto por sí sola resulta insuficiente como verificación de identidad. Los GET cruzados buscan acceso de cada alumno a las vistas de los otros cuatro. La vista se vuelve a pedir con la sesión previa y con nueva sesión del mismo propietario tras reiniciar.

Dos claves iguales y cuerpo igual pueden producir un 202 pendiente y después recuperar el acuse 200. La misma clave con otro cuerpo debe dar 409. Dos claves distintas para el mismo intento preparan potencialmente el mismo estado antes de adquirir el canal. El mutex serializa RPC por agente, pero el orden de HTTP y de confirmación depende de actividades concurrentes, reserva y revisión. Es necesario comprobar el orden persistido, la cantidad de invocaciones y qué vio cada solicitud. El diseño propuesto adquiriría un permiso lógico de orden antes de construir el contexto y lo conservaría hasta alcanzar estado terminal. Un intento independiente podría conservar su propio turno en cola sin invadir datos de otros.

El cierre de socket antes de recibir la respuesta tiene más de un desenlace posible. Antes de reserva no debe crear efecto durable. Después de reserva, el IPC puede continuar aunque el futuro HTTP se cancele. Después de commit, el acuse puede no llegar y el reenvío tiene que recuperarlo. El banco observa la reserva y cierra TCP. El plano de producto debe cubrir cierres antes de commit, después de commit, durante la espera y reinicio abrupto. Hacerlo con una base aislada mantiene los datos reales y permite cotejar el detalle de cuántos turnos se guardaron. Hay que distinguir recuperar identidad e historial de reanudar automáticamente un cálculo en curso.

## 9. Capacidad global de Ollama

[inferencia/Dockerfile](../inferencia/Dockerfile) fija Ollama 0.40.5. [preparar.sh](../inferencia/preparar.sh) verifica digest y una generación neutral en 2048 antes de abrir [su proxy](../inferencia/servidor.conf). Compose no fija hilos, slots o caché. La aplicación solicita temperatura 0, think:false y keep_alive de diez minutos. Entrevista usa num_ctx 2048 y num_predict 72. Evaluación pide 4096 y 1400. OLLAMA_NUM_PARALLEL, OLLAMA_MAX_QUEUE, OLLAMA_MAX_LOADED_MODELS, caché y límites efectivos se comprueban contra la versión y sus logs. El modelo puede cambiar de perfil aun cuando el alias de registro coincide.

El techo de llamadas chat **despachadas** simultáneamente es cuatro en la topología actual, contando al evaluador cuando tiene trabajo. El techo de chats **ejecutados** depende de slots, perfil, memoria y scheduler del runner. El techo de **pendientes** depende del flujo de Axum y el cliente. Un único mutex LR es cuello aun con varios slots. Un pool LR adicional puede descubrir el cuello real de CPU o de memoria y requiere medir goodput. Mantener un perfil de contexto común de 4096 podría reducir cambios de runner o incrementar memoria asignada. Comparar una secuencia 2048/4096/2048 y otra común, con los mismos cuerpos, información de recorte y tags.

Como estimación ilustrativa, mediana histórica 14,252 s equivale a 4,21 turnos por minuto si se la usa como tiempo constante de un servidor serial. Al 70% pasarían 2,95/min. Una evaluación E12 de 147,646 s consume cerca de 10,4 equivalentes de entrevista. Cien alumnos con una pregunta cada 45 s y 20% de invocación libre demandarían 26,67 entrevistas de modelo/min. Una entrega por alumno cada 30 min añadiría 3,33 evaluaciones/min, aproximadamente 34,5 equivalentes/min bajo E12. Estas cifras modelan una hipótesis, sin usar la mediana como media medida ni afirmar que todo feedback demora lo mismo. Cien sesiones abiertas con tres actores activos, 30% de ruta libre y reflexión de 60 s producirían aproximadamente 0,9 chats/min más evaluaciones. Dado el mismo número de sesiones, la demanda cambia con la actividad.

La ley de Little, L = λW, permite revisar consistencia entre tasa, solicitudes pendientes y latencia cuando hay equilibrio. La variabilidad de servicio amplifica el impacto de un trabajo largo sobre FIFO. Un indicador más práctico que aplicar un M/G/1 sin comprobar llegadas es observar ventanas sucesivas donde aumenta la pendiente de cola y se aplana la tasa de confirmaciones útiles, condicionadas por clase. A partir de ahí se busca un escalón anterior con margen y se repite en resistencia.

## 10. Balanceadores, planificación y distribución

| Componente | Identifica o reparte | Ventaja y límite en este proyecto |
| --- | --- | --- |
| Router del dominio | Caso, fase, voz, identidad y asignación | Mantiene el contrato clínico. Un agente diferente no es réplica del mismo caso |
| Administrador de sesión | Dueño, intento y vencimiento | SQLite permite continuidad con el mismo dueño y otro worker |
| Cola por intento | Orden y cupo individual | Impide que un alumno acumule varias instantáneas obsoletas. Cargar memoria al despachar |
| FIFO global | Antigüedad entre solicitudes | Sencillo y auditable. La evaluación larga aplaza turnos cortos |
| Round Robin por intento | Un turno a cada flujo listo | Equidad de acceso, sensible a distinto coste de prefill y decode |
| WFQ/DRR | Coste estimado, pesos y saldo | Opción si FIFO por clases y envejecimiento no consiguen cotas de espera |
| Semáforo global | Permisos simultáneos | Controla admisión efectiva al motor, complementado por una cota de cola |
| Pool de procesos | Worker libre del mismo tipo | Repara sustitución y cuello del IPC si hay capacidad de motor |
| Least Connections | Número de conexiones a upstreams | Útil con varios destinos de coste comparable. Ignora tokens, perfil, espera y temperatura |
| Balanceador HTTP tradicional | Upstream sano en un grupo equivalente | Útil cuando hay destinos alternativos. Con un upstream añade transporte y observación |
| Scheduler de Ollama | Runner, slots, prefill/decode, contexto | Arbitra capacidad física y debe recibir trabajo regulado desde Rust |
| Router de inferencia multinodo | Digest, salud, capacidad y residencia | Permite escalar capacidad física en hosts independientes manteniendo la autoridad del caso en Axum |

Nginx ofrece Round Robin y least_conn. Un upstream con una evaluación pesada puede tener menos conexiones y más trabajo restante. Cuando haya dos hosts de inferencia, repartir según presupuesto medido y residencia aporta una hipótesis mejor que usar sockets como proxy de carga. Para el host único el rombo inferior del diagrama representa mejor un planificador local que una segunda capa de proxy. Una agenda de selección de agentes puede funcionar dentro de Rust con mpsc acotado, permisos, deadlines y métricas. Al escalar a varios hosts, mantener un backend autoritativo y destinos de inferencia sin dependencia de la sesión protege consistencia. Compartir el archivo SQLite por filesystem de red complicaría locking y recuperación. [Nginx load balancing](https://nginx.org/en/docs/http/load_balancing.html)

Distribuir grupos estáticos de cinco por paciente mezcla pedagogía y carga. Rotar estudiantes por estaciones puede ser una política docente legítima si el caso, fase y evaluación siguen el intento correcto. Distribuir dinámicamente trabajos entre réplicas **equivalentes** permite absorber ráfagas sin cambiar material clínico. Si un agente queda inactivo, una cuota estática por actor desperdicia presupuesto que otro podría usar. Con colas separadas por clase y semáforo global, se puede prestar capacidad y a la vez reservar progreso. Con un slot, no iniciar una evaluación larga a mitad de una ráfaga previsible ayuda a las entrevistas pero exige antigüedad máxima para prevenir inanición. Con dos slots, empieza con una evaluación simultánea como máximo cuando hay entrevistas activas y usa mediciones para ajustar.

## 11. Resultados experimentales

### 11.1 Línea base reproducida y disponibilidad de Qwen

| Capa | Valor observado |
| --- | --- |
| Código | ee733de7a03083c3c1492aba041c21ed16ab37de, build release para el banco y debug para cargo test |
| Host | Intel Core i5-12500H, 12 núcleos físicos, 16 CPU lógicas visibles, 16.035.952 KiB RAM, 8.388.604 KiB swap total |
| Sistema | Fedora 45, Linux 7.3.8-300.fc45.x86_64, x86-64, zona America/Santiago, 14 de diciembre de 2026 |
| Alcance de cgroup | cpu.max = max 100000, memory.max = max en el scope visible. Host compartido con escritorio y otros procesos |
| Banco | Python 3.15.2, temporales SQLite en tmpfs de /tmp. Código y originales en Btrfs |
| Backend | Rust y Cargo 1.100.0, Axum 0.8.9, Tokio 1.54.1, Reqwest 0.12.28, Rusqlite 0.37.0 |
| Actores | Cuatro hijos del binario y una API. El banco simula /api/tags y /api/chat |
| Doble normal | 15 ms programados por actor, hasta 4 permisos o 1 en el control. El evaluador sintético usa al menos 350 ms |
| Doble lento | 80 ms programados y 1 permiso. Es un control de serialización |
| Motor solicitado | Ollama 0.40.5, GGUF Q4_K_M, tag qwen3.5:4b, digest d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04 |
| Motor efectivamente nuevo | Binario 0.40.5 localizado entre las imágenes disponibles. Sin los blobs completos y verificados, la inferencia nueva quedó pendiente |

El registry oficial respondió HTTP 200 para el manifiesto con el digest exacto. El manifiesto confirma capas grandes de 2.648.593.216 B y 675.569.120 B. La red del sandbox no resolvía el registro sin autorización. Tras obtenerla, fallaron la transferencia continua por timeout de recepción y la repetición por rangos. Un control de tramo individual devolvió 206 y 8 MiB. La campaña multirango devolvió varios timeouts sin completar las capas. El almacenamiento local visible no contenía esos pesos completos. Docker no tenía socket accesible y Podman intentó escribir en una ruta de ejecución de sólo lectura. Se conservó el manifiesto y los diagnósticos, y se retiraron los blobs parciales del espacio de trabajo. El bloqueo concreto de la ejecución real fue adquirir y verificar los pesos completos. Las cifras reales de este informe corresponden a la auditoría previa y a los ensayos archivados; aquí no se midieron slots, tokens ni PSS nuevos de Qwen.

La suite Rust pasó **71 pruebas**, con **8 ignoradas** de integración y **0 fallos**. En el primer intento los sockets locales dieron EPERM. La repetición autorizada pasó. El primer doble de LR eligió lr-antecedentes-familiares por tomar el primer elemento del enum ordenado por ID. Rust rechazó las **4746** solicitudes de ese control con 503 y la base quedó con cero turnos. El error del selector se conservó como control negativo de pertinencia. La campaña positiva usa un mapeo explícito a lr-inicio y resultados nuevos. Las cifras de 503 de ese banco no describen fallo de escala de una carga válida.

### 11.2 Sesiones abiertas, ráfagas y latencias

La campaña de sesiones dejó **100 sesiones válidas y 100 intentos en atención**. Los once tamaños cubrieron 311 lecturas en total y se observaron HTTP 200 en las 311. En N=100 los p50/p95/p99 de GET eran 237,2 / 265,4 / 267,4 ms. No hubo chats. El PSS Rust inmediatamente tras la ráfaga fue 46,88 MiB y a los diez segundos fue 34,66 MiB. El perfil de aulas debe distinguir esta carga de 100 preguntas de los resultados siguientes.

Los p95 de la tabla son **medianas de tres percentiles de réplica, en ms**. Cada réplica usa un estudiante distinto por intento. Mixto distribuye en rotación LR/Nannu/Dan antes de las peticiones. P1 y P4 son permisos del doble. El tamaño de muestra total es 933 por campaña completa. Las líneas de la última tabla retienen la mediana de los tres valores, con 300 operaciones en suma en el escalón 100. El control lento usa dos réplicas, y la abierta una ventana propia. Los percentiles incluyen sólo confirmaciones y el denominador se muestra.

| N | LR | Nannu | Dan | Mixto P4 | Mixto P1 | Literal |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 24 | 25 | 25 | 26 | 24 | 2 |
| 2 | 45 | 45 | 46 | 30 | 41 | 6 |
| 3 | 66 | 65 | 65 | 33 | 58 | 25 |
| 5 | 106 | 107 | 107 | 63 | 88 | 42 |
| 10 | 259 | 258 | 259 | 261 | 256 | 188 |
| 15 | 660 | 659 | 662 | 759 | 660 | 541 |
| 20 | 1059 | 855 | 668 | 1060 | 956 | 839 |
| 30 | 965 | 782 | 968 | 1067 | 882 | 1148 |
| 50 | 1175 | 1362 | 1169 | 1368 | 1367 | 1451 |
| 75 | 1478 | 2593 | 1669 | 1773 | 2173 | 2449 |
| 100 | 1933 | 1972 | 1945 | 1578 | 1492 | 2154 |

| Campaña | Confirmados / enviados | p50 ms | p95 ms | p99 ms | Confirmados/min | POST activos pico | Chat pico | Pre-engine p95 ms | Cola doble p95 ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| LR | 300/300 | 1005.2 | 1933.2 | 2024.4 | 2878.6 | 100 | 1 | 1910.0 | 0.2 |
| Nannu | 300/300 | 1022.8 | 1971.7 | 2061.7 | 2863.4 | 100 | 1 | 1949.1 | 0.2 |
| Dan | 300/300 | 1015.5 | 1945.2 | 2029.2 | 2919.5 | 100 | 1 | 1922.2 | 0.2 |
| Mixto P4 | 300/300 | 361.9 | 1577.7 | 1972.5 | 2863.2 | 100 | 3 | 1556.1 | 0.2 |
| Mixto P1 | 300/300 | 798.5 | 1491.9 | 1668.9 | 3383.8 | 100 | 1 | 1444.2 | 28.7 |
| Literal | 300/300 | 388.2 | 2153.6 | 2457.8 | 2343.7 | 100 | 0 | — | — |
| Abierta | 1000/1000 | 32.2 | 36.8 | 38.8 | 2399.2 | 2 | 1 | 11.9 | 0.2 |
| Mixto P1 80 ms | 200/200 | 4059.5 | 7687.9 | 8005.6 | 740.6 | 100.0 | 1.0 | 7446.2 | 158.4 |

La razón entre p50 para LR y p50 para tres actores simultáneos a 100 muestra un beneficio de las rutas independientes. El ranking de p95 del control P1/P4 a N alto cambia con las réplicas. La mediana P1 incluso resulta inferior en N=100. El pico de servicio activo distingue el mecanismo de manera más inequívoca que esa diferencia pequeña de latencia. En los dos tamaños iniciales, las medianas de tres agentes con cuatro permisos son 30 y 33 ms para dos y tres alumnos, frente a 41 y 58 ms con un solo permiso. A N alto, el literal puro supera en p95 a ambos controles con chat, pese a hacer cero inferencias. Eso señala otro recurso común. La hipótesis de escritura simultánea y creación de conexiones SQLite encaja con observar una ráfaga de 100 GET de sólo 265 ms p95 y 100 POST literales de 2154 ms. Esta comparación no aísla la causa exacta. Una réplica futura debe medir bloqueo de escritor, tiempo de reserva y thread queue para atribuirla.

El ensayo lento de un permiso y 80 ms programados completa 350/350 solicitudes en cuatro tamaños, con p95 cercano a 7,69 s en N=100. El ritmo final alrededor de 740/min concuerda con 60/0,08 ≈750/min de un servidor sintético, descontando overhead. El crecimiento proporcional de p95 junto con el ritmo que se acerca a su techo muestra **saturación de ese recurso simulado** antes de que se produzca un error. Los ~160 ms de espera interna en el doble son de los tres canales activos que se alternan. La espera previa del resto queda en la ruta Axum/IPC. El resultado depende del tiempo de servicio programado, y Qwen real difiere en coste en varios órdenes de magnitud.

El objetivo provisional de literal era p95 ≤0,5 s y p99 ≤1 s. N=10 lo alcanza en las tres réplicas, con p95 135,61 / 188,48 / 239,48 ms. A N=15, las réplicas dieron p95 442,16 / 642,74 / 541,26 ms y por lo menos dos exceden el primer umbral. La ráfaga de 100 se confirma íntegramente, pero su p95 ~2,15 s rebasa ese objetivo. Por criterio consistente entre réplicas, el **mayor escalón literal que pasó fue 10 en ese perfil de ráfaga**, incluso con 100 estudiantes preparados. Hace falta confirmar valor y causa con más réplicas, mezcla de instrumentos y Btrfs de estación.

### 11.3 Llegadas constantes, reflexión y picos

El ensayo abierto programó **40 turnos/s** durante 25 s con 20 alumnos y rotación de agente. Confirmó las 1000 operaciones, tuvo p50/p95/p99 de 32,2 / 36,8 / 38,8 ms y un máximo de dos POST en vuelo. En ese tramo no hubo retraso evidente de cola del generador por ocupación: el pool tenía 20 hilos y se completaron 2399 turnos/min equivalentes. A 15 ms/turno y un permiso, el servicio programado admite hasta 66,7/s, con ocupación teórica del 60% a 40/s. Los 60 envíos de las tres ráfagas instrumentales iniciales no se sumaron a la ventana abierta.

El ejercicio cerrado de LR duró 180 s de admisión más el drenaje hasta unos 181,69 s de HTTP. Confirmó **9041/9041** en ese tramo, con p50/p95/p99 **1631,5 / 1694,1 / 1715,8 ms** y **2985,7 confirmados/min**. El p95 previo al motor fue 1671,2 ms. Se obtuvo un máximo de 100 HTTP y un único chat simultáneo. Sumando ráfagas iniciales hubo 9974 turnos persistidos. El grupo de reflexión 0,08 s completó 106–107 por alumno, el de 0,35 s completó 92 y el de 0,90 s completó 72–73. Los tres tuvieron 100% de éxito. El índice Jain sobre fracción confirmada es 1 dentro de esta muestra, una métrica trivial ante éxito total que no descarta sesgo temporal. El mayor p95 individual fue de aproximadamente 1,71 s en los tres grupos. El ritmo de atención refleja la ocupación y el descanso, sin brecha de éxito a costa de un grupo. Esta es **resistencia breve del backend**, distinta de sostener una sesión docente de varias horas.

Los PSS máximo muestreados de Rust fueron 39,21 MiB en LR, 33,83 en Nannu, 34,26 en Dan, 34,67 en mixto P4, 35,27 en P1 y 36,56 en literal. En resistencia LR la suma PSS cambió 34,17 → 35,91 MiB y el mayor RSS agregado fue 63,82 MiB. Los ticks observados resultaron 0,469 núcleos lógicos equivalentes de media para Rust durante esa ventana, excluyendo generador y doble. El mínimo de MemAvailable fue ~9,10 GiB. El host ya tenía alrededor de 1,9 GiB de swap ocupada durante las campañas positivas y se movió pocos MiB. SwapPss de los Rust fue cero en las muestras. Una ocupación de swap del host no identifica quién la provocó ni demuestra swap activo sostenido. Las campañas se ejecutaron en el mismo host compartido y algunas se solaparon, por lo que CPU total y diferencias pequeñas de cola están sujetas a interferencia.

### 11.4 Cinco LR, carrera, recuperación y evaluación

E1 confirmó la entrega y obtuvo una evaluación durable en estado terminado. E2 envió su primera consulta con memoria de longitud cero. E3 completó un registro de medición y un turno. E4 completó ocho turnos sucesivos en el doble. E5 ejercitó una pregunta larga sobre antecedentes familiares, con su propio marcador. Hubo tres repeticiones del guion de aislamiento. En la réplica directa con cuatro permisos, 20 chats incluyeron una evaluación y no apareció marcador ajeno. Los 20 GET cruzados devolvieron 403. Las cinco vistas volvieron iguales tras reiniciar con sus cookies y con cookies nuevas, incluyendo los intentos con entrega o medición. Los 17 turnos observados en HTTP 201 estaban presentes y correctamente asignados. SQLite halló 18 filas porque también había confirmado el turno cuyo socket se cerró. El cliente lo recuperó con 200. La comprobación de integridad dio ok, sin FK inválidas.

| Propiedad | Control ejecutado | Resultado observado |
| --- | --- | --- |
| Separación de sesiones | Cinco nonces y cotejo de preguntas/memoria | 0 cruces observados |
| Lectura ajena | 5 × 4 combinaciones | 20/20 HTTP 403 por repetición |
| Duplicada pendiente | Dos requests con misma clave y cuerpo | Una 201 y una 202 |
| Repetición confirmada | Reenvío de la misma clave | HTTP 200 con el mismo turno |
| Clave reciclada | Mismo ámbito y clave con otro texto | HTTP 409 |
| Orden del intento | Dos operaciones nuevas en el mismo intento | Una 201 y una 409, con ambas invocaciones visibles al revisar operaciones |
| Desconexión | Cierre de socket tras observar reserva, espera, reenvío | Un acuse durable antes del reenvío y HTTP 200 al recuperarlo |
| Reapertura | Detener y reiniciar Axum y los cuatro hijos | 5/5 vistas iguales. Con autenticación nueva, 5/5 |
| Evaluación concurrente | E1 entrega mientras otros preguntan | 1 fila durable por campaña y 1 chat evaluador correlacionado |

En la réplica directa, el cuerpo del evaluador permaneció ~350,2 ms en el doble y se solapó **120,2 ms** con un chat de entrevista y **232,8 ms** con un HTTP de entrevista. En la réplica serial, el evaluador simuló ~500,2 ms de servicio, esperó ~106,2 ms por el permiso y se solapó ~500,2 ms con un HTTP de entrevista, con cero solapamiento de servicio de motor. Cambian permiso y latencia programada entre ambos controles. Sirven para distinguir los estratos de concurrencia y mostrar interferencia, y no para atribuir su magnitud a una única variable o a Qwen. El evaluador sintético completa propuestas compatibles con el esquema y puede cumplir validadores. Se desconoce su tasa, juicio y goodput real en entrevista concurrente.

Los controles positivos principales con chats —LR 9974, Nannu 933, Dan 933, mixto P4 933, mixto P1 933, abierta 1060, lento 350— sumaron **15.116** chats sin indicios de marcador ajeno en la memoria capturada. Incluyen historias repetidas y un único tipo de pregunta por caso principal. Las pruebas de aislamiento añaden marcadores y actividades independientes, pero el doble genera la respuesta de manera programada. La alerta de un marcador ajeno sería evidencia relevante en la frontera Axum/Ollama. La ausencia observada sólo cubre los caminos y límites ensayados. El indicador de hecho esperado en las series de integración se mantuvo sin discrepancias en las confirmaciones, con comparación programada y sin juicio humano independiente del motor.

### 11.5 Evidencia real archivada y comparación térmica

[T052 simultaneas.tsv](../specs/001-simulacion-clinica/evidencias/h3/T052/simultaneas.tsv) registra dos peticiones LR separadas por 1 ms. Sus ventanas de API son aproximadamente 22,362 s y 44,161 s. Los intervalos de chat se tocan por unos milisegundos en las marcas de reloj y se encadenan alrededor de la primera confirmación. Ambas lecturas ajenas fueron 403. Esto demuestra ingreso simultáneo y acuses aislados para dos alumnos en aquel ensayo. Para el objetivo provisional de 25 s p95, el peor observado de ese par pasaría de 40 s. En T065 el solapamiento HTTP de dos LR fue 92,069 s antes de la primera confirmación en otra repetición. Son señales de variabilidad, no estimadores actuales de frecuencia de ese problema.

El archivo histórico [T065 p02-p03.json](../specs/001-simulacion-clinica/evidencias/h3/T065/p02-p03.json) documenta Nannu (acompañante) y Dan con el mismo motor, HTTP superpuesto 19,408 s, y tiempos del motor 40,527 s y 19,385 s, con 14 tokens de salida en cada uno. Las trazas tienen voces, intentos e IDs de hechos independientes. /api/ps archivó runner llamacpp, Q4_K_M, contexto 2048 y 0 bytes VRAM. El tamaño de modelo residente informado allí fue 3.077.528.615 B, distinto del tamaño de descarga que incluye otras capas. El solapamiento del HTTP no certifica slots activos del motor. La recuperación de Nannu de T053 incluye PID anterior y nuevo, con una sola fila de turno recuperada.

Para Qwen real, la máxima concurrencia histórica aquí sustentada es **dos alumnos enviando a un agente** y **dos actores recibiendo simultáneamente, dos solicitudes totales**, siempre dentro de esos casos. Los dos resultados de LR ilustran cómo serializar hace posible responder a ambos sin cruce, con perjuicio de cola. La ventana de tres filas y temperatura 0 no garantizan coherencia en una cohorte o en consultas complejas. Un único turno largo histórico excedió 35 s de primer token y 36 s total. No se infieren los resultados de 3, 5, 10 o 100 estudiantes reales, ni el máximo absoluto, óptimo o sostenible de esa estación.

El comparativo frío/caliente histórico quedó descrito en §2. Las mediciones útiles para decisión posterior son cuatro, combinando runner descargado/residente y prefijo repetido/diverso. Al usar el control de prefijo, mantener identidad de la carga sintética y no usar claves de otros alumnos. Iniciar con la prueba secuencial de un alumno y observar temperatura/hilos. Después probar dos intentos LR, dos actores heterogéneos y evaluación coincidente. Si el SLO deja de cumplirse, no se busca el fallo buscando más presión en esa estación. El máximo absoluto queda censurado y el límite funcional se registra con su condición de escalamiento.

### 11.6 Comparación contrafactual de replicación y política

El anexo incluye un simulador discreto determinista, semilla 20261214. Genera 142 entrevistas con costes sintéticos 8, 14 o 30 s y diez evaluaciones de 90 o 145 s. El peso de LR sesga 70% de los estudiantes hacia la misma voz, mantiene una operación activa por estudiante y utiliza un calendario de ráfagas dentro de 310 s. Modela slots equivalentes sin efectos de memoria, batching, CPU o SQLite. La distribución estática enlaza cada tipo de trabajo a un destino fijo. La dinámica acepta trabajos elegibles de cualquier destino libre. Un control con envejecimiento promociona evaluación si espera ≥60 s. Es una prueba de mecanismo y no una medida del servicio de producción.

| Hipótesis simulada | p95 entrevista | p95 evaluación | Drenaje |
| --- | ---: | ---: | ---: |
| 1 slot, workers vigentes, FIFO | 3131,7 s | 2553,0 s | 3485,2 s |
| 1 slot, 2 workers LR, FIFO | 3131,7 s | 2553,0 s | 3485,2 s |
| 2 slots dinámicos, 1 LR, FIFO | 1429,1 s | 1358,9 s | 1754,2 s |
| 2 slots dinámicos, 2 LR, FIFO | 1302,7 s | 1629,0 s | 1835,2 s |
| 2 slots dinámicos, 2 LR, envejecimiento | 1422,8 s | 1195,0 s | 1750,2 s |
| 2 destinos estáticos y 2 LR, FIFO | 1659,4 s | 1218,5 s | 2018,2 s |

Con un slot, añadir un worker deja idéntico el resultado en este modelo. Con dos slots, replicar LR descomprime su canal y puede relegar otras clases. El envejecimiento modifica el reparto de tiempo y favorece la evaluación a costa de latencia de entrevistas. Todos los escenarios están pasados de carga en la traza sintética. Ninguna de sus cifras representa un SLO certificado a partir de costos reales. Esta comparación justifica ensayar recursos y políticas con una prueba abierta que también compute trabajo a tiempo, y evita evaluar un cambio de cola por su capacidad de adelantar una clase a costa de otra.

## 12. Gráficos y control de evidencia

La barra muestra p95 de la ráfaga de 100 para el doble, en segundos. Las seis primeras columnas son medianas de tres réplicas. La séptima es la mediana de dos réplicas lentas. Las curvas de la escalera muestran qué tamaño se ensayó y el avance de saturación antes del fallo. Para la dificultad del producto, usar el eje en segundos de las referencias reales aproximadas de §11.5 con su alcance histórico, en una figura aparte. Colocar ambas cifras en el mismo gráfico daría una falsa comparación de capacidades.

```mermaid
xychart-beta
    title "Ráfaga de 100 · p95 de HTTP confirmado"
    x-axis ["LR", "Nannu", "Dan", "Mixto P4", "Mixto P1", "Literal", "P1 80ms"]
    y-axis "segundos" 0 --> 8.5
    bar [1.933, 1.972, 1.945, 1.578, 1.492, 2.154, 7.688]
```

```mermaid
xychart-beta
    title "LR y turno literal · p95 por tamaño de ráfaga"
    x-axis ["1", "2", "3", "5", "10", "15", "20", "30", "50", "75", "100"]
    y-axis "segundos" 0 --> 2.6
    line [0.024, 0.045, 0.066, 0.106, 0.259, 0.660, 1.059, 0.965, 1.175, 1.478, 1.933]
    line [0.002, 0.006, 0.025, 0.042, 0.188, 0.541, 0.839, 1.148, 1.451, 2.449, 2.154]
```

El punto de saturación del doble lento es visible como un cociente cercano a su techo de 750/min y una latencia final que crece al aumentar la ráfaga. En el control normal mixto aparecen mínimos y máximos por encima de lo esperado por un costeo de un solo recurso. Esta es una señal de que la tasa de ráfaga corta se mezcla con costes de creación de conexiones, contención de escrituras y ruido de host. No hay un nivel único de saturación que valga para el literal, turnos libres y evaluación. Los logs y brutos del [archivo de evidencias](<../2 - evidencias capacidad agentes.zip>) respaldan las tablas. Las bases se excluyeron del archivo y se vuelven a generar con los scripts. Las evidencias anteriores permanecen en el repositorio.

## 13. Matriz de capacidad y decisión de cupo

| Agente o flujo | Mínimo funcional verificado | Máximo observado en esta campaña | Inferencias activas o chats | Consumo y latencia | Calidad y estabilidad | Recomendación |
| --- | --- | --- | --- | --- | --- | --- |
| LR | Un alumno, 201 con doble, y un alumno histórico con Qwen | 100 intentos LR concurrentes por ráfaga con doble. 100 usuarios durante 180 s de admisión en circuito cerrado | 1 chat activo con el worker vigente | 39,21 MiB PSS máximo Rust. p95 ráfaga 100 de 1,933 s. p95 cerrado 1,694 s | 9974/9974 conservados, cero cruces en capturas. Histórico Qwen 30/30 secuenciales con mediana 14,252 s | Un alumno interactivo como inicio de piloto de inferencia. Elevar al pasar repetición real |
| Nannu | Una alumna con voz paciente en doble. Control histórico del acompañante y recuperación | 100 intentos con doble de la voz paciente | 1 canal compartido por ambas voces | 33,83 MiB Rust. p95 1,972 s con 100 | 933/933, integración positiva, ambas voces requieren prueba de carga real | Un alumno interactivo inicial como parte del cupo global |
| Dan Sparks | Un alumno con doble y caso compatible en histórico mixto | 100 intentos con doble | 1 canal | 34,26 MiB Rust. p95 1,945 s con 100 | 933/933, validación del hecho inicial | Un alumno interactivo inicial como parte del cupo global |
| Evaluador | Una entrega sintética y E12 directo histórico | Una evaluación en curso y entrevista activa en la prueba de cinco LR | 1 worker, hasta 1 chat propio | ~350/500 ms programados en la agenda sintética. E12 histórico 147,646 s, 905 tokens de salida | 1 resultado durable en cada réplica sintética. Calidad real concurrente pendiente | Admitir evaluaciones como durables y despacharlas de una en una dentro del presupuesto |
| Global mixto | Un alumno o actor por turno con doble | 100 totales repartidos ~34/33/33 con doble, 311 lecturas de hasta 100 intentos abiertos | Hasta 3 chats de actores en P4. Hasta 1 en P1 | 34,67/35,27 MiB PSS Rust. p95 1,578/1,492 s | Confirmación en 933/933 por configuración con doble. Histórico dos actores, sin certificación de capacidad | Un permiso global de modelo inicialmente, límite por intento y métricas por clase |
| Literal LR | 1 alumno y cero chats | 100 confirmaciones por réplica. 10 fue el mayor escalón que pasó el SLO provisional en todas las réplicas | 0 | 36,56 MiB PSS. p95 N=10 <0,24 s y p95 N=100 ~2,15 s | 933/933, trazabilidad de hecho aprobado | Favorecer rutas literales aprobadas y medir escritura de ráfaga |

**Capacidad absoluta.** En las campañas positivas del backend la prueba se detuvo en el mayor tamaño solicitado, 100. Ningún agente llegó al fallo absoluto con el doble. Con Qwen real, el mayor tamaño simultáneo histórico documentado es dos en los ensayos señalados. Sólo se demuestra que las peticiones de esos casos llegaron y se confirmaron. Ninguna cifra certifica haber alcanzado el fallo real.

**Capacidad funcional.** El mayor nivel sintético para los tres actores dentro de los umbrales de entrevista corta llegó a 100 con el tiempo de servicio programado. Para literal, el SLO provisoriamente más exigente se alcanzó de forma repetida hasta 10 en ráfaga. La operación real de un estudiante funciona según el historial y el trabajo mínimo comienza ahí. Variar prompts y contextos podría incumplir incluso con un solo usuario en los estratos lentos. Los ejemplos reales con dos alumnos LR tuvieron al menos un resultado fuera de 40 s. No hay evidencia para declarar 2 o 5 como óptimo funcional general.

**Capacidad sostenible y óptimo.** La ventana cerrada de tres minutos sólo valida estabilidad breve del backend bajo ese doble y esa mezcla. La máxima sostenible del motor local, la ganancia de slots reales y la calidad bajo carga no están medidas. El valor recomendado por actor es 1 interactivo como puerta inicial, compartiendo un único presupuesto global cuando las voces se combinan. El límite global de estudiantes activos aumenta cuando sólo una fracción necesita inferencia. Un evaluador en segundo plano puede coexistir con la interfaz y bloquear el siguiente permiso de motor. Plan de escalado y condiciones de salida en §§14–15.

## 14. Arquitectura recomendada para una estación y para el aula

```mermaid
flowchart LR
    U["Navegador"] --> A["Axum · autorización y estado de operación"]
    A --> D[("SQLite · fuente de verdad")]
    A --> B["Admisión de inferencia con cota y deadline"]
    A --> T["Turnos literales y herramientas"]
    T --> D
    D --> E["Evaluaciones durables con toma"]
    E --> B
    B --> P["Orden por intento y agenda por clase"]
    P --> W["Pool acotado por agente"]
    W --> M["Permisos globales y destino Ollama"]
    M --> V["Validación y acuse"]
    V --> D
```

### 14.1 Propiedad, contexto y colas

El intento seguirá siendo el ámbito de orden y de memoria. Para el primer prototipo de planificación, fabricar un descriptor pequeño con ID de trabajo, propietario, intento, agente, fase, clave, plazo y presupuesto de tokens. Validar autenticación y precondiciones antes de consumir puesto. Conservar una reserva compatible con el tiempo máximo de espera. Una vez listo el intento, recuperar su versión y revisión actuales, construir candidatos e historial dentro del presupuesto y obtener un permiso del motor. Confirmar con la misma política de correlación y transacción. La API puede expresar pendiente y recuperar estado por clave cuando su contrato lo permita. Los resultados ya confirmados deben seguir llegando por su camino de acuse rápido.

Aceptar a lo sumo una pregunta en ejecución por intento y una espera limitada según lo que soporte la interfaz. Si la misma clave reaparece, resolver la operación existente. Si cambia la clave y el cupo individual ya está ocupado, elegir una respuesta explícita, con instrucción de conservar y reintentar sólo si el plazo lo permite. Guardar prompts completos en espera aumenta memoria y preserva instantáneas antiguas. Encolar descriptor y resolver contexto al comenzar minimiza ese coste. Los cambios de fase concurrentes deben producir una respuesta comprensible, prevenir publicación tardía y permitir volver a preguntar con la voz ahora habilitada.

La adquisición de recursos debe seguir una secuencia que evite bloqueo cíclico. Una implementación sencilla con tarea árbitro elige un trabajo elegible y reserva en conjunto permiso de agente y motor antes de lanzarlo. Devolver ambos al estado terminal, incluso si IPC o motor da error. Si se adoptan dos semáforos independientes y se tiene un permiso mientras se espera el otro, medir pérdida de utilización y evitar que todos los slots queden en manos de tareas incapaces de despachar. Las transacciones SQL tienen un alcance corto y se cierran antes de esperar recursos de la agenda. La evaluación ya tiene un contrato durable que puede usarse como cola de origen, con selección de elegibles y estado de resultado observable.

### 14.2 Política con un slot global

En la primera configuración de validación, un solo permiso de inferencia activa global es un punto de arranque. Con él, la evaluación y entrevista jamás ejecutan concurrentemente dentro del presupuesto de la aplicación. Si una evaluación ocupa 150 s, la cola de entrevistas no puede satisfacer 25 s detrás de ese trabajo. Por eso programar evaluaciones en ventanas de reflexión, después de la parte interactiva o mediante un host de evaluación independiente requiere comparar plazos pedagógicos reales. Un porcentaje mínimo de la ventana o una antigüedad de promoción ayuda a garantizar progreso cuando las entrevistas son continuas. Establecer un máximo de cola por tiempo y trabajo estimado, además de cantidad de elementos.

La arquitectura con un slot debe poder responder de inmediato a tres clases de entradas: trabajo que se admite, petición cuya clave confirma un elemento existente y trabajo cuya cola ya supera el compromiso de latencia. El producto debe exponer la distinción sin atribuirla indebidamente a caída del motor. Para una operación de escritura cuya aceptación tenga efectos duraderos, el acuse sólo debe describir el estado realmente confirmado. Un deadline absoluto guardado en el descriptor permite descartar una entrevista caducada antes de enviar su prompt. Si un trabajo duradero de evaluación vence, se reprograma o remite a revisión según causa.

Un valor inicial para explorar en banco es una pregunta adicional en cola global de entrevista y a lo sumo una inferencia activa. La razón es el antecedente histórico de aproximadamente 14 s por servicio serial y 25 s de objetivo p95. Dos preguntas pendientes de coste semejante acumularían al menos dos intervalos en el peor orden del pequeño grupo. Un cupo 1+1 establece una hipótesis operativa que la réplica real ajustará por servicio y experiencia. Tener evaluación elegible modifica la viabilidad y exige que el árbitro observe la clase activa. Ajustar coeficientes después de medir percentiles por clase, tamaño de contexto y token de salida.

### 14.3 Ensayo de dos slots y varios destinos

Con dos slots, medir primero si permanece un runner, cuál es su contexto total, qué carga va a cada secuencia y cómo cambia el tiempo de prefill y decode por alumno. La ganancia relevante es goodput en el SLO. Si dos secuencias completan más tokens por segundo pero ambas pasan de 20 a 50 s para una entrevista, la política pierde utilidad. Si LR conserva un único canal y la mezcla es 100% LR, añadir slots puede producir cifras iguales. Para identificar la causa, comparar una secuencia de LR con dos actores diferentes y después dos workers LR en un binario experimental. Mantener perfil e insumos iguales y comprobar que ningún límite de contexto sea silenciosamente menor.

Adoptar dos destinos físicos cuando existe capacidad de cálculo independiente y la demanda no cabe en el equipo de referencia. Una primera topología escalable mantiene Axum y SQLite juntos y despliega uno o más Ollama en nodos equivalentes sobre red institucional. El router de inferencia puede comprobar versión, digest, modo CPU y disponibilidad de admisión. Su política puede ponderar cola y residencia antes de cambiar de destino. Priorizar margen y deuda de servicio sobre cantidad cruda de conexiones. El input privado debe enviarse sólo al destino autorizado para el intento y los logs de rutina deben limitarse a información de correlación y métricas. El despliegue de varios backends con una única autoridad de persistencia requiere otro contrato de coordinación y recuperación que excede esta fase.

### 14.4 Escalar hasta cien estudiantes

El escalamiento tiene cuatro niveles funcionales. Primero, cien registrados y asignados. Segundo, cien sesiones e intentos abiertos con GET, mediciones y anotaciones. Tercero, cien participantes con una distribución medida de reflexiones, rutas deterministas y turnos libres. Cuarto, cien preguntas libres en un intervalo estrecho, seguido de un lote de entregas. Verificar el nivel anterior no habilita el siguiente automáticamente. El nivel cuarto puede requerir varios hosts o un cambio de diseño docente incluso cuando el backend local soporta la ráfaga sintética.

En una práctica escalonada, registrar por minuto cuántos estudiantes inician, cuántos preguntan libremente, cuántos usan sugerencias, cuántos vuelven a pedir por timeout y cuántos entregan. Una vez cumplidos los SLO por estación, usar esas distribuciones para simular la mezcla de cien. Preparar tramos con 5, 10, 20 y 30 estudiantes activos, conservando el escalón de 100 sesiones de lectura y valoración, e incrementando la fracción libre sólo cuando los perfiles anteriores mantienen margen. Si el docente puede espaciar los cierres, muestrear los perfiles de evaluación comenzando por lotes pequeños con vencimiento. Cuantificar cuánto desciende la latencia de entrevista después de desplazar la evaluación a la ventana de reflexión.

Con múltiples hosts, asignar a la estación local la interacción verificable y dividir los trabajos elegibles por presión y tiempo restante. Para una cohorte 100% libre con ráfaga simultánea, comparar el presupuesto de demanda serial por instante con el tiempo objetivo, además del promedio. Con 14,252 s hipotéticos por turno, una secuencia de cien tomaría unos 1425 s para vaciarse sin tráfico adicional. Cumplir 25 s con todos sería del orden de decenas de permisos independientes bajo esa simplificación. El cálculo ilustra por qué registrar y admitir cien a la vez no puede entenderse como garantía de latencia de un solo runner CPU. Cambiar a modelos de clasificación especializados, ampliar rutas deterministas revisadas o utilizar CPU/GPU de mayor rendimiento son intervenciones medibles y sujetas a regresión clínica.

## 15. Plan de implementación por fases, sujeto a validación

| Fase | Trabajo acotado | Condición para avanzar |
| --- | --- | --- |
| 0 · Línea base real | Obtener el digest completo en una estación limpia. Registrar versión, hilos, slots, cgroup, frecuencia, perfil y caché | Reproducir un caso positivo de cada actor y una evaluación con sus trazas |
| 1 · Observabilidad | Añadir timestamps monotónicos en admisión, adquisición de mutex, envío IPC, HTTP motor y commit. Exportar colas por clase y contadores de errores | Explicar percentiles con etapas y correlacionar datos sin persistir payloads de alumnos |
| 2 · Orden y admisión | Introducir descriptor por intento, cupo acotado, deadline, backpressure y política de operación existente | Cero respuestas cruzadas, reenvíos correctos y reinicio consistente bajo ráfaga y mezcla |
| 3 · Menor trabajo | Aprobar corpus, seleccionar literales seguros, presupuesto tokenizado, abstención y resumen trazable | Calidad de positivos y negativos en el corpus retenido y menor proporción de invocaciones |
| 4 · Control del modelo | Comparar un slot con dos, variar hilos y perfil de contexto, escalonar evaluaciones | Goodput materialmente mejor en al menos dos réplicas, sin perder margen ni calidad |
| 5 · Escalamiento | Probar cien sesiones abiertas y ola de 20–30 activos. Añadir destinos de inferencia si la tasa medida excede la estación | Cohorte representativa y pruebas de resistencia con margen por caso y clase |

Para fase 0, archivar el manifiesto y digest, variables del servicio, logs de runner, respuesta de /api/version, inventario y lista de modelos residentes. Configurar inicialmente un destino, un modelo cargado, un slot, CPU y un rango de hilos acordado con el host. Confirmar la GPU efectiva con size_vram igual a cero. Establecer una barrera entre campañas si se cambia el motor de perfil. Recargar el modelo entre versiones y conservar evidencia de que se descargó el runner cuando se etiqueta una prueba fría. Ejecutar prefijos repetidos y distintos bajo órdenes alternados. Estos controles permiten auditar la causa cuando la latencia fría excede el SLO.

Para fase 1, usar un ID lógico de operación y un ID de ejecución por intento de procesamiento. Emitir eventos con tipo de agente, voz sintética, tamaño tokenizado, cola, perfil y clase de resultado. Acciones que pueden suceder antes de que el worker obtenga el acuse necesitan evento y motivo propios. El cliente debe distinguir 503 de rechazo clínico, saturación y avería de runner. En las pruebas acumular métricas en muestras temporales y usar claves sintéticas. En operación cotidiana conservar sólo metadatos suficientes para correlacionar y limitar retención de preguntas o evidencias.

Para fase 2, el tratamiento de un mismo intento se prueba con una secuencia que mezcla escritura de nota y un turno pendiente, otra con doble clic y otra con reinicio durante reserva. Cubrir evaluación en cola durante la caída y toma que vence. En un reinicio, determinar qué estados son terminales y cuáles se pueden retomar. Medir si el timeout de proxy y el deadline de aplicación dejan una ventana de recuperación coherente. Pruebas con lentitud forzada deben verificar que un intento que salga de la cola no deje su propio carril bloqueado. La atomicidad de confirmación se toma como requisito de regresión.

Para fase 3, versionar un pequeño corpus por agente, intención y voz. Incluir pregunta directa, paráfrasis, referencia al turno anterior, historia larga, negativa, dos intenciones y solicitud fuera del guion. Separar las preguntas obvias de los negativos ofuscados con palabras clave. Un camino literal sólo se activa cuando contratualmente corresponde la ficha. Para entradas fuera de contexto, evaluar si la respuesta de abstención conserva la ficción y no revela otro caso. Verificar órdenes de memoria según desplazamiento de fase y citas del evaluador de fuentes permisibles.

Para fase 4, ensayar la matriz de factores por bloques. Conservar un baseline con 1 worker y 1 slot por entorno. Aumentar sólo slots para mezcla de casos. Aumentar sólo workers LR con motor de 1 slot para comprobar que el cuello se desplaza sin incremento mágico. Con dos slots y dos workers, exigir ganancia reproducible y varias curvas de contexto. Si un perfil común altera truncamiento o consume memoria alta, volver a perfiles separados y evaluar ventanas temporales separadas. Un canario en banco con flag de rollback permite revertir el nuevo planificador y conservar el esquema de datos.

Para fase 5, la prueba principal debe ejecutarse en la estación docente, con frontend real, browser, interfaz de red local y las demás herramientas de clase habituales. Medir frecuencia y temperatura si se permisos de lectura de esos sensores. La sesión sostenida comienza después de calentamiento y registra derrame y drenaje, además de picos. En el mismo hardware comparar carga abierta de admisión y carga cerrada de experiencia. Para construir un SLO de aula, reportar además los alumnos obligados a reintentar, el percentil del trabajo más lento, resultados pendientes al acabar y proporción de estudiantes sin una respuesta antes del cierre.

## 16. Riesgos y limitaciones

| Riesgo | Evidencia que lo distingue | Control de investigación |
| --- | --- | --- |
| Cola oculta antes del mutex | Mucho pre-engine y poco tiempo de motor | Medir timestamps al entrar y adquirir lock |
| Cuello SQLite antes del motor | También suben latencias literales y tiempos de transacción | Tests en tmpfs y disco objetivo, busy/error/latencia por SQL |
| Revisión obsoleta | Conflicto reproducible con claves distintas, sin datos cruzados | Orden por intento y reconstrucción de contexto en despacho |
| Duplicación tras pérdida de respuesta | Se guardan dos intenciones diferentes pese a texto idéntico | Mantener clave hasta reconciliar estado, cotejar acuses |
| Truncamiento silencioso | Log del runner muestra recorte, catálogo o memoria desaparecen del presupuesto | Presupuesto de tokens, pruebas con consulta larga y negativa |
| Coherencia aparente del doble | Los IDs se generan con expectativas programadas | Corpus retenido con Ollama real, revisión de fidelidad clínica |
| Ráfaga de evaluación | Sube p95 de entrevista aunque las entregas sean 201 | Plazo separado, tasa de toma y política de mezcla |
| Uso de memoria al cambiar perfil | Picos anónimos y carga del modelo al alternar 2048/4096 | Cgroups/PSS al paso, ensayo perfil común y frío/caliente |
| Contención con navegador y otros procesos | Host con varios núcleos ocupados o caída de MemAvailable | Registrar fondo, fases y replicar en estación objetivo |
| Captura demasiado invasiva | El banco Python u observador consume recursos significativos | Muestreo acotado, cliente independiente en réplica de capacidad |

La base de prueba reside en tmpfs. Eso elimina latencia física de fsync y no representa una prueba de recuperación ante pérdida eléctrica. SQLite mantiene la lógica transaccional, el control de integridad y conflictos de revisión en ese medio. Para certificar latencia en disco y persistencia frente a pérdida abrupta se requiere una segunda campaña. Las conexiones HTTP del generador son locales y se abren por petición. Un navegador y Nginx pueden usar otra política de pooling y compresión. El backend release se aproxima al build de producción, pero no se ejecutó toda la topología Compose para el doble. Los resultados no cubren overhead de contenedores, renderizado frontend o jitter de red institucional.

La muestreadora observa PSS de los PIDs Rust, bytes de intercambio y memoria disponible del host. Una muestra cada 100 ms puede perder un pico de corta duración. El cgroup de usuario incluye otros procesos y no atribuye un cambio de host al backend. En la prueba directa futura conviene disponer un scope por motor, conservar pid del runner sucesivo y comparar su RSS/PSS, cgroup memory.current, anon, file, swap y contadores de eventos. La prueba abierta por calendario también retiene un pool finito del cliente. Debe medirse su cola de scheduling y considerar que el cálculo por wall time desde la primera petición puede subestimar retraso de generación previo a entrar a HTTP.

La condición de cero cruces observados es crítica y acotada al corpus, las fases y los puntos de captura. Para una prueba exhaustiva, añadir reconocimiento de canarios en el evaluador, en trazas y vistas, pruebas con cookies de dos pestañas del mismo estudiante y separación de dos fases del mismo caso. La reconstrucción de memoria usa las últimas tres filas. Las preguntas complejas exteriores al guion, las referencias a hechos antiguos y la generación de comentarios del evaluador deben medirse con motor. La utilidad clínica resulta de pertinencia y conservación de fuentes. Un «201» sólo indica que el protocolo confirmó.

La evidencia real histórica procede del mismo repositorio con distinta carga, distintos escenarios de prueba y en algunos casos otro commit. Los números no se combinan estadísticamente con las series del doble. Se necesita una línea nueva real antes de certificar máxima capacidad. El resultado de un solo estudiante como puerta inicial evita comprometer una cohorte y permite comparar efectos aislados. Aumentar a dos, tres o cinco depende de una prueba con el modelo exacto, condiciones y aceptación explícita del curso.

## 17. Conclusiones y anexos de reproducción

El proyecto dispone de aislamiento estructural por intento, operación y voz, y de un modelo compartido con control de consistencia del resultado. El límite serial de cada canal es determinante en entrevista libre para un solo actor. Distribuir trabajos entre agentes distintos puede usar más canales, aunque los cuatro llegan al mismo presupuesto físico. Para el evaluador, una entrega durable y un resultado posterior son dos unidades diferentes y requieren plazos, métricas y control de admisión propios.

Los cinco estudiantes dibujados son un experimento de aislamiento y experiencia, nunca una tarifa por defecto. Cien estudiantes registrados o presentes pueden compartir un frontend con parte de la atención resuelta por rutas deterministas. Cien inferencias simultáneas constituyen otra clase de demanda. El primer cambio propuesto es instrumentación de la ruta actual y orden explícito con admisión acotada en Rust. Las réplicas de workers y la distribución a otros hosts se juzgan cuando la medición determina cuál es el recurso saturado.

### Anexo A · Comandos de entorno y suite

```sh
git rev-parse HEAD
git status --short
rustc --version
cargo --version
lscpu
free -h
uname -a
cat /etc/os-release
CG="/sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)"
cat "$CG/memory.max" "$CG/cpu.max"
env CC=/usr/bin/gcc cargo build --manifest-path backend/Cargo.toml --release --locked --offline
env CC=/usr/bin/gcc cargo test --manifest-path backend/Cargo.toml --locked --offline
sha256sum '../Semana 17/dibujo excalidraw.svg'
```

El cargador usó gcc explícito porque el wrapper ccache de la sesión intentaba escribir en una ubicación de sólo lectura. Los procesos con sockets necesitaron autorización de loopback en el entorno administrado. Se compiló el binario release para las campañas y se conservó el log de regresiones de debug. Las pruebas unitarias de socket inicialmente dieron EPERM por aislamiento del sandbox y se repitieron tras habilitar loopback. El log definitivo registra 71 aprobadas, 0 fallos y 8 ignoradas que requieren integración. La suite comprueba invariantes específicas y las pruebas de carga ejercitan su interacción.

### Anexo B · Banco, archivos y parámetros

Los scripts anexos se ejecutan desde la raíz del repo. La carpeta indicada por cada comando debe ser nueva. Cada prueba prepara automáticamente su propia base. La variable de entorno OLLAMA_URL del subproceso se fija a su doble en loopback. Probar con un motor real se hace con un puerto explícito de instancia desechable, y un proxy de observación local verifica digest antes de empezar. El conjunto de registros no incluye bases, cookies de sesión ni pesos.

```sh
BANCO="$(mktemp -d)"
unzip -q "2 - evidencias capacidad agentes.zip" -d "$BANCO"
OUT="$(mktemp -d)"
python3 "$BANCO/banco/sircle-capacidad.py" "$OUT/lr" --duration 180
python3 "$BANCO/banco/sircle-capacidad.py" "$OUT/nannu" --layout 1
python3 "$BANCO/banco/sircle-capacidad.py" "$OUT/dan" --layout 2
python3 "$BANCO/banco/sircle-capacidad.py" "$OUT/mixto" --layout mixto
python3 "$BANCO/banco/sircle-capacidad.py" "$OUT/mixto1" --layout mixto --slots 1
python3 "$BANCO/banco/sircle-capacidad.py" "$OUT/literal" --literal
python3 "$BANCO/banco/sircle-capacidad.py" "$OUT/abierta" --layout mixto --slots 1 --levels 20 --duration 25 --open-rate 40
python3 "$BANCO/banco/sircle-aislamiento.py" "$OUT/aislamiento"
python3 "$BANCO/banco/sircle-aislamiento.py" "$OUT/aislamiento-serial" doble 1
python3 "$BANCO/banco/sircle-planificacion.py"
```

Los archivos http.json exponen reloj monotónico, intento, pregunta, nombre sintético y respuesta. Chats.json incluye tiempos de llegada/permiso/fin, cabecera de operación, longitud, esquema y métricas si proceden del motor. Resources.json registra PSS, RSS, SwapPss, ticks y disponibilidad de memoria. Summary.json conserva percentiles por réplica. Axum.log permite seguir SIRCLE_TURNO_RECIBIDO, SIRCLE_TRABAJADOR_OPERACION, SIRCLE_INFERENCIA y SIRCLE_TURNO_CONFIRMADO. Las columnas de aislamiento incluyen evidencias de vista, conflicto y resultado durable. La reproducción del análisis no depende de la base original.

### Anexo C · Comandos para ampliar la campaña real

La imagen fijada o un binario de la misma versión se inicia con un directorio de modelos aislado, modo CPU efectivo y puerto de loopback nuevo. El siguiente esquema usa un servidor Docker disponible y un directorio de fuera de la base de datos. Ajustar el puerto de modo que pertenezca exclusivamente a la prueba.

```sh
PESOS="$(mktemp -d)"
docker run --rm --name sircle-capacidad-qwen   -p 127.0.0.1:18434:11434 -v "$PESOS:/root/.ollama"   -e OLLAMA_NO_CLOUD=1 -e OLLAMA_NUM_PARALLEL=1   -e OLLAMA_MAX_LOADED_MODELS=1 -e OLLAMA_MAX_QUEUE=8   -e OLLAMA_DEBUG=1 ollama/ollama:0.40.5
```

En otro terminal de la misma prueba, extraer BANCO según el anexo B y realizar pull de qwen3.5:4b, verificar digest y después ejecutar el banco con --real. No se debe usar una instancia que atiende estudiantes fuera de la campaña. Si el tag cambia, conservar artefacto por huella para que el backend lo acepte. El prefijo de configuración y los datos de arquitectura se archivan con el resultado.

```sh
curl -fsS http://127.0.0.1:18434/api/version
curl -fsS http://127.0.0.1:18434/api/pull   -H 'Content-Type: application/json' -d '{"model":"qwen3.5:4b","stream":false}'
curl -fsS http://127.0.0.1:18434/api/tags | jq -e \
  '.models[] | select(.name=="qwen3.5:4b" and .digest=="d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04")'
curl -fsS http://127.0.0.1:18434/api/ps
OUT="$(mktemp -d)"
python3 "$BANCO/banco/sircle-capacidad.py" "$OUT/LR-real" --real 18434 --levels 1,2,3,5,10,15,20,30,50,75,100
python3 "$BANCO/banco/sircle-aislamiento.py" "$OUT/aislamiento-real" 18434
```

Estos comandos ejercitan los perfiles actuales. El banco directo con --real aplica parada por tramo al incumplir 40 s, perder confirmaciones o registrar <2 GiB al final del tramo. Una campaña de slots mayores requiere un monitor continuo que frene de manera inmediata ante crecimiento crítico. Si se fuerza descarga entre ensayos, enviar keep_alive:0 sólo al motor propio y comprobar en /api/ps que el runner se retiró. Un streaming directo debe conservar la misma solicitud salvo el parámetro stream y comparar primer fragmento no vacío. No cambiar la respuesta de producción del backend para medir un TTFT de laboratorio.

### Anexo D · Fuentes primarias y antecedentes reproducibles

- Fuente de arquitectura y diagnóstico del mismo commit. [Auditoría anterior](<1 - Investigación y Auditoria.md>)
- Guion visual de topología inicial y propuesta. [Dibujo de dos iteraciones](<../../Semana 17/dibujo excalidraw.svg>)
- Inventario de componentes y aristas extraídas. [Graphify](../graphify-out/GRAPH_REPORT.md)
- Semántica de perfiles, contextos y memoria residente. [Ollama FAQ](https://docs.ollama.com/faq) · [API de chat](https://docs.ollama.com/api/chat) · [Modelo Qwen oficial](https://huggingface.co/Qwen/Qwen3.5-4B)
- Herramientas open source para slots y benchmark de CPU. [llama-server](https://github.com/ggml-org/llama.cpp/blob/master/tools/server/README.md) · [llama-bench](https://github.com/ggml-org/llama.cpp/tree/master/tools/llama-bench)
- Trabajos de gestión de estado, costeo y equidad de modelos. [PagedAttention](https://arxiv.org/abs/2309.06180) · [DistServe](https://www.usenix.org/conference/osdi24/presentation/zhong-yinmin) · [Virtual Token Counter](https://www.usenix.org/conference/osdi24/presentation/sheng)
- Políticas de reparto en tiempo y coste. [DRR](https://www.cs.bu.edu/fac/matta/Teaching/cs655-papers/DRR.pdf) · [Nginx upstreams](https://nginx.org/en/docs/http/load_balancing.html) · [Tokio mpsc](https://docs.rs/tokio/latest/tokio/sync/mpsc/index.html)
- Evidencia histórica de concurrencia CPU y recorridos. [T065](../specs/001-simulacion-clinica/evidencias/h3/T065/verificacion.md) · [T052 simultaneidad](../specs/001-simulacion-clinica/evidencias/h3/T052/simultaneas.tsv) · [T053 reanudación](../specs/001-simulacion-clinica/evidencias/h3/T053/reinicio-nannu.tsv)
