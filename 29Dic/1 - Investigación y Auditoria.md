# 1. Introducción

Paciente Virtual SIRCLE es un prototipo docente del Centro de Informática Biomédica de la Universidad de La Frontera. La estación de simulación permite entrevistar a un actor clínico, registrar acciones de valoración, elaborar hipótesis y entregar el razonamiento para revisión. La reunión de avances identificó seis problemas que podrían comprometer el piloto en el computador del laboratorio. Esta auditoría estudia qué mecanismos del prototipo pueden producir esos síntomas, qué se reprodujo y qué mediciones siguen siendo necesarias en la estación objetivo.

Los identificadores P01–P06 de este informe nombran problemas de ingeniería. El catálogo usa P01, P02 y P03 para LR, Nannu y Dan Sparks respectivamente. Cuando se cita una consulta o un resultado se identifica al paciente por su nombre para evitar que una observación del caso Dan se lea como un resultado de persistencia. El material clínico se analiza por su consistencia interna como simulación. La referencia para la respuesta de un actor es su guion y la adaptación aprobada, junto con la fase y la voz del intento.

El objeto peritado es el árbol de trabajo observado el 11 de diciembre de 2026, en particular el código versionado en `ee733de7a03083c3c1492aba041c21ed16ab37de`. El informe documenta también los cambios locales de documentación y herramientas Graphify que ya existían cuando empezó la investigación. Los experimentos usan identidades ficticias y bases creadas para la auditoría. El único entregable añadido al árbol es este Markdown. El anexo incluye el diagnóstico en código para reproducirlo sin depender del directorio temporal de la ejecución original.

# 2. Resumen ejecutivo

- **P01 · Contexto.** La entrevista usa recuperación SQL por intento, versión, fase y voz con un máximo de tres intercambios previos. El cuarto turno ya puede llenar la ventana. En una serie de treinta preguntas breves el contenido se mantuvo entre 1.414 y 1.433 bytes una vez llenas las tres filas. Qwen reportó entre 193 y 414 tokens evaluados de entrada en la serie y no se observó truncamiento. Una prueba de esfuerzo alcanzó 5.195 bytes en los mensajes con el mismo tope de tres filas. El riesgo real es el tamaño de las filas y la ausencia de un presupuesto tokenizado. Una carga de frontera sintética produjo truncamiento efectivo de 2.911 a 1.026 tokens en Ollama antes de llegar al slot, pese a usar preguntas de hasta 1.000 caracteres. El evaluador tiene un riesgo distinto porque incorpora evidencias y argumentos de la entrega sin un recorte por tokens. La repetición literal se puede explicar por el diseño incluso en el primer turno.
- **P02 · RAM.** Hay una API Rust y cuatro trabajadores Rust, todos conectados a un servicio Ollama. El cliente solicita diez minutos de residencia para entrevista y evaluación. El perfil de dos tamaños de contexto puede producir diferencias de asignación del runner. La instancia real activó además una caché de prompts con límite anunciado de 8 GiB, separada de la KV cache del slot. En el doble HTTP la suma de PSS de los cinco procesos Rust aumentó 340 KiB entre el primer y último corte de treinta turnos. Esta prueba caracteriza el backend y deja abierta la explicación del consumo atribuido a Ollama y al host de la reunión.
- **P03 · Persistencia.** SQLite recuperó los treinta turnos después de reiniciar Axum, tanto con la cookie original como con una sesión nueva para el mismo estudiante. Otro estudiante recibió HTTP 403 y su primer turno tenía memoria vacía. Se confirmó una brecha entre el historial que el estudiante puede volver a ver y los fragmentos que el selector puede recordar. También hay un riesgo de reenvío tras perder la clave pendiente del navegador y un contrato de revisión optimista que puede provocar conflictos entre dos escrituras válidas.
- **P04 · Calidad.** Ollama devuelve un ID y el backend publica una respuesta preescrita y trazable, o rechaza el ID. LR tiene dos hechos de entrevista en el material de ensayo. Con memoria disponible, una alusión de prueba se rechazó con HTTP 503 pese a recibir un ID válido, porque la comprobación de pertinencia busca palabras en la pregunta actual y carece de un contrato de referente. La pantalla confundió ese rechazo de validación con indisponibilidad del motor.
- **P05 · Latencia.** Un turno libre aceptado hizo exactamente dos consultas de inventario y una llamada de generación. Un literal aprobado y el reenvío de una operación confirmada hicieron cero llamadas al motor. Incluso una ausencia explícita, como el grupo sanguíneo en LR, dependió del clasificador antes de devolver un texto fijo. El cálculo pedagógico del evaluador tiene su propia cola y política de reintentos. La mediana de 14,252 s con Qwen en los treinta turnos breves se explicó principalmente por prefill, incluso con el runner residente. Reducir las llamadas evitables, medir colas y controlar el trabajo de evaluación aporta más información para el piloto que ajustar un único timeout.
- **P06 · Aprendizaje.** Los mecanismos vigentes son recuperación de información, versionado de material y rectificación docente. Las revisiones corrigen los documentos asociados a la entrega. La construcción de futuros prompts depende de las fuentes y de los datos del intento y carece de un mecanismo que convierta automáticamente rectificaciones en ejemplos o actualice pesos. La primera alternativa viable es un catálogo clínico revisado con regresiones y una evaluación fuera de línea de ejemplos curados.

La prioridad propuesta es medir y clasificar fallos con el menor cambio posible, asegurar persistencia y concurrencia, y luego reducir carga mediante rutas deterministas con abstención explícita. Dimensionar Ollama exige medir arranque, evaluación y conversación en una CPU comparable a la del laboratorio. La clasificación de cada hipótesis y los criterios de salida se detallan por problema.

# 3. Objetivos y alcance

El diagnóstico debe permitir que otro ingeniero examine el mismo commit, reproduzca los hallazgos con una base vacía y decida qué cambio hacer después. Para ello se reconstruyen las fronteras por las que pasan una pregunta y una evaluación, la procedencia de las respuestas, las garantías de escritura, la materialización de memoria y las causas que pueden producir síntomas semejantes desde capas diferentes. Se separan las decisiones para el piloto individual de la validación de veinte estudiantes y la eventual validación de cien sesiones o cien preguntas simultáneas.

El alcance de runtime incluye el frontend TypeScript, su Nginx, la API Axum, workers, SQLite, el proxy de inferencia, Ollama y los activos clínicos necesarios. En el inventario se incluyen también especificación, evidencias históricas, referencias visuales, recursos y catálogo, aunque sus documentos tengan distintos grados de autoridad. Se inspeccionaron los caminos principales de herramientas de valoración y del evaluador porque comparten transacciones y cómputo con la entrevista. El experimento principal se centra en LR. La amplitud de los tres actores se examina con activos, funciones y pruebas existentes. La publicación docente, las encuestas y el instrumento del piloto se consideran por su efecto en procedencia, tiempos y separación de datos.

Los síntomas de reunión se toman como entradas del encargo. El repositorio y la solicitud no incluyen el historial bruto de esa reunión, un registro por turno o la serie de RAM de la máquina afectada. Atribuirle retrospectivamente un modelo cargado, una presión de swap o una respuesta determinada sería confundir una posibilidad del código con una observación. Se presenta cada resultado con su población y con qué cambiaría la conclusión. El hardware objetivo es CPU y 16 GB de RAM. El perfil docente de despliegue se debe juzgar por lo que sucede junto al navegador y el sistema operativo del laboratorio, con los límites reales de contenedor o máquina virtual.

La propuesta posterior se entrega como secuencia de cambios, pseudocódigo, métricas y mecanismos de reversión. Las llamadas, tablas, configuración y rutas actuales se conservaron para ejecutar la investigación. Una prueba de una alternativa utiliza artefactos de diagnóstico y separa los criterios propuestos de los resultados vigentes.

# 4. Metodología de investigación

Se usaron tres unidades de observación. La primera es el **intento**, que lleva propietario, caso, actividad, versiones, estado y revisión. La segunda es la **operación**, que correlaciona la petición HTTP, la reserva, el intercambio con el trabajador y el registro en SQLite. La tercera es la **invocación de modelo**, que tiene una solicitud concreta, un motor y una identidad de artefacto. Una operación puede confirmar una respuesta literal sin invocar Ollama. Puede existir una invocación que no termine en un turno guardado. Un intento puede sobrevivir a varios procesos HTTP y mantener su historial. Contar cualquiera de las tres unidades como si representara las otras desplaza la causa aparente de los errores.

La lectura estática comenzó con Git, inventario de paquetes, archivos de Compose y consultas de Graphify. Se verificaron los saltos sobre el código y no se trasladó una relación inferida del grafo directamente a una explicación de runtime. Para seguir un resultado se combinaron `rg`, lectura numerada, el grafo, fixtures y contratos de software. Las condiciones del diálogo, el origen de las lecturas y el ciclo de vida de una entrega se verificaron por rutas distintas. Las referencias oficiales verifican semántica de interfaces y funciones del runtime. Su comportamiento se atribuye a la estación objetivo únicamente después de medir la versión y el digest reales.

La comprobación dinámica básica compiló las dependencias fijadas, corrió la suite Rust y construyó el frontend de ejemplo en una copia temporal conservando los recursos de referencia. El diagnóstico personalizado levantó cinco procesos Rust reales y un doble HTTP de Ollama. El doble entrega IDs configurados y registra petición, conteo de rutas y parámetros, sin producir ningún token. Permite cambiar una decisión del selector y observar si las validaciones la aceptan, y aísla el coste del backend. La campaña de treinta turnos alterna dos preguntas cortas, crea primero un intento ficticio, reinicia el proceso conservando el archivo, inicia una sesión nueva, verifica idempotencia y crea un segundo intento. Una serie de cuatro preguntas largas controla que la entrada aumente aunque el número de intercambios permanezca acotado.

El cliente del banco mide latencia con un reloj monotónico. Para el backend, se muestrean `smaps_rollup` y `stat` del proceso padre y sus cuatro hijos directos antes y después de cada turno. Los ticks provienen del reloj de procesos de Linux y son gruesos para operaciones de pocos milisegundos. El tráfico de captura incluye el JSON realmente enviado por Reqwest. Los bytes de mensajes corresponden a los contenidos ya parseados, con UTF-8, excluyendo el esquema externo y el sobre HTTP. Una medida alternativa del tamaño de `solicitud-*.json` en disco puede diferir porque el escritor de evidencia vuelve a serializarlo con espacios. La replicación utiliza el mismo agente, preguntas de idéntico orden y configuración fija por tramo.

La evaluación de calidad usa primero un criterio comprobable, el ID de hecho, y después comprueba que el texto renderizado pertenezca al actor y corresponda a su guion. En la prueba con doble, acertar la alternancia es evidencia de integración y validación. Para medir a Qwen se requieren un corpus retenido, varias réplicas y criterios de anotación independiente. La conexión directa a Ollama debe usar la misma carga que el backend, conservando mensajes, esquema, modelo y presupuesto. La prueba de primer token usa streaming y cambia ese único parámetro. En el backend vigente el cliente recibe un turno completo, de modo que la duración observada por la UI queda definida por la confirmación HTTP y no expone el primer token interno.

Se emplean cuatro estados para las hipótesis. **Confirmada** requiere una propiedad directamente demostrada o una reproducción controlada del mecanismo exacto descrito. **Parcialmente respaldada** indica evidencia de un mecanismo o de un escenario que no alcanza a explicar toda la observación. **Descartada** se restringe al camino y datos en los que la contradicen el código o la prueba. **Pendiente** exige una prueba o insumo adicional. Las tablas experimentales registran valores faltantes con el motivo de ausencia. Las cifras históricas se presentan como resultados de otras máquinas o commits y se excluyen de la línea base propia.

# 5. Estado actual y arquitectura del proyecto

La rama local es `feature/prototipo`, con seguimiento de `origin/feature/prototipo` según el estado local. Git reportó el commit `ee733de7a03083c3c1492aba041c21ed16ab37de` del 27 de noviembre de 2026 a las 11:29:31 −03:00, «Rediseña la ficha clínica y las mediciones de LR». La auditoría conserva las modificaciones previas de `.dockerignore`, `.gitignore` y `README.md`, así como `.graphifyignore` y `tools/generar-grafo.py`, que ya estaban sin seguimiento. El listado incluyó 10.963 rutas, de las cuales 9.963 pertenecen a `dataset/`. El total de archivos sobrestima la cantidad de componentes activos. `datos/` contiene las fuentes seleccionadas, `backend/` el binario y las pruebas, `frontend/` los activos y scripts de construcción, `inferencia/` el contenedor del motor, `pruebas/capacidad/` los perfiles y `specs/` los contratos y artefactos de verificación.

| Capa tecnológica | Declaración de producción y versiones resueltas |
| --- | --- |
| API y workers | SIRCLE 0.1.0, Rust edición 2024, imagen de compilación Rust 1.100 en Bookworm, Axum 0.8.9, Tokio 1.54.1, Reqwest 0.12.28, Serde JSON 1.0.154, Clap 4.6.10 |
| Base | Rusqlite 0.37.0 con SQLite 3.50.2 incorporado vía libsqlite3-sys 0.35.0, 26 entradas de migración |
| Cliente | TypeScript 5.9.3, Playwright Core 1.64.1 en desarrollo, construcción con Node 24 en el Dockerfile y servicio Nginx estable en Alpine |
| Motor | Imagen Ollama 0.40.5, Nginx de inferencia, modelo único Qwen3.5 4B y digest fijado en Rust y shell |
| Auditoría | Graphify 0.9.129, Cargo 1.100.0, Node 22.23.4, npm 10.9.9, Python 3.15.2, Docker CLI 29.10.2 y Compose 5.8.1 |

Compose define frontend, backend, inicializador SQLite que termina y servicio de inferencia. El navegador entra por `127.0.0.1:8080`. Nginx resuelve `backend:8081` para `/api/` y sirve estáticos para el resto. El backend espera que el inicializador termine correctamente. El frontend espera el healthcheck de base del backend. El arranque de la interfaz puede progresar mientras se prepara el modelo. La elección permite acceder a funciones de valoración durante indisponibilidad de inferencia, siempre que estén satisfechos los requisitos del intento. Ollama escucha en loopback dentro de su contenedor y un Nginx interno publica 11434 en la red de Compose después de una generación de comprobación. Los dos volúmenes de datos y pesos tienen ciclos de vida independientes.

`sircle servir` abre un listener, arranca el supervisor y crea un cliente de estado y una tarea de cola de evaluación. El mismo binario inicia cuatro hijos con el subcomando `trabajador`. El canal utiliza JSON por stdin/stdout y reservas de identidad por agente. Cada trabajador construye un cliente HTTP de Ollama y recibe una solicitud insertada por el backend. La selección de la herramienta, las transacciones y la decisión de qué texto publicar residen en el backend. El proceso Ollama es una infraestructura compartida y tiene su propio planificador. El aislamiento por procesos no concede automáticamente a cada actor un modelo o una memoria de conversación independiente en el servidor de inferencia.

El cliente de entrevista monta sus controles en `frontend/src/modules/entrevista/{chat,sugerencias}.ts`. El envío de una pregunta libre usa `fetch` con una clave de operación y la cookie de mismo origen. El router asigna el POST a `turnos::crear`. Tras autenticar y validar el intento, una transacción SQL reserva la operación y recupera su contexto. Si la operación ya estaba confirmada, se devuelve el mismo objeto. Si se está procesando la misma clave, se devuelve 202. Se decide si la sugerencia válida evita el modelo. De ser necesaria una selección, el worker de la voz ejecuta un intercambio y devuelve un ID. Antes de confirmar, una segunda transacción verifica propietario, fase, versión y revisión, y valida que el ID pertenezca al conjunto de la solicitud y siga vigente. La respuesta normal es el texto del hecho SQL. Turno, traza y acuse lógico se confirman juntos, luego el cliente muestra el resultado. En reanudación, el GET de intento materializa otra vista directamente desde las tablas.

```mermaid
sequenceDiagram
    participant U as Navegador
    participant N as Nginx frontend
    participant B as Axum
    participant D as SQLite
    participant W as Worker
    participant O as Nginx de inferencia y Ollama
    U->>N: POST de pregunta, cookie y clave
    N->>B: /api/intentos/id/turnos
    B->>D: Autorizar, reservar y leer candidatos
    alt pregunta libre
        B->>W: Cabecera, pregunta, candidatos, memoria
        W->>O: tags, chat, tags
        O-->>W: Resultado estructurado
        W-->>B: Acuse correlacionado
    end
    B->>D: Revalidar, guardar turno, traza y operación
    B-->>U: Respuesta HTTP confirmada
    U->>B: GET intento al volver a entrar
    B->>D: Reconstruir vista desde tablas
    B-->>U: Proyección disponible para el propietario
```

### Las ocho capas implementadas

**1. Rol, objetivo y modelo.** Los perfiles `backend/src/agentes/{lr,nannu,dan_sparks}/perfil.rs` fijan identidades y material del actor. Evaluador tiene otro perfil con contrato de entrada y salida. Las carpetas numeradas describen responsabilidades. El rol operativo se verifica con el destino y las reglas de confirmación. El prompt del selector es común y ve el destinatario como dato. El modelo está fijado en `ollama.rs:11–14` y `inferencia/preparar.sh:4–5`. Por ello variar el estilo del prompt de sistema solo afecta la selección, mientras que el estilo visible requiere revisar los hechos aprobados. La evaluación usa el mismo modelo con un prompt distinto y un informe estructurado.

**2. Fuentes, recuperación y memoria.** `hechos.rs:47–68` importa hechos del guion del actor asociado a una revisión y comprueba que el pasaje aparece en el original. La devolución recupera, mediante SQL, hechos de la versión, fase y hablante actual. La memoria se reconstruye mediante `shared/contexto.rs:42–67` con tres turnos de ese ámbito. Los originales del controlador, estudiante y evaluador están inventariados por rol. Su presencia en la base no implica que el selector los reciba. El evaluador recupera evidencias de la entrega congelada por sus propios módulos. La búsqueda es estructurada y el ranking semántico de los candidatos de entrevista se delega al LLM.

**3. Herramientas y MCP.** La aplicación implementa herramientas de simulación como operaciones HTTP y funciones Rust, con autorización y persistencia. `app/router.rs:24–30` conecta mediciones, exploraciones, órdenes, apuntes e hipótesis. Una pregunta por presión procesa un turno y no ejecuta el instrumento. No hay un servidor MCP de runtime ni llamadas `tools` del modelo en `ollama.rs:132–158`. Este diseño hace que la evaluación distinga decir que se actuó de haber registrado la acción. Una integración futura con otras fuentes exigiría mantener ese contrato de ejecución.

**4. Identidad y acceso.** `modules/acceso/sesiones.rs:26–64` asigna una cookie a una identidad de ensayo y guarda su huella. `shared/autorizacion.rs` filtra por intento propio y rol docente. `mensajes.rs:29–39,84–94` correlaciona operación, intento, agente, caso, versión, fase y hablante en los mensajes entre procesos. La identidad de ensayo se selecciona entre opciones ficticias. Para un uso institucional con personas reales se requerirá una decisión de autenticación y privacidad que excede el diagnóstico de la reunión.

**5. Controles de entrada, contexto y salida.** El cuerpo de entrevista limita la pregunta a 1.000 caracteres y rechaza campos inesperados. Se aplican versión, ámbito y rol al contexto. El esquema JSON restringe los IDs que se piden al modelo, y Rust deserializa y comprueba pertinencia y vigencia. El control de longitud del canal IPC está en bytes, con 1 MiB, y el control de contexto del motor en tokens. Hay una brecha de observabilidad entre esas capas, porque el backend no registra los tokens de entrada ni distingue en el mensaje público todos los tipos de rechazo.

**6. Caché.** `shared/operaciones.rs` persiste el acuse para repetir exactamente una operación. `shared/ficha_aprobada.rs:50–58` resuelve sugerencias conocidas de manera determinista. Ollama mantiene el artefacto residente por `keep_alive` y puede reutilizar componentes internos de inferencia. Esos tres mecanismos tienen unidades, duración y permisos diferentes. La resolución literal no guarda un resultado para una futura pregunta parecida. La idempotencia reejecuta la consulta de autorización cuando corresponde. El software no implementa una caché semántica o un almacén de respuestas de consulta libre.

**7. Enrutamiento.** `turnos.rs:130–169,255–262` elige literal o inferencia y determina actor a partir del caso. En Nannu el destinatario discrimina paciente y acompañante. Dan y LR tienen una voz autorizada para ese camino. El enrutamiento separa canal de entrevista y canal de evaluación. La elección de un ID clínico para una consulta libre depende del motor salvo la rama literal. En LR existe una comprobación lexical después del modelo que no funciona como ruta de resolución previa.

**8. Observabilidad y regresión.** `turnos.rs:141–165,196–200,296–306`, `shared/trazas.rs` y los módulos de evaluación correlacionan operaciones y registran hechos y rechazos. Las pruebas de fixtures separan agentes, recuperan fases y reproducen entregas congeladas. Hay pruebas explícitas de motor real excluidas por defecto y verificadores históricos para preparación y recuperación. Para poner números a los problemas actuales faltan desglose de fases del request, contadores de cola, tokens de entrada, ritmo de generación, estado del runner y contabilidad de memoria de contenedor. Un log de auditoría funcional contempla qué se aceptó y de dónde se extrajo. La vigilancia de rendimiento requiere una serie temporal adicional.

### Contraste con la documentación

`docs/modulo-01/diseno.md:31–57` describe cuatro agentes independientes y ocho responsabilidades. Los cuatro procesos existen y su distinción de identidad es concreta. El motor y los límites del host son compartidos. El texto sobre recuperación se entiende como proyección SQL y no presupone búsqueda vectorial. La separación entre caché literal y operación idempotente aparece en código. El antecedente de ocho capas `docs/referencias/investigacion/ocho-capas.md:28–125` describe opciones arquitectónicas que requieren matiz en el estado vigente. Un documento de diseño puede anticipar conectores, control de capacidad o nuevas memorias sin que se encuentren implementados.

`specs/001-simulacion-clinica/quickstart.md:42–54` comprobaba base y modelo como dos condiciones. El healthcheck del frontend depende solo de que la respuesta de estado confirme la base, y la sonda de estado consulta inventario con timeout. La generación breve del preparador verifica algo más fuerte durante el arranque. El diseño propone capacidad de veinte usuarios y más adelante cien sesiones. El repositorio contiene perfiles reproducibles, mientras que la aceptación de una carga concreta requiere hardware y datos actuales. La demostración de LR tiene proyección de ficha y sugerencias específicas en `vista.rs:58–61,109–122`. La existencia de tests de Nannu y Dan no equivale a declarar las tres experiencias de UI con idéntico alcance formal.

# 6. Inventario y mapa de dependencias mediante Graphify

Se ejecutó la CLI local Graphify 0.9.129 sobre `graphify-out/graph.json`. El informe existente indica commit corto `ee733de7`, 1.913 nodos, 4.908 relaciones y 111 comunidades. Las aristas etiquetadas como extraídas representan aproximadamente el 97 % y el informe marca 123 inferidas. Estas últimas tienen confianza media indicada de 0,8. La huella del JSON leído es `1fce0bba4e3d124909417a37ecf1fcae7ff689a3646b07377bff131e48940119`. La huella identifica el material consultado. La coincidencia de commit verifica la base de comparación. Los archivos sin seguimiento que amplían ese grafo se identifican por separado.

`tools/generar-grafo.py` llama a Graphify con extracción de código y Cargo, añade nodos y enlaces de despliegue respaldados por rutas, y entrega el resultado al agrupamiento. Algunas aristas `EXTRACTED` son relaciones añadidas por ese script porque enlaza YAML, Nginx, shell y documentación, y no evidencia de una llamada observada durante una ejecución. Los grafos AST incluyen además pruebas, tipos y símbolos comunes. La configuración `.graphifyignore` deja fuera copias voluminosas del catálogo, evidencia histórica, entornos locales y referencias visuales. Es una delimitación sensata para navegar código que se vuelve insuficiente si se usa para contar guiones, validar fuentes o atribuir datos a una prueba específica.

La búsqueda `path 'api.ts' 'qwen3.5:4b'` regresó un camino mínimo de cinco saltos. Va de `api.ts` al proxy del frontend, al servicio backend, al binario, al cliente de Ollama y al nodo del modelo. Es útil como dependencia de despliegue. El grafo abrevia el camino de ejecución, puesto que el binario importa el cliente para la salud y los trabajadores también lo usan tras el router. Para reconstruir los caminos alternativos se consultó `query 'reservar turno recuperar entrevista sqlite ollama' --budget 1400`. La búsqueda encontró 546 nodos en profundidad dos y mostró 45 por presupuesto. Destacó `confirmar_turno`, `contexto_vigente`, `solicitud`, `Invocacion`, `reservar` y `historico`. A partir de ellos se cotejaron cuerpo, SQL y transacciones.

`explain 'sircle:servicio/inferencia'` mostró cinco conexiones. Entre las entrantes figuran el cliente que invoca chat, la declaración de Compose y la URL configurada. Entre las salientes están el Dockerfile y el volumen de pesos. La ruta Docker→inicializador→SQLite y los enlaces de inclusión desde `sqlite.rs` a migraciones permiten rastrear qué datos dependen del volumen. `shared/contexto.rs`, `agentes/mensajes.rs`, `app/estado.rs`, `shared/operaciones.rs` y `agentes/supervisor.rs` resultaron transversales. Sus fronteras conectan síntomas que el estudiante observa como una falla de chat con sus causas potenciales en consultas, permisos, versiones, cola e inferencia.

```mermaid
flowchart LR
    WEB[frontend app/api.ts] --> PX[Nginx frontend]
    PX --> API[Axum router y handlers]
    API --> TX[Estado y operaciones SQLite]
    API --> CTX[Contexto y hechos]
    API --> SV[Supervisor]
    CTX --> TX
    TX --> MIG[Migraciones, volumen de datos y fuentes]
    SV --> W[Cuatro trabajadores]
    W --> OC[Cliente común Ollama]
    OC --> O[Proxy de inferencia y motor]
    O --> P[Volumen de pesos]
    W --> EV[Contrato evaluador]
    API --> EV
    EV --> TX
```

Para repetir la inspección, se ejecutan las cuatro consultas del anexo. Una modificación posterior del código puede dejar obsoletas las localizaciones. El uso técnico del grafo es formular dependencias, examinar caminos y encontrar nodos de intervención. La resolución de una etiqueta ambigua se hace con ID cualificado y `source_file`. El grafo no prueba que una arista de importación se ejecute en todas las operaciones. La configuración SQL decide qué filas se leen, la reserva determina el orden y el motor puede cambiar la temporización, propiedades que se verifican con código y pruebas separadas.

# 7. Investigación P01 · Ventana de contexto

### Síntoma y mecanismos

Se reportaron repetición y pérdida de coherencia a medida que avanzan las conversaciones. Un sistema que concatena cada intervención tendería a acercarse al máximo de contexto y a desplazar instrucciones iniciales. En SIRCLE, cada pregunta libre reconstruye un objeto nuevo formado por texto actual, destinatario, todos los candidatos elegibles y memoria confirmada. El conjunto de candidatos se ordena por ID. Se selecciona por versión, fase y voz, con `JOIN` y predicados de propiedad, antes de pasar a Ollama. En LR hay dos candidatos en la versión de ensayo. La memoria agrega hasta tres pares de pregunta y respuesta con ID de turno y voz. Es una ventana reciente por actor, sin búsqueda por similitud sobre la historia completa. Una respuesta explícitamente guardada como voz Sistema queda fuera del filtro de voz del actor.

Las piezas revisadas son `backend/src/modules/entrevista/hechos.rs:78–98`, `backend/src/shared/contexto.rs:42–67`, `backend/src/agentes/mensajes.rs:62–80,115–118` y `backend/src/modules/entrevista/ollama.rs:132–158`. La pregunta actual llega después de la consulta de turnos confirmados, por lo que no aparece otra vez como una fila anterior salvo que el estudiante haya formulado la misma pregunta previamente. Los documentos originales y la respuesta de cada candidato no se incluyen en el prompt normal. El ID del candidato aparece en los datos y en la enumeración del esquema de salida. La entrada repite el hablante al incluirlo en los intercambios y en el campo de destinatario. El tamaño HTTP incluye esa enumeración, pero la contribución real del esquema a tokens de entrada depende de si el motor lo emplea para gramática o lo incorpora a la plantilla. La solicitud del backend construye dos objetos con roles, y los contenidos de memoria vienen serializados dentro del mensaje de usuario.

```sql
-- backend/src/shared/contexto.rs:49–55, extracto
AND i.fase=?6 AND t.fase=?6 AND t.hablante=?7
AND i.estado='atencion' AND i.pre <> 'pendiente'
ORDER BY t.orden DESC LIMIT 3
```

```rust
// backend/src/modules/entrevista/ollama.rs:139–146, extracto
let datos = json!({ "pregunta": texto, "destinatario": cabecera.hablante,
    "candidatos": candidatos, "intercambios_confirmados": memoria });
json!({
    "model": MODELO,
    "stream": false,
    "think": false,
    "keep_alive": "10m",
    "options": { "temperature": 0, "num_ctx": CONTEXTO, "num_predict": 72 },
    // Continúan el esquema y los mensajes.
})
```

```mermaid
flowchart TD
    A[Pregunta con estado y destinatario] --> B[Candidatos por versión, fase y actor]
    A --> C[Hasta tres intercambios del mismo actor]
    B --> D[Datos JSON en un mensaje de usuario]
    C --> D
    D --> E[Plantilla del modelo y 2048 de contexto solicitado]
    E --> F[ID, sin hecho o error]
    F --> G[Validación y texto aprobado]
```

El máximo nominal de la entrevista es 2.048 tokens, con hasta 72 tokens de salida. La evaluación usa una ventana solicitada de 4.096 y el runner de CPU reportó en la prueba de cambio 128 MiB de KV, frente a 64 MiB a 2.048. El límite usual de la aplicación cuenta caracteres Unicode, y cada una de las tres preguntas históricas pudo tener 1.000 caracteres más la respuesta. Idioma, normalización, puntuación, mezcla de números e identificadores alteran la segmentación. Tampoco existe un máximo de candidatos o longitud de sus condiciones en la consulta, aunque el contenido actual sea pequeño. La plantilla real se determina en el servicio por el identificador del modelo y sus parámetros de instalación. Conviene exportar `/api/show` y registrar el tamaño de contexto observado en sesiones e informes del runner. Una cifra de contexto publicitada por la familia Qwen describe capacidad del modelo en otras condiciones y no sustituye el valor solicitado en la API. El número de bytes, la plantilla, los tokens de entrada evaluados y la memoria disponible para generación deben registrarse por separado. [Referencia de API de chat](https://docs.ollama.com/api/chat), [contexto de Ollama](https://docs.ollama.com/context-length).

El evaluador construye otra carga. `backend/src/agentes/evaluador/inferencia.rs:36–76,77–97` copia criterios aplicables, resúmenes de evidencias e hipótesis al mensaje de usuario y genera enumeraciones de los IDs admisibles por criterio. Usa `num_ctx=4096` y `num_predict=1400`. Cada hipótesis admite una explicación de hasta 1.400 caracteres y se admiten doce hipótesis, según `modules/razonamiento/hipotesis.rs:41–55`. Solo los argumentos pueden sumar 16.800 caracteres, antes de títulos, registros y criterios. Ese cálculo permite fabricar una prueba válida de frontera, pero se necesita ejecutar para saber si quedan datos fuera, si el modelo genera un JSON incompleto o si el canal rechaza una carga todavía mayor. No debe suponerse que una respuesta corta con `done` confirma que todo el contenido llegó al modelo. Para distinguir truncamiento de error de pertinencia es necesario observar el estado del runner y un marcador benigno de contenido al comienzo y al final, fuera de la consigna de producción.

### Hipótesis y resultado

1. **El historial íntegro crece en cada inferencia de entrevista. Descartada para la implementación auditada.** En los cortes 1, 3, 6, 12, 20 y 30 llegaron respectivamente 0, 2, 3, 3, 3 y 3 pares. Los cortes con la misma pregunta y ventana tienen la misma carga en bytes. El historial visible crece en una consulta distinta. La observación orienta el diagnóstico hacia qué se retiene y cuánto ocupa cada fragmento.
2. **Turnos de longitud alta o un catálogo mayor pueden agotar el presupuesto. Confirmada la existencia de truncamiento en frontera.** La serie de mensajes largos subió desde 1.942 hasta 5.195 bytes. El resultado prueba variación de tamaño con las mismas tres filas y documenta la falta de recuento previo. En Qwen la última carga de esta serie llegó a 1.133 tokens evaluados de entrada y se confirmó con HTTP 201. La frontera separada usa texto sintético más fragmentable para probar el límite sin extrapolar bytes a tokens. El control directo sustituyó la pregunta actual y tres preguntas previas por cadenas sintéticas de 1.000 caracteres cada una, que se segmentaron en 2.911 tokens. Ollama conservó cuatro iniciales y la cola, enviando 1.026 al slot. La carga usó la forma de la solicitud vigente. Las tres filas previas fueron sintetizadas y no se obtuvieron confirmando esos turnos por HTTP. La causa demostrada es la ausencia de un presupuesto de tokens independiente del límite de caracteres. Un escenario de ensayo con dos hechos tampoco caracteriza una futura ficha con decenas.
3. **La respuesta repetitiva proviene de texto fijado en la ficha. Confirmada para preguntas que resuelven al mismo ID.** Con entradas que vuelven al mismo concepto, el backend copia el mismo texto mediante `Salida::hecho`. Debe medirse si la repetición se produce con la misma intención o si se está escogiendo el mismo ID ante intenciones diferentes. La primera situación puede ser deseable por consistencia. La segunda describe un error de selección o de cobertura.
4. **La calidad cae por recuperar solo lo reciente. Confirmada para la pérdida de visibilidad de turnos anteriores y parcialmente respaldada como explicación de los síntomas.** El cuarto antecedente queda fuera de la carga aunque exista en SQLite. Además, una alusión breve se rechazó aun con tres intercambios presentes porque la validación no consume un referente. El informe distingue esa segunda causa, que se puede reproducir sin acercarse a 2.048 tokens.
5. **La evaluación se enfrenta al mismo techo que la entrevista. Descartada para la configuración. La saturación en carga máxima sigue pendiente.** Opera a 4.096 con otro contenido, esquema y reserva de salida. Es posible que un lote extenso tenga problemas aun cuando la entrevista no los muestre. Medir ambos con un solo promedio oculta esta diferencia.

### Causa defendible y tratamiento

La causa raíz de la pérdida de contexto del selector, cuando la información relevante quedó lejos, es el recorte fijo por reciente y la falta de una representación validada de referentes. La saturación por acumulación lineal del historial completo quedó descartada en este camino. La muestra de frontera confirmó que una entrada individual puede ser truncada. Para prevenirlo, introducir posteriormente un presupuesto que aplique el tokenizer o una estimación calibrada contra el modelo real. Priorizar identidad y fase, pregunta actual, candidatos de intención y hechos de la referencia vigente. Cuando falte espacio, evitar perder silenciosamente evidencia y pedir una reformulación o recuperar un fragmento por referencia estable. Para el evaluador, agrupar por criterios si el test de frontera exige dividir la carga. La agrupación debe conservar claves y procedencia y tratar la confirmación como una sola entrega.

Una alternativa sería aumentar `num_ctx` sin cambiar el modelo de recuperación. Puede mejorar casos de longitud excepcional si se dispone de memoria y la anáfora se resolviera en el validador. Por sí sola mantendría la exclusión del cuarto turno y podría incrementar asignación y tiempo de prefill. En el código fijado de Ollama, la interfaz de llama-server pasa el esquema como gramática de salida y ofrece caminos distintos para plantilla efectiva del modelo y para modelos con renderizador explícito. Esto explica por qué los bytes del sobre con `format` no se pueden convertir en tokens de entrada por simple división. Un índice vectorial añade dependencias, un lote de embeddings y complejidad de versionado. En el tamaño de catálogo actual conviene medir primero la recuperación SQL con filtros de intención y una regla acotada de referencia. La investigación sobre el uso posicional de contexto largo respalda probar posición de la evidencia por separado. [Liu et al., Lost in the Middle](https://arxiv.org/abs/2307.03172), [interfaz del runner en Ollama 0.40.5](https://github.com/ollama/ollama/blob/v0.40.5/llm/llama_server.go).

# 8. Investigación P02 · Memoria RAM

### Componentes, ciclos de vida y evidencia

El síntoma de reunión es acumulación de memoria. El archivo de pesos almacenado por Ollama debe cargarse o mapearse para inferencia. El manifiesto local distingue 2.648.593.216 bytes del modelo y 675.569.120 bytes de proyector multimodal. El log registró inicialización del proyector aun con mensajes de texto. Por ello el tamaño de descarga, los pesos base residentes, el proyector y buffers auxiliares no pueden tratarse como una sola cifra de KV. Durante la carga, las páginas del archivo pueden quedar en la caché del sistema. Mientras el runner vive, hay asignaciones para el contexto del modelo, KV cache u otros estados internos dependientes de su arquitectura, buffers de cómputo y pilas. También hay memoria de Nginx, SQLite, la API y cuatro trabajadores, más la del host y del navegador. El aumento al calentar el motor es esperable. Después de descargar el runner, pueden quedar páginas de archivo reclamables en el host. Para llamar fuga a un crecimiento es necesario mostrar un aumento repetido de memoria privada tras ciclos equivalentes de asentamiento y excluir trabajo pendiente.

```rust
// backend/src/agentes/supervisor.rs:63–67, 88–99, extracto
for agente in AGENTES {
    let proceso = Proceso::iniciar(ejecutable, agente, ollama).await?;
    procesos.insert(agente, Mutex::new(Some(proceso)));
}
// Al enviar, primero se toma el puesto del agente.
let mut puesto = self.procesos[&agente].lock().await;
```

```mermaid
flowchart LR
    D[Archivo de pesos] --> F[Páginas de archivo y caché del host]
    D --> R[Runner residente]
    C[Ventana y slots] --> K[Estado de inferencia y buffers]
    R --> K
    Q[Trabajos activos o en espera] --> T[Memoria transitoria Rust e IPC]
    S[Base SQLite y trazas] --> F
    T --> M[Medición PSS y cgroup]
    F --> M
    K --> M
```

`inferencia/preparar.sh:14–15,38–46` inicia el motor y ejecuta un calentamiento de generación con 2.048 de contexto. `ollama.rs:141–146` y `agentes/evaluador/inferencia.rs:77–79` piden conservar el modelo diez minutos. Un turno posterior amplía la ventana de residencia. Cerrar una pestaña, reiniciar Axum o confirmar una entrega no implica descargar el motor. El servicio arrancado en `compose.yaml:40–49` carece de un límite explícito de RAM/CPU y no declara `OLLAMA_NUM_PARALLEL` ni `OLLAMA_MAX_LOADED_MODELS`. El arranque establece la dirección interna y deshabilita la nube. El lanzador de llama-server en Ollama 0.40.5 multiplica `NumCtx` por el número de slots en el argumento global `-c` y pasa el paralelismo a `-np`. El número efectivo de slots y las decisiones de recarga deben salir de logs y comportamiento de la versión medida. La campaña aislada con Podman eligió explícitamente un slot y un modelo para caracterizar un perfil de CPU. No se usó esa elección como lectura del Compose de producción. [FAQ local de Ollama](https://docs.ollama.com/faq), [lanzador de Ollama 0.40.5](https://github.com/ollama/ollama/blob/v0.40.5/llm/llama_server.go#L360), [límites de recursos Docker](https://docs.docker.com/engine/containers/resource_constraints/).

La instancia ensayada de Ollama 0.40.5 registró en el runner llama.cpp una caché de prompts de hasta 8.192 MiB, distinta de la KV cache activa del slot. En el perfil de 2.048 y un slot, el log registró 64 MiB de KV, 50,25 MiB de estado recurrente y un checkpoint de unas 50,25 MiB por estado de prompt. En la alternancia breve el runner guardó estados de alrededor de 113 MiB incluidos los checkpoints y reportó un prompt almacenado en las muestras de esta parte de la corrida. Con los controles de longitud y cambio de intento, el log llegó a tres entradas que sumaron 458,515 MiB de caché. El límite es una propiedad anunciada por el runner. El tráfico suele ocupar un fragmento de ese máximo. En el contraste con prefijos sintéticos deliberadamente distintos, el runner llegó a ocho entradas con 821,962 MiB de estado de prompts. La acumulación dependió de la diversidad de prefijos además de la cantidad de turnos. El histórico de 30 turnos en SQLite permanece separado de esta caché de ejecución. La longitud pequeña y las cifras del proceso Rust dejan a la residencia de pesos, buffers y estados internos como explicación operacional comprobable del salto de RAM en el banco. Otros patrones de prefijo y concurrencia pueden cambiar el número de entradas y deben ensayarse antes de aceptar el perfil de 16 GB. [Opciones del servidor llama.cpp](https://github.com/ggml-org/llama.cpp/blob/master/tools/server/README.md), [incidencia upstream sobre caché local](https://github.com/ollama/ollama/issues/18265).

El worker Rust serializa solicitudes y acuses transitorios. El supervisor mantiene una estructura de cuatro procesos y conserva un buffer de lectura por canal. `leer` y `escribir` acotan cada JSON a 1 MiB y construyen vectores por intercambio. Las consultas SQLite se ejecutan en un `spawn_blocking` que abre una conexión nueva por llamada (`app/estado.rs:42–52`). Los objetos del turno pueden quedar en memoria mientras una solicitud espera el mutex. El timeout de intercambio empieza después de adquirirlo (`supervisor.rs:88–99`). Por ello, una cola externa al runner puede retener solicitudes aunque se mida baja ocupación del servicio Ollama. Las tareas desprendidas ante desconexión protegen la confirmación una vez iniciada, y tienen un coste cuando se acumulan clientes o solicitudes abandonadas.

El descanso del modelo tiene al menos tres estados útiles. Con pesos ya en disco y proceso descargado, una solicitud debe volver a crear runner. Con páginas todavía en caché, la carga de pesos puede ser sensiblemente más corta. Con runner residente, la latencia depende de cola, prefill y generación y puede reutilizar prefijos. Para un frío de sistema, registrar un arranque controlado, sin purgar las cachés de una máquina compartida. Para probar una recarga por perfil, alternar 2.048 y 4.096 en la misma instancia y medir cambios de PID/actividad, tiempo de carga y máximo de memoria. Verificar además la transición al vencer la residencia. Un número de `docker stats` corresponde a una fórmula concreta de caché en Linux. La suma de RSS de padre e hijos contabiliza páginas compartidas más de una vez. Para seguimiento del backend usar PSS. Para el contenedor usar `memory.current`, junto a `anon`, `file`, `inactive_file`, `memory.events` y `cpu.stat`. Un monitor operativo debe guardar también `MemAvailable`, swap y, cuando aplique, memoria de la VM que aloja los contenedores. [Métricas de Docker](https://docs.docker.com/engine/containers/runmetrics/), [definición de docker stats](https://docs.docker.com/reference/cli/docker/container/stats/), [cgroup v2](https://www.kernel.org/doc/html/latest/admin-guide/cgroup-v2.html).

### Hipótesis y resultado

1. **Modelo, estados de inferencia y caché explican un salto de memoria. Confirmada la residencia y acumulación en caché en el banco. Sigue pendiente atribuirle la observación de la reunión.** El modelo se carga con cada nueva residencia y el código extiende su vida. Los estados almacenados por prefijo aumentaron con solicitudes diversas y la descarga explícita retiró el runner. El experimento de memoria debe comprobar qué porción se devuelve y qué parte permanece reclamable tras la descarga. La telemetría de otra estación puede demostrar plausibilidad, no una igualdad de cifras.
2. **Cuatro trabajadores cargan cuatro copias independientes de pesos. Descartada como descripción de la topología actual.** Los cuatro procesos Rust usan una URL de servicio compartido y el mismo digest. El número de runners activos de ese servicio se debe medir. Que existan solicitudes simultáneas de varios agentes no implica una copia por PID Rust.
3. **Existe una fuga de Rust por crecimiento de historial de inferencia. Descartada la concatenación ilimitada y pendiente como diagnóstico general de fuga.** El doble registró 19.347 y 19.687 KiB de PSS en los cortes 1 y 30 y cero swap en esas muestras. El pequeño crecimiento se concentró en la contabilidad anónima y se aplana al final de esta serie. El experimento es breve, secuencial, en build de depuración y sin generación. Sirve como control negativo para la explicación de crecimiento en órdenes de GiB por esos turnos.
4. **La cola o la evaluación agravan presión de memoria. Confirmado el cambio de perfil. Falta aislar el efecto de la cola.** Hay serialización por agente, espera previa al timeout del intercambio y una ruta evaluadora de mayor tamaño. El ensayo 2.048 → 4.096 → 2.048 confirmó el cambio de contexto del slot, el salto de KV y dos recargas de unos 5,3 segundos. Falta aislar el pico con usuarios concurrentes y llegadas controladas. Si el monitor muestra que la cola crece y la RAM cae al drenar, el fenómeno tiene una causa operacional distinta de una fuga persistente.
5. **El almacenamiento SQLite de trazas equivale al crecimiento de RAM. Descartada como equivalencia.** El tamaño de las tablas y la residencia de páginas pueden crecer a ritmos distintos. La política de trazas puede afectar I/O, tiempo de escritura y caché de archivo. Cualquier decisión de retención debe basarse en tamaño por intento, accesibilidad docente y plazo acordado.

### Tratamiento para la estación

Se recomienda perfilar el motor con una concurrencia inicial de uno y comparar tres opciones en la estación, una configuración común de contexto, dos perfiles alternados y una evaluación en tramos. La primera reduce variantes y posibles recargas si se verifica con logs. Puede aumentar memoria de entrevista. La segunda conserva un tamaño pequeño para el camino interactivo y puede obligar al runner a reorganizarse. La tercera reduce el lote individual y exige volver a validar costo, orden e idempotencia. Antes de imponer límites al contenedor hay que medir el pico y reservar margen para la UI, el sistema y el caché. Matar un runner por falta de memoria puede causar reintentos cuyo costo supere el ahorro de un límite demasiado ajustado.

Una medida útil es el retorno de la memoria anónima al nivel de reposo de un runner previamente calentado, y después al nivel del servicio descargado. La aceptación del piloto debería considerar memoria física disponible, presiones de memoria y cuántos trabajos esperarían por falta de capacidad. Si el equipo usa Docker Desktop, fijar memoria de su VM y medir también el anfitrión. Un `keep_alive` más corto puede beneficiar un aula que cambia de actividad tras periodos largos, pero aumenta primer turno percibido. Validar el compromiso entre tiempo de espera y memoria con el calendario real del laboratorio.

# 9. Investigación P03 · Persistencia y recuperación

### Qué se guarda y cómo vuelve al usuario

`sqlite.rs:5–31` lista 26 migraciones en un orden explícito. `migrar` aplica las pendientes según `PRAGMA user_version` dentro de una transacción inmediata, con inicializaciones posteriores para revisiones e instrumentos. La función de apertura habilita claves foráneas por conexión y espera hasta cinco segundos por bloqueos. La preparación escribe material clínico seleccionado y configura ensayos. Una instancia que sirve espera una base existente y comprueba un conjunto mínimo del catálogo. El respaldo vigente en `sqlite.rs:73–81` crea un destino nuevo y usa `VACUUM INTO`, lo que permite generar una copia SQLite coherente con una base activa. Al reponer una instancia se debe apuntar una copia validada a otra ruta y comprobar la API antes de intercambiar el origen de datos. [SQLite VACUUM INTO](https://sqlite.org/lang_vacuum.html), [transacciones SQLite](https://www.sqlite.org/lang_transaction.html).

| Registro | Tablas y origen | Recuperación |
| --- | --- | --- |
| Identidad, acceso y estado | `sesiones`, `asignaciones`, `intentos`; migraciones 0002 y 0003 | Huella de cookie, rol, estado del intento y versión clínica |
| Originales y hechos | `fuentes`, `revisiones_fuente`, `versiones_clinicas`, `versiones_fuentes`, `hechos`; 0001 y 0005 | Obtención de hechos por caso, versión, fase, voz y procedencia |
| Diálogo | `turnos`, `trazas_turno`, `rechazos_mensajes`; 0006, 0007, 0010a, 0010b, 0016 | Historial completo para vista, tres pares elegibles para selector y traza bajo control docente |
| Valoración | `lecturas_versionadas`, `mediciones`, `exploraciones`, `hallazgos_exploracion`, `ordenes`, `informes`; 0004, 0007b, 0008 | Acciones y resultados versionados del intento |
| Razonamiento | `apuntes`, `borradores_hipotesis`, `hipotesis`, `vinculos_hipotesis`; 0009 y 0010 de hipótesis | Proyección de notas, evidencias y último borrador; vínculos restringidos al intento |
| Operaciones | `operaciones`, `reservas_operaciones`; 0004a y 0017 | Acuse por identidad, ámbito y clave, con huella de la operación |
| Evaluación | `entregas`, `trabajos_evaluacion`, `evaluaciones`, `trazas_evaluacion`, `revisiones_evaluacion`, `publicaciones_evaluacion` | Entrega y rúbrica congeladas; resultado interno, base de revisión y publicación |
| Encuestas | `instrumentos_educativos`, `secuencias_educativas`, `respuestas_educativas`; 0014 | Secuencia asignada por intento y momento pre/post |

El navegador guarda la cookie HttpOnly, SameSite Strict, con ocho horas de duración y ámbito `/api`. La sesión persiste en SQLite por la huella. Ante una nueva cookie de la misma identidad, la propiedad del intento sigue siendo la misma. El selector de identidades ficticias y la duración de sesión forman parte del diseño de ensayo. Los módulos recorridos cargan el estado público por API con `cache: "no-store"`; las búsquedas de `localStorage`, `sessionStorage` e IndexedDB en `frontend/src` no mostraron un espejo persistente del historial. Las claves pendientes de la UI se guardan en variables del componente, por ejemplo en `sugerencias.ts:35,69–87`. Al cerrar o recargar una pestaña, el nuevo componente puede volver a formular el mismo POST con una nueva clave y obtener otro turno. HTTP 202 se convierte en un mensaje de espera en `app/api.ts:6–12`. Un GET recupera los acuses visibles, pero no se halló una reconciliación automática de la intención que existía solo en el estado de un componente desmontado.

```sql
-- backend/src/modules/entrevista/turnos.rs:360–364, proyección pública
SELECT id, intento_id, orden, agente, hablante, pregunta, respuesta,
       tipo_respuesta, operacion_id, revision
FROM turnos WHERE intento_id=?1 ORDER BY orden
```

```mermaid
flowchart LR
    C[Cookie o nueva sesión con misma identidad] --> F[Filtro de propietario]
    F --> T[Intento y registros confirmados]
    T --> U[Vista de atención completa]
    T --> M[Tres intercambios para el selector]
    T --> E[Entrega y evidencias permitidas]
    O[Clave e identidad de operación] --> R[Reserva y acuse SQLite]
    R --> T
    T --> B[Respaldo SQLite independiente]
```

El modelo de reintentos distingue intento, sesión e interacción. Para el mismo estudiante y actividad, `intento.rs:93–129` usa `ON CONFLICT(actividad_id, estudiante_id) DO NOTHING` y recupera el existente. Crear sesión para el mismo estudiante no simula una atención limpia. En la auditoría, una nueva identidad asignada al mismo caso permitió validar el ámbito. La memoria se filtra por varios atributos además del identificador del intento, incluso el hablante. La comparación pre/post del reinicio probó igualdad de la vista completa devuelta para la fixture ensayada. El respaldo resultó íntegro y sin errores de claves foráneas. Se creó mientras Axum estaba activo y se verificó su esquema con SQLite de Python. La suite incluye por separado la reapertura de un respaldo con la API y la recuperación de una toma de evaluación vencida.

La reserva del turno tiene una vigencia de treinta segundos y la espera del trabajador intenta renovarla cada diez. Una escritura ajena al turno, como una medición, puede aumentar la revisión del intento y hacer que se rechace el resultado tardío con conflicto aunque no haya cambiado el actor ni el contexto clínico relevante para la pregunta. La comparación estricta de revisión impide confirmar resultados de un estado que ya cambió, lo que evita confirmar selecciones sobre estados cambiados. Queda por determinar cuáles cambios deben invalidar de verdad la selección. Para un escenario donde dos pestañas escriben simultáneamente, registrar orden, consulta tomada y respuesta de cada pestaña. El evaluador usa otra toma con tiempo configurado y valida vigencia al guardar. Un reinicio abrupto deja la toma con vencimiento, de manera que la cola puede tardar en retomar un trabajo marcado en curso.

Un ensayo adicional reprodujo dos preguntas simultáneas sobre el mismo intento. Se detuvo durante 750 ms la respuesta del primer chat del doble, se envió un segundo POST con otra clave y se repitió la primera clave mientras seguía activa. Hubo HTTP 202 para la clave repetida, 201 para la primera petición y 409 para la segunda. El motor recibió dos chats y quedó un único turno guardado. La reserva evita duplicar una operación idéntica y la revisión descarta el resultado obsoleto, después de pagar su selección. Para reproducirlo sin editar producción, se puede reutilizar el doble del anexo con un `Event` al recibir el primer POST de chat y una pausa de 750 ms. Un segundo cliente usa otra clave en el mismo intento antes de que se libere ese evento de procesamiento. El orden de commit se comprueba con el GET del intento y el contador de llamadas. La prueba `backend/tests/turnos_reenvio.rs:42` aporta un control del camino de clave idéntica.

### Hipótesis y resultado

1. **El historial reside solo en el navegador o se pierde tras reiniciar. Descartada en el caso ejecutado.** El historial de treinta turnos y la vista sobrevivieron a reiniciar Axum. Usar una cookie renovada con la misma identidad restauró la misma vista. Docker agrega condiciones de montaje y ruta de base que deben comprobarse en esa modalidad.
2. **El contexto de un estudiante se mezcla con otro. Descartada en la prueba cruzada de LR.** Otra identidad recibió 403 al consultar el intento y su turno inicial mostró memoria vacía. La suite de contexto cubre dimensiones de voz y fase. Una prueba de frescura en otros actores y de recuperar desde configuración formal sigue siendo necesaria para una garantía de despliegue.
3. **Historial visible e historial útil para la referencia divergen. Confirmada.** Se materializa un histórico completo y un subconjunto de tres turnos, y ambos recuperan de las mismas tablas bajo contratos diferentes. Si el estudiante alude a un evento antiguo, puede observarlo en la UI aunque el selector no lo reciba. Un diagnóstico de pérdida debe empezar verificando si el registro existe en la base y luego si fue elegible para la consulta.
4. **Un reintento siempre vuelve a generar y duplica. Descartada con clave idéntica confirmada. La pérdida de clave es un riesgo parcialmente respaldado.** Se reprodujo HTTP 200 sin tráfico al motor tras el reinicio. Aunque el backend mantenga el acuse, una recarga puede crear una operación distinta. Deducir una duplicación de reunión exige conservar claves y orden de transiciones en un guion de navegador.
5. **Fases o material de un despliegue previo producen hechos obsoletos. Parcialmente respaldada como riesgo. Falta un caso afectado procedente del laboratorio.** La preparación conserva ciertas filas con conflicto `DO NOTHING`. Editar fixtures sin crear versión puede dejar material ya importado en una base anterior. Los intentos existentes conservan versiones y eso es deseable cuando se edita una nueva versión. Para comprobar la diferencia, preparar una copia, cotejar huellas antes/después y observar un intento nuevo con material aprobado y otro ya congelado.

### Recomendación y alternativa

Distinguir en API y UI qué se confirmó, qué espera y qué requiere repetir con el mismo identificador. Antes de elegir almacenamiento de navegador persistente para cargas pendientes, evaluar una reconciliación por operación con el servidor y un identificador opaco acotado por identidad e intento. Una vez confirmada, el cliente puede recomponer la vista a partir del mismo acuse. Persistir texto clínico libre en almacenamiento local multiplica copias y complica borrado y permisos. Reducir duplicación entre traza y acuse requiere comprobar restauraciones antiguas y conservar procedencia, no solo comprimir datos. El modo WAL se puede comparar con el journal actual en una copia, con auditoría de bloqueos, checkpoint y compatibilidad. Cambiarlo por defecto sin medir el conflicto real agravaría la complejidad de operación y respaldo. [Write-Ahead Logging de SQLite](https://www.sqlite.org/wal.html).

# 10. Investigación P04 · Calidad y coherencia

### Contrato clínico, temporal y lingüístico

La entrevista no pide redactar una evolución clínica. Exige el ID de un hecho validado dentro de una agrupación deliberadamente pequeña. `backend/tests/fixtures/lr/hechos_iniciales.json` contiene el inicio de disnea hace dos días y la falta de antecedentes familiares biológicos conocidos por adopción. La fuente de actor de LR está en `datos/medsp1000/mededportal_10181/scenario1/sp_actor/`. `datos/adaptaciones/lr/` documenta el traslado al español, las decisiones de conservación y qué datos necesitan aprobación. Para Nannu el dolor del lado derecho al respirar pertenece a la paciente y la tos con flema al acompañante, conforme a la separación de las dos voces del actor. El original también sitúa fiebre y tos en tres días, pero esa duración queda fuera de los dos candidatos importados del ensayo. Una pregunta por duración de fiebre puede tener respuesta en el documento y a la vez carecer de un hecho seleccionable en la versión del prototipo. Para Dan se conserva el comienzo hace cuatro horas mientras trabajaba en el jardín. El valor de una medición o de un informe proviene de otro rol y otra acción. Lo que el estudiante dice que hizo se registra como declaración, no como resultado del instrumento.

En las preguntas respondibles se comprueba cuál de los dos hechos disponibles aplicaba y si se emitió el texto autorizado. Para una pregunta no cubierta, la respuesta correcta puede ser una ausencia explícita, o una aclaración si la pregunta necesita referente. Para un reporte de contradicción, comparar identidad, voz, fase y versión del intento con el texto y su pasaje original. Los números de tiempo de LR y Dan no pueden usarse indistintamente, y una fase simulada debe quedar fijada en el intento y sus lecturas. En etapa inicial el estado observado procede de filas de la versión y de acciones registradas. Al crear un intento, `intento.rs:93–115` fija la fase inicial. Las mediciones, la ficha y la escritura de razonamiento incrementan revisión y persisten evidencia. No aparece en esos handlers una transición automática de fase clínica. La entrega actualiza el estado a entregado en `entregas.rs:89`. La fase «entregado» de la cabecera de evaluación es un valor del contrato de trabajo, distinto del dato clínico del paciente. La percepción de que la simulación ignora una evolución puede resultar del alcance de la fase implementada y de la exclusión deliberada de mediciones de la memoria del actor. El selector de entrevista no obtiene automáticamente la medición, notas o hipótesis que el estudiante acaba de generar, aunque la UI pueda mostrarlas. Pedirle que explique la presión medida no vuelve esa lectura una declaración del actor.

```rust
// backend/src/agentes/lr/entrevista.rs:69–79, extracto
if !vigentes.contains(elegido) {
    return Err(rechazar(operacion, seleccion, StatusCode::SERVICE_UNAVAILABLE,
        "caso_fase_o_hablante_invalido"));
}
if !pertinente(&elegido.id, texto) {
    return Err(rechazar(operacion, seleccion, StatusCode::SERVICE_UNAVAILABLE,
        "seleccion_no_pertinente"));
}
turnos::guardar(db, &actual, Salida::hecho(perfil::AGENTE, elegido), texto, operacion, &detalle)
```

```mermaid
flowchart TD
    P[Pregunta en una voz y fase] --> Q[ID de candidato o sin hecho]
    Q --> V[Correlación y pertinencia]
    V -->|ID válido para la pregunta| T[Texto aprobado con pasaje]
    V -->|Ausencia en LR| A[Aclaración o ausencia según reglas]
    V -->|Rechazo| X[Traza y error HTTP]
    E[Mediciones y órdenes] --> R[Registro de acciones]
    R --> G[Proyección y evaluación de evidencia]
```

`agentes/lr/entrevista.rs:46–67,112–136` tiene dos listas de fragmentos lingüísticos para comprobar pertinencia. La normalización hace minúsculas y trata vocales acentuadas. Por ejemplo, el inicio requiere un marcador temporal y uno respiratorio en el mismo texto. Una paráfrasis que usa una expresión idiomática ausente puede ser correcta para el guion y fallar en el filtro. «¿En qué momento te ahogabas?» contiene un indicador respiratorio que coincide con «ahog», pero «momento» no está entre los fragmentos temporales definidos. El fallo se deduce del código si el selector devuelve el hecho de inicio. Una coincidencia de fragmentos puede incluir negaciones o preguntas compuestas. El prompt en `ollama.rs:154` pide usar intercambios para alusiones como «¿Y eso?». Para esa pregunta el validador LR no detecta los marcadores de sus dos hechos. Si se recibe `sin_hecho` con un turno del actor previo, el camino especial detecta la alusión y rechaza la selección. Si se recibe un ID conocido, también falla por no pertinente. Con ninguna respuesta previa del actor hay una rama separada que puede emitir una aclaración. Se puede reproducir el conflicto de contrato sin confiar en una respuesta aleatoria de Qwen.

Nannu y Dan comparten la solicitud de selección y tienen funciones propias para comprobar el hecho y su pertinencia. `turnos.rs:272–293` trata `sin_hecho` como elección que debe existir para la voz. Si la búsqueda falla, registra rechazo y termina en 503. El esquema permite ese valor también en esos agentes, lo que produce diferencias observables ante la misma categoría de pregunta sin dato. El cliente puede presentar el 503 como indisponibilidad del modelo, incluso si hubo una respuesta estructurada, con digest válido y motivo distinto. Una interfaz que pide «reintentar cuando se recupere el modelo» induce trabajo repetido si el caso carece de un hecho aplicable. [Política de actor y filtros](../backend/src/modules/entrevista/turnos.rs#L272).

La salida del evaluador es otra superficie de calidad. Genera frases cortas sobre actuaciones y evidencia. `agentes/evaluador/inferencia.rs:48–76` restringe citas y juicios por criterio. `modules/evaluacion/criterios.rs` valida la correspondencia de evidencia y decisiones antes de formar un borrador. Un juicio semánticamente equivocado aún puede citar un registro admisible, de modo que el esquema protege estructura y alcance, y una revisión docente sigue siendo necesaria para adjudicar calidad. La salida se publica por un flujo específico que preserva una versión revisada. Al reproducir directamente el request E12 archivado, el motor devolvió los mismos juicios en ocho criterios. Coincidieron los conjuntos de citas en siete de ocho. Para valoración eligió dos citas admisibles y la ejecución archivada había elegido una. Ese resultado confirma variación de selección dentro del esquema y no acredita el commit ni la publicación de una entrega nueva. La conversación del actor no pasa por esa revisión en cada turno, por lo que sus garantías dependen de la vinculación al hecho aprobado.

### Hipótesis y resultado

1. **El modelo inventa libremente la frase del actor que ve el estudiante. Descartada en el camino normal de un hecho confirmado.** La frase sale de SQLite mediante `Salida::hecho`. El motor puede elegir un ID equivocado o uno que el backend rechace. Ambos fenómenos pueden degradar la entrevista sin que el motor redacte un nuevo relato.
2. **Una discrepancia entre instrucciones y validación da errores aun con historial presente. Confirmada para LR.** El doble recibió tres intercambios en la alusión, eligió un ID vigente y la API devolvió 503. Esto permite diagnosticar el fallo antes de medir contexto. El mismo mecanismo explica que un clasificador semánticamente más competente todavía falle al pasar el control lexical.
3. **El catálogo insuficiente hace que preguntas razonables queden fuera o parezcan repetidas. Confirmada la cobertura limitada del estado de ensayo y parcialmente respaldado como causa de la percepción.** La prueba consultó dos hechos publicados y una ausencia. Extender la cobertura requiere codificar lo respaldado por guion y acuerdos docentes. No hay archivo de transcripción de la reunión para cuantificar el peso de esta causa en esos turnos.
4. **La elección de voz o cronología se mezcla por compartir Ollama. Descartada como deducción de la topología y parcialmente respaldado el riesgo de errores de intención dentro del conjunto permitido.** La reconstrucción, el enrutamiento y el acuse correlacionado separan voz, versión y caso. Pruebas existentes verifican identidad y cronología. La decisión aún depende de valores de prompt y heurísticas, de manera que una respuesta real necesita compararse con el guion y con la traza de esa operación.
5. **Las opciones de generación o el contexto causan descontextualización. Pendiente para el corpus natural de la reunión.** `temperature=0`, `think=false` y el esquema JSON impulsan salidas acotadas. Para evaluar estabilidad, repetir solicitudes idénticas, alternar posiciones de evidencia y registrar criterios de validación. Medir errores antes y después de Rust es necesario para separar clasificación de aceptación pública.

### Recomendación y alternativa

Unificar el contrato de decisiones semánticas entre actores. Si existe un referente elegible, representarlo como ID de turno y hecho bajo el mismo intento, versión, fase y voz. La validación debe comprobar esa referencia explícita, con una ruta clara de aclaración si hay varios referentes. Normalizar ausencias en los tres actores con una taxonomía de pregunta fuera de cobertura, pregunta ambigua y error del motor. Mantener el texto clínico anclado a los originales y ampliar el repertorio cuando el docente verifique equivalencia y temporalidad. Una generación libre podría dar más variedad superficial. También abriría la necesidad de verificar cada frase en tiempo real y modificar los criterios de aceptación, de modo que se propone tratar primero la cobertura y la selección en la arquitectura ya trazable.

# 11. Investigación P05 · Inferencias innecesarias y latencia

### Camino, esperas y llamadas

La unidad contable es una operación nueva con su clave e identidad. Cuando se trata de una sugerencia aprobada y el texto coincide exactamente, `ficha_aprobada::literal` selecciona un hecho vigente sin enviar al trabajador. Si el estudiante escribe la frase exacta sin el ID de sugerencia, esa ruta no aplica. Una edición mínima también pasa por el selector. El reenvío de una operación confirmada opera sobre SQLite y retorna el resultado ya guardado. Una duplicación aún en curso responde 202 y no toma otro turno mientras la reserva sigue vigente. Estas protecciones operan por clave. Una pregunta equivalente con una clave nueva es legítimamente una nueva interacción. Si la ruta no incluye respuesta determinista, vuelve a invocar el modelo.

```rust
// backend/src/modules/entrevista/ollama.rs:92–103, extracto
let Modelo { digest, .. } = self.modelo().await?;
// POST /api/chat con X-Sircle-Operacion
let chat: Chat = pedido.send().await?.error_for_status()?.json().await?;
ensure!(chat.done && chat.model == MODELO, "La inferencia no confirmó el modelo solicitado");
ensure!(self.modelo().await?.digest == digest, "El modelo cambió durante la inferencia");
```

```mermaid
flowchart TD
    I[POST autorizado] --> R{Resultado guardado o reserva activa}
    R -->|Guardado| A[200 sin generación]
    R -->|Activo| B[202]
    R -->|Nueva| L{Sugerencia literal válida}
    L -->|Sí| C[Hecho directo y 201]
    L -->|No| Q[Espera del worker]
    Q --> T[Tags previo]
    T --> M[Chat de selección]
    M --> U[Tags posterior]
    U --> V[Validar, guardar o rechazar]
```

`modelo()` lee `GET /api/tags` y valida digest. `invocar` lo hace antes y después de la inferencia para detectar artefactos ajenos o cambios. `app/router.rs:43–48` también consulta disponibilidad del modelo cuando se pide el estado. La llamada de estado puede competir por sockets o CPU aunque sea breve. La comparación entre backend y directo debe incluir los dos inventarios, IPC, autorización, reservas, SQLite y validación de negocio. El tiempo registrado en `Invocacion` comienza después de la primera verificación y cierra después de leer el JSON de chat, antes de la última. El tiempo HTTP abarca un tramo mayor. El preparador de Compose usa `/api/generate` con una comprobación breve «OK». Ese calentamiento valida el modelo y puede dejar pesos residentes, aunque la primera entrevista necesite procesar su propio prefijo. La demostración debe etiquetar ese estado como runner residente y prefijo de chat nuevo. La diferencia entre tiempos internos y HTTP no separa por sí sola la cola de trabajadores de las transacciones, de modo que se requieren marcas antes de encolar, al tomar el canal y al volver a confirmar.

La entrevista configura hasta 180 segundos en Reqwest, 192 en canal de entrevista y 570 en el proxy del frontend. El evaluador usa 520 en petición y 532 en el IPC. El proxy del motor usa 600 de lectura. El cliente web sólo recibe un turno confirmable, con `stream:false`. Reducir salida del selector tiene un efecto menor si domina cargar el modelo o leer la entrada. Comparar una llamada con prefill más largo y mismo tope de salida, con y sin runner residente, permite separar carga, latencia a primer token y generación. El tamaño de la cola del mutex puede extender la operación total antes de que se empiece a contar el timeout de IPC. La observación de `202` significa que hay una reserva por la misma operación, no que la llamada haya alcanzado el runner.

La evaluación se procesa de manera asíncrona desde `trabajos.rs:28–94`. El bucle duerme un segundo entre iteraciones. Toma un trabajo, intenta reconstruir la entrega y sólo llama al motor si hay criterios aplicables. Cuando falla contexto, inferencia o validación, puede reprogramar a los quince segundos. La estructura no establece un máximo total de reintentos en esa ruta. Un error permanente de datos o contrato puede provocar reintentos sucesivos. Un fallo al guardar después de inferir puede conservar el trabajo en curso hasta su vencimiento, según error y estado. Respetar el carácter asíncrono permite que una entrega quede guardada durante una caída del modelo, y exige separar el tablero de recuperación de la capacidad de reintentos.

### Hipótesis y resultado

1. **Cada acción del prototipo produce una generación. Descartada.** Las acciones de valoración son endpoints con lecturas versionadas. La sugerencia de LR y el reenvío fueron cero inferencias. La entrega puede crear trabajo de evaluación y esto debe contarse como otro tipo de operación.
2. **El turno libre paga validación repetida de inventario y una clasificación aun para ausencias explícitas. Confirmada.** El doble registró dos `/api/tags` y un `/api/chat` por turno libre válido y por la consulta de grupo sanguíneo. La medición de coste de tags debe decidir si interesa introducir verificación temporal o fijación más fuerte del artefacto. El caso de ausencia conocida permite ahorrar toda la tríada si hay regla revisada.
3. **Un doble clic siempre produce dos generaciones. Descartada con la misma clave y reserva válida.** El control de reenvío también lo cubre la suite `turnos_reenvio`. Con claves distintas, el ensayo de dos pestañas obtuvo dos chats y un solo turno confirmado. El trabajo descartado por revisión es un costo reproducido en esa carrera. Se debe informar al usuario por qué necesita reintentar la segunda operación.
4. **El prefill con prefijos cambiantes explica la mayor parte de la latencia del banco. Confirmada para la serie breve con Qwen. La espera de cola del equipo docente queda pendiente.** El tiempo de backend con doble fue de decenas de milisegundos, con muestra corta y binario de depuración. En el corte 30, 13,910 de los 15,962 segundos del backend se consumieron en prefill, con 0,001 segundos de carga de modelo. En directo y con el mismo payload repetido en el slot caliente, el total bajó a 2,178 segundos. Esto ayuda a distinguir modelo residente de prefijo en caché. El contraste con generación real debe ejecutar la misma carga y analizar potencias de CPU, número de hilos y temperatura. No usar la suma de percentiles de fases como sustituto de p95 total.
5. **Un error permanente de evaluación vuelve a consumir intentos. Confirmada como política de programación. El impacto real queda pendiente.** La reprogramación asigna quince segundos y guarda el motivo de clase amplia sin presupuesto máximo explícito. La prueba de una entrega irrecuperable requiere una base ficticia, un doble con error permanente y un tiempo de observación controlado, junto con el conteo de intentos y de orden de trabajos.

### Tratamiento recomendado

Añadir una ruta híbrida que dé prioridad a sugerencias aprobadas y consultas deterministas de alta precisión. Una ausencia explícita y aprobada, como un dato no registrado, puede producir un estado visible sin consultar Ollama. Una paráfrasis no inequívoca permanece en el clasificador o pide aclaración. Mantener la verificación de identidad del modelo en el piloto hasta medir su peso y probar el riesgo de cambio de digest. Si los inventarios se vuelven dominantes, evaluar una verificación con caducidad acotada e invalidación por arranque o cambio de inventario, con pruebas de rechazo correctas. Para los trabajos, distinguir transitorio de permanente, establecer reintentos acotados con retroceso y dar al docente un estado de recuperación manual rastreable. Un índice semántico de preguntas previas podría ahorrar inferencias tras una buena calibración. Es una alternativa con más riesgo de coincidencia entre contextos que el catálogo de reglas versionadas y necesita métricas de falsos positivos antes de activarse.

# 12. Investigación P06 · Aprendizaje y retroalimentación

### Mecanismo existente

El agente recupera hechos preparados desde documentos originales y recibe intercambios recientes de una misma sesión lógica. A partir de esos datos selecciona una respuesta. Los parámetros del modelo proceden de un artefacto fijado por digest y se verifican en arranque y durante llamadas. El volumen de Ollama mantiene el artefacto y sus capas de almacenamiento. El volumen de SQLite mantiene el contexto del estudiante, la actividad, la rúbrica y el trabajo docente. Ninguno de los caminos inspeccionados convierte los turnos del alumnado en nuevas filas del catálogo ni escribe adaptadores de entrenamiento. Las funciones de revisión pueden cambiar el juicio o la redacción de la evaluación dentro del flujo de publicación. Su impacto es el registro revisado y la devolución asociada. La búsqueda de un ejemplo de `revisiones_evaluacion` no aparece en la construcción de ninguna de las dos solicitudes. Los treinta turnos reales pasaron la verificación de digest previa y posterior. En el experimento, el motor cambió estados y cachés de ejecución con el mismo artefacto de pesos.

```rust
// backend/src/modules/entrevista/hechos.rs:58–65, extracto
for hecho in serde_json::from_str::<Vec<HechoEnsayo>>(ficha)? {
    let linea = original.lines().position(|linea| linea.contains(&hecho.pasaje))
        .with_context(|| format!("Falta el pasaje del hecho {} en medsp1000/{ruta}", hecho.id))?;
    // El INSERT conserva el hecho publicado de la versión por fase y hablante.
}
```

```mermaid
flowchart LR
    S[Originales y hechos revisados] --> L[Recuperación de candidatos]
    M[Intercambios elegibles del intento] --> L
    L --> Q[Clasificación con pesos fijados]
    Q --> T[Turnos y trazas]
    T --> E[Evidencia de entrega]
    E --> D[Rectificación docente]
    D --> P[Publicación de una versión]
    D -. revisión y promoción manual propuesta .-> X[Ejemplos sintéticos validados]
    X -. evaluación fuera de línea propuesta .-> L
```

El aprendizaje en contexto describe el ajuste de la conducta por ejemplos o información suministrados en una petición, con pesos idénticos entre invocaciones. En SIRCLE los tres intercambios brindan información para alusiones y los candidatos restringen una elección. No constituyen un repositorio deliberadamente curado de ejemplos de selección. El efecto de una rectificación docente en el evaluador actual es modificar sus registros revisados, mientras que un futuro conjunto de evaluación podría usar versiones docentes ya depuradas como etiquetas. La arquitectura se aproxima a recuperación aumentada, entendida funcionalmente como información externa que condiciona la predicción. En la literatura de RAG se aprende o utiliza una recuperación diferenciable o semántica y se combinan componentes paramétricos y no paramétricos. SIRCLE usa una recuperación relacional y una selección; el código actual implementa selección sobre candidatos SQL. [Lewis et al., Retrieval-Augmented Generation](https://arxiv.org/abs/2005.11401).

Una mejora de primera etapa consiste en registrar ejemplos aprobados con texto ficticio nuevo, intención, voz, fase, versión del hecho, fuente y motivo de abstención. Separar material de desarrollo, validación y prueba a nivel de familia lingüística. Un caso de inicio realista se puede acompañar de distractores sobre frecuencia o desencadenamiento. El docente debe poder corregir una etiqueta, marcar un ejemplo como no apto y autorizar su promoción a una versión. Los datos brutos de turno contienen preguntas, identidades y trazas derivadas, de modo que exportar automáticamente esas conversaciones a un entrenamiento introduciría riesgos de privacidad, sesgo, transmisión de errores y fuga de casos de prueba. Un ejemplo aprobado de otra voz nunca debe filtrarse a un intento si su aplicabilidad depende de esa voz.

Ajustar prompts mediante ensayos controlados permite medir instrucciones sobre anáforas, formato y exclusiones, pero puede consumir presupuesto de contexto al agregar ejemplos. Se recomienda un máximo inicial de ejemplos por consulta y verificar el delta de acierto y los falsos positivos. Optimizar un clasificador supervisado pequeño podría reemplazar llamadas de alta confianza en CPU y gestionar una clase de abstención. Debe entrenarse con la distribución multiactor y una matriz por fase antes de entrar al flujo. Un fine-tuning completo sería de mayor costo y requiere guardar, versionar y validar un nuevo artefacto. LoRA reduce el número de parámetros entrenables y admite una ruta de adaptación más económica, con costo de entrenamiento y compatibilidad aún sujetos a hardware y arquitectura. Ejecutar inferencia en CPU en el laboratorio no obliga a entrenar en ese equipo. La adopción de un adaptador exige que se pueda exportar y cargar para la familia, versión y cuantización precisas, además de conservar el digest base y el del adaptador. El lanzador de la versión fijada emite una advertencia de deprecación al pasar adaptadores al runner. Una alternativa es comparar un artefacto fusionado y cuantizado fuera de línea con el digest base, manteniendo el adaptador original y su trazabilidad en el banco de entrenamiento. [Hu et al., LoRA](https://arxiv.org/abs/2106.09685), [importación de modelos y adaptadores en Ollama](https://docs.ollama.com/import), [advertencia del lanzador fijado](https://github.com/ollama/ollama/blob/v0.40.5/llm/llama_server.go#L384).

### Hipótesis y resultado

1. **Se actualizan pesos en cada interacción o al completar una evaluación. Descartada por trazado estático de los caminos vigentes.** Las peticiones ejecutan chat con un modelo fijo, los resultados pasan validación y se persisten en SQLite. Los scripts de preparación descargan y comprueban un modelo público. No se encontró un paso de entrenamiento o de promoción automática de adaptadores en las entradas de producción.
2. **Revisar una evaluación mejora futuros intentos por sí mismo. Descartada para el flujo actual.** Las revisiones y publicaciones se consultan para la entrega y su historial. El prompt del futuro intento usa su entrada y la rúbrica fijada. Para introducir retroalimentación reutilizable se necesita un artefacto separado, con curación y control de versiones.
3. **La memoria de sesión es un mecanismo de adaptación. Confirmada como condicionamiento acotado. La eficacia lingüística está parcialmente respaldada.** La memoria aparece en la solicitud y desaparece al cambiar intento o voz. LR expone una contradicción al validar alusiones. Resolverla permite evaluar si esos tres intercambios mejoran decisiones sin romper aislamiento.
4. **Una intervención supervisada puede reducir errores e inferencias en CPU. Pendiente de prueba comparativa.** El criterio propuesto es mejora en un conjunto no visto, peor caso por tipo de pregunta controlado, coste de ejecución y abstención segura. Los resultados deben compararse con la línea base del mismo digest y los fallos que siguen fuera de cobertura.

### Propuesta

Priorizar cambios en catálogo y validación, porque afectan la decisión que el usuario observa y permiten revisión humana. Añadir después ejemplos aprobados como insumo de una evaluación offline y, si muestran beneficio y ocupación aceptable, activar poquísimos ejemplos recuperados por intención, fase y voz. Evaluar LoRA solo después de separar errores de cobertura, contexto y contrato de errores que realmente requieran adaptación paramétrica. La entrega futura debe incluir una forma de desactivar el adaptador y restaurar el digest auditado sin cambiar la base de datos de estudiantes.

# 13. Relaciones causales entre problemas

**Cobertura, validación y carga.** Cuando una pregunta excede la cobertura de la voz o alude a un referente que el contrato no puede expresar, Ollama puede elegir un ID disponible o `sin_hecho`. El backend puede rechazar ambas decisiones en LR y la UI interpreta el error como indisponibilidad. El reenvío tras liberar la reserva puede provocar otra inferencia con prácticamente el mismo contenido. Si el defecto es determinista, repetir incrementa el tiempo de espera y renueva la residencia del runner. La primera transición se reprodujo y la arquitectura confirma que el reenvío puede volver a invocar. El volumen de reintentos de la reunión sigue indeterminado. Medir aceptación de un ID por el servidor permite separar errores de clasificación e inconsistencias posteriores en el contrato.

**Persistencia, memoria y experiencia.** El estudiante retoma un intento y vuelve a ver todos los intercambios. Una alusión a un detalle visible puede quedar fuera del prompt por el recorte a tres turnos. El aumento de la ventana de Ollama deja igual esa consulta. Guardar de nuevo el mismo dato tampoco asegura que se vuelva elegible. La representación de un referente verificable por turno y hecho aborda esa frontera, junto a una comprobación de caso, fase y hablante. El incidente reproducido con «¿Y eso?» va un paso más allá: hubo contexto en la carga y aun así la validación rechazó la salida. La corrección necesita coordinar recuperación, contrato y validador.

**Cola y recursos.** Mientras el sistema evalúa una entrega, el contexto y presupuesto de salida aumentan y compiten por el motor que atiende entrevistas. Si el aparato de evaluación ocupa un slot durante un periodo largo, la demora interactiva puede aumentar con preguntas breves y un mutex LR libre. Si la saturación está en el mutex de un actor, otros agentes pueden seguir y la cola del motor puede verse pequeña. Identificar dónde empieza y termina la espera requiere marcas de tiempo coordinadas. Bajo avería persistente, el reintento del evaluador puede amplificar el uso de CPU sin producir evaluaciones. Etiquetar errores permanentes evita gastar el presupuesto de recuperación en el mismo fallo.

**Corrección y aprendizaje.** La evidencia que sirve para mejorar es más específica que el texto de un turno. Debe indicar si el objetivo era un candidato, una ausencia o una aclaración, cuál fue la voz y si el rechazo vino del prompt o de Rust. Promover directamente conversaciones rechazadas puede reforzar errores clínicos y alterar la privacidad del material. El historial docente permite curar etiquetas y reproducir qué versión se utilizó. La eficacia de nuevos ejemplos debe medirse después de corregir las incoherencias del propio contrato.

```mermaid
flowchart TD
    A[Cobertura de hechos y pertinencia] --> E[Rechazo o repetición]
    D[Historial SQLite completo] --> B[Tres intercambios para el selector]
    B --> E
    E --> S[503 genérico y reenvío]
    S --> W[Cola y trabajo del runner]
    C[Evaluación extensa y motor compartido] --> W
    W --> H[Latencia, CPU y residencia]
    E --> Q[Retroalimentación docente curada]
    Q --> A
```

# 14. Resultados experimentales consolidados

El equipo de ejecución identificó un Intel Core i5-12500H x86_64 con 16 CPUs lógicas y 15.660 MiB de memoria física observada. Se usaron artefactos de compilación temporales y una base creada para cada experimento. La instalación sin red falló por caché incompleta y luego por resolución DNS en el entorno restringido. Se recuperaron las dependencias mediante una ejecución autorizada. La primera copia temporal del frontend omitió los recursos que el build de ejemplo obtiene fuera de `frontend/`. Se incorporaron enlazando la referencia visual original y se repitió la suite. El navegador se descargó a un directorio temporal, con su ejecutable explicitado.

| Prueba | Resultado observado | Alcance |
| --- | --- | --- |
| Rust `cargo test --locked --offline` | 71 aprobadas, 0 fallos, 8 ignoradas por requisito de runtime | Autorización, recuperación, agentes, transacciones, reenvío y evaluación |
| Frontend `npm test` | 5 archivos de prueba aprobados | Build de ejemplo con Node 22 y suites descubiertas |
| Frontend `tsc --noEmit` y `npm run build` | Código 0 en ambos ensayos | Chequeo de tipos y compilación de producción |
| Chromium `node --test tests/flujo_pendiente.test.mjs` | 6 casos aprobados con navegador | Frontend de suite con rutas interceptadas por Playwright |
| `docker compose config -q` | Código 0 | Configuración válida. Daemon Docker ausente para ejecución integral |
| Axum con doble Ollama | 30/30 turnos HTTP 201 y decisión esperada en la fixture | Carga real enviada y validación de backend |
| Axum con Qwen CPU | 30/30 turnos HTTP 201 e ID esperado; entrada de 193–414 tokens y mediana de 14,252 s | Serie alternante de dos intenciones de LR |
| SQLite en respaldo | Versión 26, journal `delete`, integridad `ok`, 0 problemas FK | Respaldo creado con API activa y familia de fixtures |
| Consulta de memoria | `intento_autor`, PK versión e índice `turnos_contexto` en `EXPLAIN QUERY PLAN` | Consulta indexada en la copia ensayada |
| Reanudación y aislamiento | Vista igual con cookie original y nueva, 403 cruzado y memoria inicial vacía en otro intento | Observado con LR |

| Turno | Intercambios previos enviados | Bytes de mensajes UTF-8 | Cuerpo HTTP en bytes | Backend ms | CPU Rust ms | PSS Rust KiB | PSS anónima KiB |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 0 | 794 | 1.211 | 20,277 | 10 | 19.347 | 6.320 |
| 3 | 2 | 1.210 | 1.659 | 18,868 | 20 | 19.419 | 6.392 |
| 6 | 3 | 1.414 | 1.879 | 17,337 | 20 | 19.531 | 6.504 |
| 12 | 3 | 1.414 | 1.879 | 19,119 | 20 | 19.607 | 6.580 |
| 20 | 3 | 1.414 | 1.879 | 21,557 | 10 | 19.667 | 6.640 |
| 30 | 3 | 1.414 | 1.879 | 19,768 | 20 | 19.687 | 6.660 |

Cada corte representa el request del turno correspondiente. La campaña de doble tuvo mediana de 19,868 ms, mínimo 15,470 ms y máximo 22,416 ms. Cada pregunta libre normal generó un chat y dos inventarios. Después de reiniciar, el reenvío de la clave 30 devolvió HTTP 200 en 6,571 ms y el literal HTTP 201 en 13,889 ms, ambos sin tráfico a Ollama. La alusión con tres intercambios produjo HTTP 503 en 27,985 ms y el dato ausente HTTP 201 en 22,801 ms. Con Qwen real se reprodujeron el mismo 503, el hecho rechazado y la ausencia confirmada. El reinicio con el motor vivo también preservó íntegra la vista de los treinta turnos. El PSS se midió después de cada respuesta y caracteriza el conjunto de cinco procesos Rust en ejecución con el doble. No es el pico del contenedor de inferencia. Las lecturas de CPU representan ticks cuantizados, con resolución de decenas de milisegundos en el entorno de prueba.

El respaldo posterior contiene 37 turnos, 37 trazas confirmadas, 39 operaciones, un rechazo y 120.239 bytes de detalles JSON de traza. Las operaciones adicionales incluyen la creación de los intentos. El respaldo ocupa 819.200 bytes e incluye originales, catálogos, rúbrica, índices y las preguntas largas. El turno con 503 no incrementó el conteo de turnos confirmados y quedó registrado como rechazo. El contenido de la traza permite ligar una selección al turno por operación. El tamaño total requiere una serie representativa y una comparación con la base recién preparada si se quiere proyectar espacio necesario por cohorte.

Los resultados de Ollama CPU se detallan en el anexo. Para las seis cargas archivadas, la mediana directa de tiempo total fue 19,248 s con runner descargado y 2,145 s con runner residente y repetición inmediata del mismo payload. Las medianas de TTFT fueron 17,333 s y 0,268 s. El contraste reúne dos efectos, carga y aprovechamiento de un prefijo idéntico. La serie de backend alternó preguntas y cambió IDs de turno, lo que llevó a reprocesar prefijos aunque el runner siguiera residente. La variante directa de TTFT solicita streaming y mide el primer fragmento no vacío, mientras que la UI actual espera confirmación. Para comparar tiempo puro backend/directo usar residencia, mismo payload y mismo modo de transmisión. El antecedente T019 en Windows registró 21.999,046 ms en frío y 8.206,197 ms en caliente. La mediana histórica de 377 ms citada en diseño corresponde a otra serie de once consultas. Ambas referencias orientan réplicas y se mantienen fuera de la línea base de esta auditoría. [Auditoría Windows](../specs/001-simulacion-clinica/evidencias/revision-pull-08a90308/auditoria.md), [latencias históricas](../specs/001-simulacion-clinica/evidencias/revision-pull-08a90308/latencias-t019-windows.json).

# 15. Matriz de criticidad y priorización

| Orden | Problema | Impacto y evidencia | Intervención inicial |
| ---: | --- | --- | --- |
| 1 | P03 · continuidad e idempotencia | Alto, persistencia comprobada y brecha potencial al remount | Reconciliación de operaciones y pruebas de conflictos |
| 2 | P04 · alusiones y ausencias | Alto, rechazo determinista reproducido | Referente tipado y catálogo revisado |
| 3 | P02 · memoria y capacidad | Alto si provoca swap u OOM, medición depende del perfil | Perfilar CPU, residencia, cola y cgroup |
| 4 | P05 · latencia y reintentos | Alto bajo carga, llamadas medidas y política de reintento trazada | Métricas de fase y reglas de alta precisión |
| 5 | P01 · presupuesto de contexto | Alto en entradas largas y evaluador | Presupuesto independiente y referencias útiles |
| 6 | P06 · mejora supervisada | Medio para el piloto y alto para ampliar cobertura | Corpus curado y regresión reproducible |

El orden pondera severidad y evidencia por separado. P01 recibió prioridad investigativa. La primera línea de corrección debe atender la pérdida de continuidad y los resultados contradictorios observados antes de ampliar contexto o entrenar. Si se detectan recortes recurrentes con consultas de longitud habitual, el presupuesto de tokens sube de prioridad. Si aparece un evento de memoria fatal, la validación de capacidad se vuelve requisito previo de habilitación. Las fases siguientes intercalan instrumentación para distinguir estas condiciones.

# 16. Propuesta de arquitectura y optimización

La aplicación puede mantener SQLite como fuente duradera, los cuatro roles y un solo servicio de inferencia. La decisión sobre un turno se representa mediante un hecho, una ausencia o una aclaración, con identidad de caso, versión, fase y voz. Un enrutador escoge literal aprobado, regla de intención de alta precisión o clasificación con Ollama. La abstención permite retener los textos que requieren interpretación. Una selección con referencia debe citar un turno confirmado y su hecho elegible. La validación compara esa referencia con lo permitido en la operación, de modo que un ajuste de prompt pueda mejorar una decisión sin relajar el control de fuente.

Mantener un nivel de memoria de anclas confirmadas y otro de proyección histórica. Las anclas recuperables consisten en IDs de turno, hecho e intención, con fragmentos breves que mantienen negación y temporalidad. El historial atraviesa su propia API para visualización. Optimizar el presupuesto por perfil requiere seleccionar entradas aptas para el evaluador sin perder evidencia adversa. Para particionar evaluación, conservar los criterios y las citas separados hasta validar el conjunto y grabar una sola evaluación. Un resumen de todas las respuestas del estudiante sería otra fuente a verificar y puede cambiar el significado de negaciones. Se propone probar la representación estructurada primero.

Una cola con admisión acotada distingue trabajo interactivo y evaluación, y reporta saturación por la misma operación que el usuario inició. Empezar por una ranura física y comparar un límite explícito y reversible de caché de prompts antes de adoptar un valor. El anexo F verifica que el motor fijado interpreta 256 MiB, sin dimensionar su efecto sobre la tasa de reutilización. Verificar servicio a evaluación cuando no hay entrevista o se supera una cota de espera. Los contadores de carga deben distinguir espera en Rust de espera en Ollama. Para infraestructura, medir el perfil actual y alternativas de residencia y contexto en la estación, con margen para el navegador. Unificar `num_ctx` puede reducir recargas de runner a costa de asignar más memoria por entrevista. Reducir la residencia puede favorecer periodos ociosos y penalizar turnos después de pausas. El benchmark debe medir ambos lados de esa decisión.

```text
procesar_operacion(pregunta, intento, clave)
    autenticar y recuperar acuse previo si existe
    reservar y leer hechos del ámbito
    decidir por literal o regla inequívoca
    en los demás casos recuperar referencias con presupuesto
    admitir en cola y obtener decisión tipada
    revalidar y guardar resultado, origen y acuse en la misma transacción
```

# 17. Plan de implementación por fases

**Fase 0 · Instrumentación.** Ampliar `Chat` e `Invocacion` en `ollama.rs`, las marcas en `turnos.rs::procesar` y `confirmar_turno`, la espera en `supervisor.rs::enviar_en_canal` y el trabajo de `trabajos.rs::procesar_siguiente`. Capturar tokens de entrada y salida, prefill, generación, carga, motivo de cierre y tiempo de cola. Medir desde el ingreso al commit y marcar el tramo de confirmación. Usar campos opcionales en trazas para leer versiones anteriores. Probar correlación por operación y verificar que no se necesite texto libre en logs de rendimiento. Revertir desactivando el nivel de instrumentación.

**Fase 1 · Persistencia y conflictos.** Proponer cambios en `shared/operaciones.rs`, `turnos.rs`, `vista.rs`, `sugerencias.ts` y `chat.ts`. Reconciliar un POST pendiente al remontar el componente por una identidad de operación mantenida y protegida. Una revisión de contexto especializada requiere probar qué medición o cambio de estado invalida una selección. Mantener protección contra resultados tardíos y verificar los casos de dos pestañas. Descartar quitar toda verificación de revisión, porque permitiría commit sobre una fase desactualizada. Conservar el contrato actual mientras se habilita la conciliación. Una migración eventual debe ser aditiva y probar backup con el ejecutable anterior.

**Fase 2 · Calidad y rutas deterministas.** Extender decisión en `shared/ficha_aprobada.rs` y revisar los validadores de `agentes/{lr,nannu,dan_sparks}/entrevista.rs`. Actualizar `mensajes.rs` y `ollama.rs` si se añade referencia de turno. Distinguir ausencias verificadas, aclaraciones, rechazos de negocio e indisponibilidad. Probar parafraseo, negación, dos intenciones, voz alternada, referente temprano y falta de dato. La ruta rápida debe ahorrar llamadas (especialmente catálogo explícito), con tasa de error medida por clase. La reversión restaura el selector previo mediante un conmutador de ejecución sin modificar turnos históricos.

**Fase 3 · Presupuesto de contexto y recursos.** Revisar `shared/contexto.rs`, `agentes/evaluador/inferencia.rs`, `modules/evaluacion/evidencia.rs`, `supervisor.rs` y `trabajos.rs`. Calibrar el presupuesto con la plantilla del digest, implementar admisión y reintentos acotados, y caracterizar `compose.yaml` e `inferencia/preparar.sh` con overrides temporales. Si la evaluación larga supera el presupuesto, agrupar por criterio y conservar su vínculo a la misma entrega. Evitar una subida general de contexto antes de medir la memoria real. Reversión de política por perfil sin cambiar las rúbricas ni los resultados confirmados.

**Fase 4 · Retroalimentación supervisada.** Preparar junto a `datos/adaptaciones/` un corpus ficticio con versión y procedencia. Validar preguntas, etiquetas, abstención y grupos retenidos. Solo si la evidencia indica beneficio, probar ejemplos recuperados o LoRA fuera de línea y registrar nueva identidad de artefacto. Comparar precisión y coste en CPU con pesos base. La reversión retira el adaptador del perfil y restaura el digest auditado. Las decisiones docentes y el historial quedan disponibles en sus versiones originales.

# 18. Plan de pruebas y criterios de aceptación

Las metas siguientes son **propuestas** para ratificar con el laboratorio. Ejecutar benchmarks en release y coleccionar al menos diez réplicas comparables por celda térmica. Para p95 bajo carga usar al menos cien operaciones por clase, mediana y extremo con tamaño muestral. Una sola conversación aporta evidencia controlada de mecanismo. Alternar preguntas respondibles y no respondibles, valores al límite, negaciones y alusiones, usando familias retenidas que no aparezcan en reglas ni pautas de desarrollo.

| Dominio | Criterio de aceptación propuesto |
| --- | --- |
| Restauración | 100 % de vistas restauradas en 10 reinicios normales y 10 caídas controladas, 0 registros de otro intento, 0 errores de FK; cubrir tres casos y ambas voces de Nannu |
| Operaciones | 100 % de igualdad de acuse con misma clave y cuerpo, 0 duplicaciones en 20 desconexiones por tipo, 0 escrituras si se usa misma clave para cuerpo distinto |
| Contexto | Al menos 25 % de margen para plantilla y salida en entradas nominales, 0 recortes silenciosos de campos obligatorios en entradas límite |
| Calidad | ≥95 % de decisión esperada por familias retenidas, 0 atribución incorrecta entre versiones o voces y 100 % de respuestas clínicas trazables |
| Evaluación | 100 % de citas válidas, 0 borradores dobles por entrega, rúbrica congelada y prueba de doce hipótesis largas con evidencia |
| Tiempo | p95 de literal/replay ≤250 ms, p95 de turno libre residente ≤5 s y p95 de runner descargado ≤20 s como umbral inicial sujeto a línea base |
| Ahorro | 0 chats para literal, reenvío y ausencia codificada; ≥30 % menos llamadas en mezcla definida, con calidad dentro del umbral |
| Memoria | ≥2 GiB de `MemAvailable`, 0 OOM, 0 incremento de swap atribuible y memoria anónima estable tras descargar, bajo perfil aprobado |
| Retroalimentación | 100 % de ejemplos promovidos con constancia de revisión y evaluación retenida, sin pérdida de aislamiento |

Ejecutar la matriz de 1, 3, 6, 12, 20 y 30 turnos por camino propio y por reproducción directa. Conservar payload idéntico para la comparación estricta, y efectuar por separado streaming para TTFT. Capturar prompt eval, eval count, tiempos internos, errores, selección y respuesta pública. El ensayo de reanudación debe usar misma identidad y base, además de identidades nuevas para el control. Para CPU y RAM, muestrear cada segundo y marcar PID y fase. El perfil de 20 personas se ejecuta con `pruebas/capacidad/rr01_20.ts` sobre una copia y los perfiles de cien sesiones y cien preguntas coincidentes se prueban de manera separada, con una carga convenida. Revisar evolución de profundidad de cola, latencia y OOM junto a la tasa de error. La caída rápida de muchas peticiones puede dar un p95 pequeño y a la vez una experiencia inaceptable.

# 19. Riesgos, limitaciones y bloqueos

El daemon Docker no estaba accesible en el contexto `default`. Se inspeccionó Compose de forma estática y se recuperó un servicio de Ollama aislado mediante Podman. Axum se ejecutó en host y Chromium sobre respuestas de prueba del repositorio. El circuito Docker integral requiere otra corrida cuando el servicio de laboratorio esté disponible, con proyecto y volúmenes dedicados y comprobación del puerto fijo. La preparación inicial de Ollama agotó la cuota temporal durante la descarga. Se liberó la compilación desechable después de conservar el binario y se movieron los pesos parciales a un directorio de trabajo en disco para reanudar sin tocar volúmenes preexistentes. El apéndice documenta el resultado posterior.

La memoria del host auditado es comparable al objetivo y la CPU tiene un modelo identificado. Falta medir la frecuencia efectiva con los servicios y software interactivo del laboratorio. La campaña Rust en build de depuración, las muestras cortas de PSS y una sesión alternante sirven de línea diagnóstica y deben validarse antes de dimensionar veinte usuarios. El journal de la copia caracteriza esta preparación. La migración de bases de laboratorio previamente instaladas exige una copia validada, con el volumen productivo fuera de la ejecución de pruebas. Para atribuir un error a un empeoramiento paramétrico hacen falta respuestas reales, muestras de fallos de reunión y etiquetas consistentes por voz y fase. El corpus de control tiene cobertura estrecha y selección intencional repetida.

# 20. Conclusiones

La ventana del selector es acotada por filas y la información que se pierde por esa consulta puede seguir disponible en SQLite. El fallo de LR con alusiones muestra una segunda causa: el prompt y el validador discrepan sobre el papel de la memoria. Los treinta turnos confirmados y sus datos de UI se recuperaron después de reiniciar. Una nueva identidad obtuvo un intento limpio. El reenvío y la sugerencia literal sirven como controles efectivos para reducir llamadas. Bajo consulta libre, el triplete de peticiones al motor y los 503 genéricos explican trabajo que podría evitarse con mejores contratos.

El control Rust muestra crecimiento pequeño en un camino secuencial. Ollama acumuló estados de prompt con prefijos distintos y liberó la memoria anónima al descargar el runner. La evaluación y el motor compartido requieren una política de recursos distinta de contar cuántas pestañas tiene abiertas la UI. La decisión de despliegue se puede sostener con pruebas de residencia, carga, contexto, restauración y perfiles concurrentes en el computador real. El punto de entrada para calidad y aprendizaje posterior es un corpus versionado por intención, fase y voz, seguido por medición de la ruta híbrida. El ajuste paramétrico se justifica si quedan errores que la cobertura y el contrato no resuelven.

# 21. Referencias técnicas

- Graphify Labs. Semántica de extracción y navegación. [Repositorio Graphify](https://github.com/graphify-labs/graphify).
- Ollama. Chat, opciones, contexto local y configuración versionada. [API de chat](https://docs.ollama.com/api/chat), [Contexto](https://docs.ollama.com/context-length), [FAQ local](https://docs.ollama.com/faq), [código de v0.40.5](https://github.com/ollama/ollama/tree/v0.40.5).
- Ollama y Qwen. Plantilla, streaming, artefacto e importación. [Modelfile](https://docs.ollama.com/modelfile), [Streaming](https://docs.ollama.com/api/streaming), [Qwen3.5 4B en Ollama](https://ollama.com/library/qwen3.5:4b), [Qwen3.5 4B original](https://huggingface.co/Qwen/Qwen3.5-4B), [Importación](https://docs.ollama.com/import).
- SQLite. [Transacciones](https://www.sqlite.org/lang_transaction.html), [Pragmas](https://www.sqlite.org/pragma.html), [VACUUM INTO](https://sqlite.org/lang_vacuum.html), [WAL](https://www.sqlite.org/wal.html).
- Docker y Linux. [Recursos de contenedor](https://docs.docker.com/engine/containers/resource_constraints/), [Docker stats](https://docs.docker.com/reference/cli/docker/container/stats/), [Métricas de runtime](https://docs.docker.com/engine/containers/runmetrics/), [cgroup v2](https://www.kernel.org/doc/html/latest/admin-guide/cgroup-v2.html).
- Liu y colaboradores. [Lost in the Middle](https://arxiv.org/abs/2307.03172).
- Lewis y colaboradores. [Retrieval-Augmented Generation for Knowledge-Intensive NLP Tasks](https://arxiv.org/abs/2005.11401).
- Hu y colaboradores. [LoRA](https://arxiv.org/abs/2106.09685).
- SIRCLE. [Diseño](../docs/modulo-01/diseno.md), [MedSP1000](../datos/medsp1000/README.md), [Adaptación LR](../datos/adaptaciones/lr/procedencia.md), [Guía](../specs/001-simulacion-clinica/quickstart.md), [Auditoría histórica](../specs/001-simulacion-clinica/evidencias/revision-pull-08a90308/auditoria.md).

# 22. Anexos y evidencias

## A. Reconocimiento y trazabilidad de línea

```sh
git status --short --branch
git log -1 --format='%H %ad %s' --date=iso-strict
git ls-files | awk -F/ '{print $1}' | sort | uniq -c
sha256sum graphify-out/graph.json
.graphify-venv/bin/graphify --version
.graphify-venv/bin/graphify path 'api.ts' 'qwen3.5:4b'
.graphify-venv/bin/graphify path 'api.ts' 'app/trabajadores.rs'
.graphify-venv/bin/graphify query 'reservar turno recuperar entrevista sqlite ollama' --budget 1400
.graphify-venv/bin/graphify explain 'sircle:servicio/inferencia'
.graphify-venv/bin/graphify explain 'sircle:volumen/sircle-pesos'
.graphify-venv/bin/graphify path 'app/router.rs' 'Volumen sircle-datos'
docker compose config -q
```

El JSON en disco contiene 4.909 entradas de arista. El informe generado muestra 4.908 aristas del grafo agrupado, con 4.786 entradas `EXTRACTED` y 123 `INFERRED` en el JSON. Se preservan ambas cifras con su unidad. De las entradas JSON, 4.762 tienen origen AST y 147 son uniones de arquitectura del script local. Hay 306 valores distintos de archivo fuente. El recorrido mínimo entre router y volumen sugirió un salto inferido de `timeout` hacia el healthcheck, con 0,85 de confianza, y notificó ocho rutas de igual longitud. Ese recorrido agrupa símbolos con un nombre común. El acceso efectivo se confirma siguiendo `Estado::consultar` → `abrir_existente` y el montaje de Compose. Para el catálogo, el JSON muestra tres valores de `source_file` debajo de `dataset/` y diecisiete bajo `datos/`. Para backend y frontend fueron 165 y 73. Esta cobertura basta para el mapa analizado, y deja explícita la diferencia entre catálogo representado por un índice y documentos efectivamente usados.

Los guiones permiten cotejar cronología y voz en las siguientes líneas.

- LR, inicio y adopción, original de actor en las líneas 7 y 17. [Guion LR](<../datos/medsp1000/mededportal_10181/scenario1/sp_actor/Case A-Asthma.md>).
- Nannu, dolor de paciente y tos reportada por familiar en la línea 5 del actor. [Guion Nannu](<../datos/medsp1000/mep_2374-8265.10924-s001/scenario3/sp_actor/C. Pneumonia with Septic Shock.md>).
- Dan, comienzo y jardín en la línea 29. [Guion Dan](<../datos/medsp1000/mededportal_3171/scenario1/sp_actor/Pulmonary Embolism Case Description.md>).
- Los candidatos del ensayo se leen de los JSON incluidos por `hechos.rs:7–9`. La adaptación en `datos/adaptaciones/lr/entrevista-lr.json` documenta otras preguntas, como fiebre y tos, que no aparecen entre los dos IDs importados para LR en esa función. [Fixture LR](../backend/tests/fixtures/lr/hechos_iniciales.json), [adaptación ampliada](../datos/adaptaciones/lr/entrevista-lr.json).

## B. Repetición de pruebas de aplicación y del motor

Los comandos de backend se ejecutan en la raíz. Para comprobar reproducibilidad de los valores usar una nueva carpeta por corrida. La réplica principal puede usar debug para comparar con la auditoría, y release para estimar la estación final. El script incluido crea su propio directorio usando `mkdir()`, lo que falla si se apunta accidentalmente a un resultado existente. El test no necesita bases previas, ni modificar el Compose original, ni usar datos de estudiantes verdaderos. Las dos identidades del script se agregan a su base privada y se asignan al docente de ensayo. Solo usa el motor aislado designado por argumento.

```sh
carpeta_auditoria=$(mktemp -d)
export CARGO_TARGET_DIR="$carpeta_auditoria/target"
cargo test --locked --manifest-path backend/Cargo.toml
cargo build --locked --manifest-path backend/Cargo.toml
python3 "$carpeta_auditoria/diagnostico.py" \
  --bin "$CARGO_TARGET_DIR/debug/sircle" --dir "$carpeta_auditoria/doble"
```

Para pruebas de navegador desde una copia de la raíz, `cd frontend`, `npm ci`, `npm test` y `SIRCLE_CHROMIUM=/ruta/chromium node --test tests/flujo_pendiente.test.mjs`. El build del ejemplo usa rutas bajo `docs/referencias/html-semana5/` y los archivos quedan en `dist/` de la copia. En un host con Podman o Docker se puede levantar el motor aislado, probar `/api/version` y descargar el tag público. Comparar digest antes de medir. Exportar versión, metadata de `/api/show`, inventario y `/api/ps` antes y después de cada cambio de perfil. El comando real de prueba es idéntico al del doble con `--dir` distinto, un puerto libre y el argumento `--ollama`.

```sh
# En una instancia temporal reservada a estas pruebas:
mkdir -p "$carpeta_auditoria/pesos"
podman run --rm --name sircle-auditoria-ollama \
  -p 127.0.0.1:21434:11434 \
  -v "$carpeta_auditoria/pesos:/root/.ollama:Z" \
  -e OLLAMA_NO_CLOUD=1 -e OLLAMA_NUM_PARALLEL=1 -e OLLAMA_MAX_LOADED_MODELS=1 \
  docker.io/ollama/ollama:0.40.5 serve
# En otra terminal, con la misma ruta temporal:
curl -fsS http://127.0.0.1:21434/api/pull \
  -H 'Content-Type: application/json' -d '{"model":"qwen3.5:4b","stream":false}'
curl -fsS http://127.0.0.1:21434/api/tags | jq -e \
  '.models[] | select(.name=="qwen3.5:4b" and .digest=="d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04")'
python3 "$carpeta_auditoria/diagnostico.py" \
  --bin "$CARGO_TARGET_DIR/debug/sircle" --dir "$carpeta_auditoria/real" \
  --puerto 21981 --ollama http://127.0.0.1:21434
```

Para comprobar los resultados consolidados, usar `jq -r '[.turno,.http,.memoria,.input_utf8,.backend_ms,.motor.prompt_eval_count] | @tsv'` sobre la salida del script. `backend.json` agrega los controles de reinicio, literal y copia SQLite. Cada `solicitud-*.json` captura los contenidos estructurados de una petición real en los seis cortes. `directo.jsonl` guarda los resultados por modo térmico. Es útil conservar logs de inferencia y repetir un ensayo con el mismo payload y `stream:false`, para que la comparación de latencia controle el modo de transmisión. Los valores de TTFT se miden con `stream:true`, y la descarga explícita se realiza antes de cada fase fría. `/api/ps` se comprueba antes de continuar. El proceso de servicio se mantiene vivo, por lo que `descargado` caracteriza runner descargado con pesos en disco y posible caché del host.

Para repetir el perfil de cgroup en Linux, obtener PID con `podman inspect --format '{{.State.Pid}}' sircle-auditoria-ollama`, leer la línea `0::` de `/proc/<PID>/cgroup` y abrir el directorio correspondiente bajo `/sys/fs/cgroup`. Cada segundo concatenar hora, `memory.current`, `memory.stat`, `cpu.stat`, `memory.events` y `MemAvailable` del host. Leer además `/api/ps` al cambiar de modo. La diferencia de `usage_usec` dividida por el tiempo de pared da consumo efectivo en núcleos lógicos. La tasa porcentual en Docker puede superar 100 cuando se usan varios cores. Tomar un periodo en reposo, uno de conversación, uno de evaluación, el retorno a entrevista y el periodo posterior a la descarga. Para una prueba de crecimiento con muchos prompts únicos, repetir la misma distribución bajo el mismo límite de caché y comprobar si el tamaño llega a una meseta o sigue creciendo. Evitar purgar cachés de una estación que esté en uso.

Las pruebas Rust especiales con motor real se pueden ejecutar sobre otro banco cuando el servidor esté disponible. `SIRCLE_OLLAMA_URL=<url> cargo test --locked --manifest-path backend/Cargo.toml --test agente_evaluador -- --ignored --nocapture` crea los intentos del evaluador en sus propios fixtures. Algunas pruebas HTTP restantes requieren el intento técnico particular documentado en quickstart y `SIRCLE_URL`. El recorte de evaluación puede estudiarse desde un request de E12 ya conservado, y también desde una nueva entrega compuesta por doce hipótesis con justificaciones ficticias largas. Si se usa el request conservado, la prueba caracteriza el motor ante exactamente ese payload. Solo una ejecución por la ruta actual de entrega caracteriza cola, construcción de evidencia, validación y confirmación de la evaluación nueva.

## C. Diagnóstico reproducible

Guardar el siguiente bloque como `diagnostico.py` en la carpeta temporal, ejecutar desde la raíz y conservar los archivos de resultados junto con las versiones de herramientas. El programa de base está diseñado para Linux por la lectura de `/proc`. La salida de doble HTTP carece de métricas de generación a propósito. El proxy opcional sólo debe apuntar a la instancia de Ollama preparada para esta prueba.

```python
#!/usr/bin/env python3
"""Auditoría SIRCLE. Usa una base y un backend desechables, con doble o proxy real."""
import argparse
import collections
import http.server
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import threading
import time
import urllib.error
import urllib.request

MODELO = "qwen3.5:4b"
DIGEST = "d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04"
CORTES = (1, 3, 6, 12, 20, 30)
A = "¿Cuándo comenzaste a sentir la falta de aire?"
B = "¿Conoces antecedentes médicos de tu familia biológica?"
ESPERADO = ("lr-inicio", "lr-antecedentes-familiares")
TICKS = os.sysconf("SC_CLK_TCK")
HTTP = urllib.request.build_opener(urllib.request.ProxyHandler({}))

def peticion(url, cuerpo=None, cookie=None, clave=None, metodo=None):
    headers = {"Content-Type": "application/json"}
    if cookie:
        headers["Cookie"] = cookie
    if clave:
        headers["Idempotency-Key"] = clave
    req = urllib.request.Request(url, None if cuerpo is None else json.dumps(cuerpo).encode(),
                                 headers, method=metodo)
    inicio = time.perf_counter()
    try:
        res = HTTP.open(req, timeout=195)
    except urllib.error.HTTPError as error:
        res = error
    with res:
        raw = res.read()
        return res.status, json.loads(raw) if raw else None, res.headers, 1000 * (time.perf_counter() - inicio)

def leer_procesos(pid):
    hijos = Path(f"/proc/{pid}/task/{pid}/children").read_text().split()
    totals = collections.Counter()
    for id_ in [str(pid), *hijos]:
        ruta = Path("/proc") / id_
        try:
            mem = (ruta / "smaps_rollup").read_text().splitlines()
            stat = (ruta / "stat").read_text().rsplit(") ", 1)[1].split()
        except (FileNotFoundError, ProcessLookupError):
            continue
        for linea in mem[1:]:
            nombre, valor = linea.split(":", 1)
            if nombre in {"Rss", "Pss", "Pss_Anon", "Pss_File", "Swap"}:
                totals[nombre + "_KiB"] += int(valor.split()[0])
        totals["cpu_ticks"] += int(stat[11]) + int(stat[12])
        totals["procesos"] += 1
    return dict(totals)

def directo(url, carga):
    carga = dict(carga, stream=True)
    req = urllib.request.Request(url + "/api/chat", json.dumps(carga).encode(),
                                 {"Content-Type": "application/json"})
    inicio = time.perf_counter()
    primero = None
    partes = []
    ultimo = {}
    with HTTP.open(req, timeout=195) as res:
        for linea in res:
            ultimo = json.loads(linea)
            trozo = ultimo.get("message", {}).get("content")
            if trozo:
                if primero is None:
                    primero = 1000 * (time.perf_counter() - inicio)
                partes.append(trozo)
    salida = {k: ultimo.get(k) for k in ("done_reason", "load_duration", "prompt_eval_count",
                                         "prompt_eval_duration", "eval_count", "eval_duration")}
    salida.update(ttft_ms=primero, total_ms=1000 * (time.perf_counter() - inicio),
                  contenido="".join(partes))
    ns = salida["eval_duration"]
    salida["salida_tokens_s"] = salida["eval_count"] / (ns / 1e9) if ns and salida["eval_count"] else None
    return salida

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", required=True, type=Path)
    ap.add_argument("--dir", required=True, type=Path, help="Directorio nuevo para resultados")
    ap.add_argument("--puerto", type=int, default=21881)
    ap.add_argument("--ollama", help="Instancia aislada reservada a la prueba")
    args = ap.parse_args()
    args.dir.mkdir()
    base = args.dir / "sircle.sqlite"
    origen = f"http://127.0.0.1:{args.puerto}"
    captura = []
    conteo = collections.Counter()

    class Motor(http.server.BaseHTTPRequestHandler):
        def contestar(self, status, data):
            raw = json.dumps(data, ensure_ascii=False).encode()
            self.send_response(status)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(raw)))
            self.end_headers()
            self.wfile.write(raw)

        def log_message(self, *unused):
            pass

        def do_GET(self):
            conteo[self.path] += 1
            if args.ollama:
                status, data, _, _ = peticion(args.ollama + self.path)
            else:
                status, data = 200, {"models": [{"name": MODELO, "digest": DIGEST}]}
            self.contestar(status, data)

        def do_POST(self):
            conteo[self.path] += 1
            raw = self.rfile.read(int(self.headers["Content-Length"]))
            carga = json.loads(raw)
            datos = json.loads(carga["messages"][1]["content"])
            if args.ollama:
                status, data, _, _ = peticion(args.ollama + self.path, carga)
            else:
                eleccion = ESPERADO[1] if "familia" in datos["pregunta"] else ESPERADO[0]
                if "sanguíneo" in datos["pregunta"]:
                    eleccion = "sin_hecho"
                data = {"model": MODELO, "done": True,
                        "message": {"content": json.dumps({"hecho_id": eleccion})}}
                status = 200
            captura.append((len(raw), carga, datos, data))
            self.contestar(status, data)

    motor = http.server.ThreadingHTTPServer(("127.0.0.1", args.puerto + 1), Motor)
    threading.Thread(target=motor.serve_forever, daemon=True).start()
    sircle = str(args.bin.resolve())
    env = dict(os.environ, OLLAMA_URL=f"http://127.0.0.1:{args.puerto + 1}")
    log = (args.dir / "axum.log").open("w")
    filas = []
    proc = None

    def preparar(*argv):
        subprocess.run([sircle, *map(str, argv)], check=True, stdout=log, stderr=log)

    def arrancar():
        child = subprocess.Popen([sircle, "servir", "--db", str(base), "--direccion",
                                  f"127.0.0.1:{args.puerto}"], env=env, stdout=log, stderr=log)
        for _ in range(100):
            try:
                peticion(origen + "/api/sesiones")
            except (urllib.error.URLError, ConnectionError):
                time.sleep(.05)
            else:
                return child
        child.terminate()
        child.wait(timeout=10)
        raise RuntimeError("Axum no inició")

    def sesion(identidad):
        status, _, h, _ = peticion(origen + "/api/sesiones", {"identidad": identidad})
        assert status == 201
        return h["Set-Cookie"].split(";", 1)[0]

    def intento(cookie, identidad):
        status, dato, _, _ = peticion(origen + "/api/intentos", {"actividad_id": "lr-ensayo"},
                                     cookie, "intento-" + identidad)
        assert status in (200, 201), dato
        return dato["intento_id"]

    def detener():
        proc.terminate()
        proc.wait(timeout=15)

    def enviar(ruta, cookie, cuerpo, clave):
        anterior = len(captura)
        red = conteo.copy()
        status, dato, _, ms = peticion(ruta + "/turnos", cuerpo, cookie, clave)
        cambios = dict(conteo - red)
        medidas = {"http": status, "backend_ms": round(ms, 3), "red": cambios,
                   "tipo": dato.get("tipo_respuesta"), "respuesta": dato.get("respuesta"),
                   "error": dato.get("mensaje")}
        carga = None
        if len(captura) > anterior:
            nbytes, carga, datos, respuesta = captura[-1]
            medidas.update(http_bytes=nbytes, input_utf8=sum(len(m["content"].encode()) for m in carga["messages"]),
                           memoria=len(datos["intercambios_confirmados"]),
                           candidatos=len(datos["candidatos"]),
                           seleccion=respuesta.get("message", {}).get("content"),
                           motor={k: respuesta.get(k) for k in ("load_duration", "total_duration",
                               "prompt_eval_count", "prompt_eval_duration", "eval_count", "eval_duration",
                               "done_reason")})
        return medidas, carga

    try:
        preparar("preparar", "--db", base, "--fuentes", "datos", "--rubrica-ensayo")
        with sqlite3.connect(base) as db:
            for nombre in ("auditoria-1", "auditoria-2"):
                db.execute("INSERT INTO identidades(id,rol) VALUES(?, 'estudiante')", (nombre,))
                db.execute("INSERT INTO asignaciones(actividad_id,estudiante_id,docente_id) VALUES('lr-ensayo',?,'docente-demo')", (nombre,))
        proc = arrancar()
        cookie = sesion("auditoria-1")
        id_ = intento(cookie, "auditoria-1")
        preparar("resolver-pre-ensayo", "--db", base, "--intento", id_)
        ruta = origen + "/api/intentos/" + id_
        for n in range(1, 31):
            previo = leer_procesos(proc.pid)
            texto = A if n % 2 else B
            datos, carga = enviar(ruta, cookie, {"texto": texto}, str(n))
            posterior = leer_procesos(proc.pid)
            datos.update(turno=n, esperado=ESPERADO[(n+1) % 2],
                         backend_cpu_ms=(posterior["cpu_ticks"] - previo["cpu_ticks"]) * 1000 / TICKS,
                         procesos=posterior)
            filas.append(datos)
            if n in CORTES and carga:
                (args.dir / f"solicitud-{n}.json").write_text(json.dumps(carga, ensure_ascii=False))
            print(json.dumps(datos, ensure_ascii=False), flush=True)
        previo = peticion(ruta, cookie=cookie)[1]
        detener()
        proc = arrancar()
        igual_cookie = peticion(ruta, cookie=cookie)[1]
        cookie = sesion("auditoria-1")
        nuevas_credenciales = peticion(ruta, cookie=cookie)[1]
        replay, _ = enviar(ruta, cookie, {"texto": B}, "30")
        contexto, _ = enviar(ruta, cookie, {"texto": "¿Y eso?"}, "alusion")
        ausente, _ = enviar(ruta, cookie, {"texto": "¿Cuál es tu grupo sanguíneo?"}, "ausente")
        otro = sesion("auditoria-2")
        ajeno = peticion(ruta, cookie=otro)[0]
        id_otro = intento(otro, "auditoria-2")
        preparar("resolver-pre-ensayo", "--db", base, "--intento", id_otro)
        ruta_otro = origen + "/api/intentos/" + id_otro
        nuevo, _ = enviar(ruta_otro, otro, {"texto": A}, "nuevo")
        literal_id = next(s["id"] for s in peticion(ruta, cookie=cookie)[1]["sugerencias"]
                          if s["texto"] == "¿Desde cuándo comenzó?")
        literal, _ = enviar(ruta, cookie, {"texto": "¿Desde cuándo comenzó?",
                                           "sugerencia_id": literal_id}, "literal")
        largo = A + " " + ("comentario de ensayo sobre otro tema " * 40)
        estres = []
        for n in range(4):
            datos, carga = enviar(ruta_otro, otro, {"texto": largo[:1000]}, f"largo-{n}")
            estres.append(datos)
        if carga:
            (args.dir / "solicitud-larga.json").write_text(json.dumps(carga, ensure_ascii=False))
        respaldada = args.dir / "copia.sqlite"
        preparar("respaldar", "--db", base, "--destino", respaldada)
        with sqlite3.connect(respaldada) as db:
            tablas = {tabla: db.execute(f"SELECT count(*) FROM {tabla}").fetchone()[0]
                      for tabla in ("turnos", "trazas_turno", "rechazos_mensajes", "operaciones")}
            integridad = {
                "sqlite_python": sqlite3.sqlite_version,
                "version": db.execute("PRAGMA user_version").fetchone()[0],
                "journal": db.execute("PRAGMA journal_mode").fetchone()[0],
                "integrity": db.execute("PRAGMA integrity_check").fetchone()[0],
                "fk_errores": len(db.execute("PRAGMA foreign_key_check").fetchall()),
                "tablas": tablas,
                "bytes_trazas": db.execute("SELECT sum(length(CAST(detalle AS BLOB))) FROM trazas_turno").fetchone()[0],
            }
        controles = dict(reinicio_misma_cookie=previo == igual_cookie,
                         reinicio_nueva_cookie=previo == nuevas_credenciales,
                         turnos_previos=len(previo["turnos"]), replay=replay, otro_http=ajeno,
                         otro_intento=id_ != id_otro, nuevo=nuevo, alusion=contexto, ausente=ausente,
                         literal=literal, estres=estres, sqlite=integridad)
        (args.dir / "backend.json").write_text(json.dumps(dict(filas=filas, controles=controles),
                                                               ensure_ascii=False, indent=2))
        if args.ollama:
            for n in CORTES:
                archivo = args.dir / f"solicitud-{n}.json"
                carga = json.loads(archivo.read_text())
                for modo in ("descargado", "residente"):
                    if modo == "descargado":
                        peticion(args.ollama + "/api/generate", {"model": MODELO, "keep_alive": 0})
                    for _ in range(10):
                        if modo != "descargado" or not peticion(args.ollama + "/api/ps")[1]["models"]:
                            break
                        time.sleep(.25)
                    else:
                        raise RuntimeError("El modelo sigue residente")
                    medidas = directo(args.ollama, carga)
                    with (args.dir / "directo.jsonl").open("a") as out:
                        print(json.dumps(dict(turno=n, modo=modo, **medidas), ensure_ascii=False), file=out)
    finally:
        if proc and proc.poll() is None:
            detener()
        motor.shutdown()
        log.close()

if __name__ == "__main__":
    main()
```

## D. Resultados de inferencia CPU y límites de la comparación

### Entrevista con motor real y estados de residencia

El motor aislado fue Ollama 0.40.5 con Qwen3.5 4B en GGUF Q4_K_M y el digest fijado en el repositorio. `/api/tags` registró un artefacto de 3.324.173.934 bytes y 4,2 mil millones de parámetros. `/api/show` informó capacidad de entrenamiento de 262.144 tokens y una plantilla expuesta como `{{ .Prompt }}`. El backend envió dos roles. El lanzador del runner registró `--no-jinja --chat-template chatml`. La plantilla expuesta por el endpoint y la aplicación de roles en el runtime se comprueban así por vías distintas. El contexto observado del slot fue 2.048, el runner informó cuatro hilos y se ejecutó en CPU. `temperature=0` en el request sobreescribió la temperatura del artefacto, mientras los logs informaron `presence_penalty=1.5`, `top_k=20` y `top_p=0.95`. Los contadores de entrada son los que reportó el motor. El contraste de solicitudes idénticas mantuvo el mismo contador de entrada en las primeras réplicas y redujo fuertemente el prefill y el TTFT. El contador por sí solo no informa cuánto prefijo se volvió a calcular.

Se registraron 30 turnos breves por backend. Coincidieron selección y confirmación en 30 de 30 y los estados HTTP fueron 201 en 30 turnos. La mediana del tiempo total del backend fue 14,252 s, con mínimo 9,225 s y máximo 15,962 s. La secuencia incluye un arranque frío seguido de solicitudes residentes. El primer turno arrancó con runner descargado. El estado residente posterior puede exigir un nuevo prefill, como registraron los logs del runner al invalidar checkpoints o reprocesar un prefijo. El acierto medido corresponde solo a las dos preguntas de control alternadas de LR.

| Turno | HTTP | Tokens entrada | Tokens salida | Backend s | Carga s | Prefill s | Generación t/s | Cierre |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 201 | 193 | 10 | 12,324 | 5,106 | 6,153 | 9,69 | stop |
| 3 | 201 | 338 | 11 | 12,371 | 0,001 | 11,192 | 9,60 | stop |
| 6 | 201 | 405 | 18 | 14,158 | 0,001 | 12,054 | 9,08 | stop |
| 12 | 201 | 407 | 17 | 14,583 | 0,001 | 12,616 | 9,19 | stop |
| 20 | 201 | 410 | 18 | 15,404 | 0,001 | 13,260 | 8,87 | stop |
| 30 | 201 | 411 | 18 | 15,962 | 0,001 | 13,910 | 9,31 | stop |

La matriz directa reproduce la carga archivada en cada corte y cambia solo `stream` a verdadero. El modo descargado se comprobó en `/api/ps`. El modo residente repite la misma carga inmediatamente y puede beneficiarse de una coincidencia exacta de prefijo. Por eso la comparación térmica no se debe leer como el ahorro promedio de pasar de frío a caliente con preguntas distintas. El TTFT es tiempo al primer fragmento de contenido y se informa por separado del tiempo total.

| Turno | Modo | Tokens entrada | Tokens salida | TTFT s | Total s | Carga s | Generación t/s | ID | Cierre |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| 1 | descargado | 193 | 10 | 11,604 | 12,630 | 5,357 | 9,74 | `lr-inicio` | stop |
| 1 | residente | 193 | 10 | 0,260 | 1,271 | 0,001 | 9,89 | `lr-inicio` | stop |
| 3 | descargado | 338 | 11 | 14,910 | 16,181 | 5,110 | 8,66 | `lr-inicio` | stop |
| 3 | residente | 338 | 11 | 0,271 | 1,511 | 0,001 | 8,87 | `lr-inicio` | stop |
| 6 | descargado | 405 | 18 | 17,342 | 19,274 | 5,106 | 9,32 | `lr-antecedentes-familiares` | stop |
| 6 | residente | 405 | 18 | 0,270 | 2,173 | 0,001 | 9,46 | `lr-antecedentes-familiares` | stop |
| 12 | descargado | 407 | 17 | 18,473 | 20,313 | 5,112 | 9,24 | `lr-antecedentes-familiares` | stop |
| 12 | residente | 407 | 17 | 0,274 | 2,146 | 0,001 | 9,08 | `lr-antecedentes-familiares` | stop |
| 20 | descargado | 410 | 18 | 17,324 | 19,222 | 5,104 | 9,49 | `lr-antecedentes-familiares` | stop |
| 20 | residente | 410 | 18 | 0,234 | 2,143 | 0,001 | 9,43 | `lr-antecedentes-familiares` | stop |
| 30 | descargado | 411 | 18 | 17,861 | 19,809 | 5,114 | 9,24 | `lr-antecedentes-familiares` | stop |
| 30 | residente | 411 | 18 | 0,267 | 2,178 | 0,001 | 9,42 | `lr-antecedentes-familiares` | stop |

En el backend conectado a Qwen, la vista se recuperó igual con la misma cookie (sí) y con la cookie nueva de la misma identidad (sí). Antes del reinicio se habían confirmado 30 turnos. El reenvío dio 200, el intento ajeno 403, el primer turno del nuevo intento 201 con memoria 0, la alusión 503 con selección `lr-inicio` y la ausencia 201 con tipo `dato_ausente`. El literal devolvió 201 con 0 rutas de red a Ollama.

| Pregunta larga consecutiva | Intercambios enviados | Bytes de mensaje | Tokens reportados de entrada | HTTP |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 1 | 1942 | 448 | 201 |
| 2 | 2 | 3091 | 699 | 201 |
| 3 | 3 | 4240 | 953 | 201 |
| 4 | 3 | 5195 | 1133 | 201 |

### Pruebas de frontera y cambios de perfil

El request evaluador se tomó del fixture histórico E12 tres-de-cuatro. La prueba directa no pasa por validación ni escritura de una entrega nueva. La frontera de 2.048 sustituyó las cuatro preguntas del payload por secuencias sintéticas de hasta 1.000 caracteres cada una, con códigos que fragmentan en varios tokens cortos. Se enviaron directamente para aislar la respuesta del motor. Las tres preguntas previas de esa carga se sintetizaron y no proceden de turnos confirmados en SQLite. Los prefijos distintos de la última serie son controles de infraestructura con temas neutros y no pretenden reproducir un diálogo clínico.

| Escenario | Tokens entrada | Tokens salida | TTFT s | Total s | Carga s | Cierre |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `largo_actual_2048` | 1133 | 10 | 35,628 | 36,720 | 0,001 | stop |
| `evaluador_e12_4096` | 1083 | 905 | 41,519 | 147,646 | 5,311 | stop |
| `volver_entrevista_2048` | 193 | 10 | 11,984 | 13,069 | 5,303 | stop |
| `frontera_diagnostica_2048` | 1026 | 19 | 31,356 | 33,672 | 0,001 | stop |
| `prefijo_distinto_1` | 57 | 17 | 6,875 | 8,720 | 5,109 | stop |
| `prefijo_distinto_2` | 56 | 17 | 2,037 | 3,915 | 0,001 | stop |
| `prefijo_distinto_3` | 54 | 16 | 1,964 | 3,737 | 0,001 | stop |
| `prefijo_distinto_4` | 59 | 16 | 1,970 | 3,829 | 0,001 | stop |
| `prefijo_distinto_5` | 56 | 17 | 2,036 | 3,860 | 0,001 | stop |
| `prefijo_distinto_6` | 57 | 16 | 2,092 | 3,776 | 0,001 | stop |
| `prefijo_distinto_7` | 56 | 16 | 2,038 | 3,702 | 0,001 | stop |
| `prefijo_distinto_8` | 56 | 16 | 2,037 | 3,758 | 0,001 | stop |
| `directo_sin_stream_1` | 193 | — | — | 7,301 | 0,001 | — |
| `directo_sin_stream_30` | 411 | — | — | 17,043 | 0,001 | — |

Se observó descarga del runner en 2/2 órdenes explícitas al consultar `/api/ps`. Esta prueba verifica liberación por gestión de residencia. Para medir cumplimiento del plazo exacto de diez minutos, repetir sin solicitudes y medir el evento de expiración.

### Contabilidad de memoria del contenedor

El cgroup se muestreó 980 veces a aproximadamente un segundo durante la ventana registrada. El máximo de `memory.current` fue 6382,1 MiB. Los máximos desglosados fueron 4388,9 MiB anónimos y 1976,0 MiB respaldados por archivo. Estos máximos pueden ocurrir en muestras distintas. El mínimo de `MemAvailable` del host en ese intervalo fue 5510,5 MiB. El profiler inició después de que comenzara la inferencia real, y sus primeras muestras ya contenían el modelo cargado. Para construir una línea de reposo se emplean las descargas observadas en la misma instancia cuando están disponibles.

En los 390,7 s de la serie corta cubiertos por el monitor hasta confirmar el turno 30, el cgroup consumió 1556,3 segundos de CPU, equivalentes a 3,98 núcleos lógicos de media durante ese intervalo. El máximo de memoria anónima en ese tramo fue 3796,4 MiB. El alcance no incluye el arranque inicial completo, las preguntas de frontera ni la evaluación posterior.
En las 609 muestras ampliadas, el cgroup registró un máximo de 0 bytes de swap y contadores OOM=0 y OOM kill=0.

| Fase complementaria | Pico cgroup MiB | Pico anónima MiB | CPU media en núcleos lógicos | Muestras |
| --- | ---: | ---: | ---: | ---: |
| `largo_actual_2048` | 5738,4 | 3746,8 | 3,98 | 37 |
| `evaluador_e12_4096` | 5699,4 | 3707,7 | 3,90 | 148 |
| `volver_entrevista_2048` | 5529,8 | 3538,9 | 3,09 | 13 |
| `frontera_diagnostica_2048` | 5736,8 | 3745,8 | 3,98 | 34 |
| `prefijo_distinto_1` | 5507,9 | 3516,3 | 2,46 | 9 |
| `prefijo_distinto_2` | 5613,6 | 3621,4 | 3,99 | 4 |
| `prefijo_distinto_3` | 5717,5 | 3726,1 | 3,99 | 4 |
| `prefijo_distinto_4` | 5823,1 | 3830,8 | 3,97 | 4 |
| `prefijo_distinto_5` | 5926,5 | 3934,8 | 3,99 | 3 |
| `prefijo_distinto_6` | 6031,3 | 4037,7 | 3,99 | 4 |
| `prefijo_distinto_7` | 6133,8 | 4141,2 | 3,99 | 4 |
| `prefijo_distinto_8` | 6236,4 | 4243,9 | 3,99 | 4 |
| `directo_sin_stream_1` | 6360,2 | 4367,6 | 3,99 | 7 |
| `directo_sin_stream_30` | 6382,1 | 4388,9 | 3,97 | 17 |

Después de la última descarga, la última muestra registró 1998,1 MiB de cgroup, 16,1 MiB anónimos y 1976,0 MiB respaldados por archivo. Esa separación permite distinguir memoria anónima liberada de caché de archivo retenida.

### Interpretación de la frontera y de la evaluación

El warning de Ollama de la prueba de frontera registró `limit=1026 prompt=2911 keep=4 new=1026`. La configuración del slot seguía en 2.048. En el código upstream fijado, la preparación de `/completion` tokeniza la entrada cuando se activa el camino de recorte y se supera la longitud completa. En ese caso preserva `num_keep` y conserva solo el final necesario para dejar libre aproximadamente la mitad de contexto. Se perdieron 1.885 tokens antes de que el runner comenzara, y la cifra de tokens que recibe el runner ya corresponde al prompt reducido. `num_predict=72` es un límite de salida y no previene por sí solo este recorte. En SIRCLE, `Chat` deserializa `eval_count` pero omite `prompt_eval_count` y la API actual no comprueba la longitud esperada. La API directa devolvió el ID `sin_hecho` con `done_reason=stop` y 1.026 tokens de entrada reportados. La salida completa aparente no señaló la pérdida de contenido. La pregunta sintética comenzaba por una consulta de inicio válida y el recorte hizo que el resultado dejara de identificarla. No se efectuó commit de esa prueba directa. SIRCLE podría aceptar un ID seleccionado sobre una entrada incompleta si el resto de la validación lo admite. El caso de frontera respeta la longitud por pregunta pero sintetiza tres filas anteriores en el payload directo. Por ello confirma el mecanismo y no una tasa de truncamiento observada en el circuito de la reunión. [Código de recorte en Ollama 0.40.5](https://github.com/ollama/ollama/blob/v0.40.5/llm/llama_server.go#L281).

El request de evaluación histórico en 4.096 registró 1.083 tokens de entrada, 905 de salida, 41,519 s al primer fragmento y 147,646 s total. El JSON terminó con motivo `stop`. Frente al resultado archivado coincidieron ocho de ocho juicios y siete de ocho conjuntos de citas. En valoración la salida nueva citó dos IDs permitidos, frente a uno en el original. Durante la transición de perfil, `/api/ps` cambió 2.048 → 4.096 → 2.048. El runner informó KV de 64 → 128 → 64 MiB. La carga duró 5,311 s al pasar a evaluación y 5,303 s al volver a entrevista. La muestra confirma coste de recarga en esta configuración. Cuantificar su frecuencia durante el piloto requiere una mezcla de trabajo y reconciliar cada solicitud con los logs. La ejecución directa de E12 midió el motor ante un artefacto previo, y la suite actual con dobles cubrió cola, validación y escritura.

La serie de prefijos neutros permitió identificar un componente concreto del crecimiento de RAM. El pico anónimo fue 3.516,3 MiB en la primera entrada y 4.243,9 MiB en la octava, una diferencia de 727,6 MiB. El incremento se acompañó de líneas de `cache state` que llegaron a ocho prompts y 821,962 MiB de estados guardados al alternar con el control posterior. La latencia se mantuvo en unos cuatro segundos por prefijo breve residente pese al crecimiento. La segunda descarga volvió a dejar unos 16 MiB anónimos en el cgroup. La mayor parte de lo que permaneció correspondía a archivos, tal como muestra el desglose. La explicación confirmada en ese banco es retención recuperable de estados de prompt y residencia de modelo, con un presupuesto de caché alto. Una fuga no es necesaria para producir ese patrón. Confirmar el incidente original requiere medir su distribución de prompts e inactividad, porque el tamaño de caché de la secuencia alternante de LR fue menor y la estación docente puede tener otro perfil de cola.

Las solicitudes directas sin streaming a los cortes 1 y 30 se realizaron al final de la serie de prefijos diversos. Mantienen el payload del backend y runner residente. Reiniciar la comparación inmediatamente después de una llamada idéntica habría medido otra combinación de prefijo caliente. Las cifras directas de 7,301 y 17,043 segundos frente a las de backend documentan por qué una resta entre tiempos con históricos distintos no estima el coste de Axum. El doble HTTP limita el cálculo del costo del backend en ausencia de inferencia y permitió medir el tráfico de inventario. Para cuantificar overhead real de manera más precisa, alternar repeticiones gemelas con backend y directo, con prefix cache controlada y orden balanceado.


## E. Reproducción de frontera, E12 y pruebas de capacidad

Para repetir el complemento, guardar el siguiente bloque como `complemento.py` junto a `diagnostico.py` y ejecutarlo tras completar la matriz real. Usa una petición E12 conservada de datos ficticios. Los estados de `/api/ps` se guardan en JSON por cada ensayo. En las sondas con prefijos diversos se conserva el formato de decisión y se cambia el contenido de los mensajes. La variación solo busca observar caché y reproducibilidad del runner. En contradicciones clínicas se debe usar el corpus de actor, puesto que la sonda usa palabras neutrales ajenas a la clínica.

```sh
python3 "$carpeta_auditoria/complemento.py" http://127.0.0.1:21434 "$carpeta_auditoria/real"
```

```python
import json
import random
import string
import urllib.error
import sys
import time
from pathlib import Path

from diagnostico import A, MODELO, directo, peticion

url, dir_resultados = sys.argv[1:]
base = Path(dir_resultados)
salida = base / "complemento.jsonl"
realizadas = {json.loads(linea)["nombre"] for linea in salida.read_text().splitlines()} if salida.exists() else set()
archivo = Path("specs/001-simulacion-clinica/evidencias/h3/T065/e12-repetido.json")
aprobada = json.loads(archivo.read_text())["tres"]["traza"]["invocacion"]["solicitud"]
corta = json.loads((base / "solicitud-1.json").read_text())
larga = json.loads((base / "solicitud-larga.json").read_text())

def ps():
    status, cuerpo, _, _ = peticion(url + "/api/ps")
    assert status == 200
    return cuerpo["models"]

def guardar(registro):
    with salida.open("a") as out:
        print(json.dumps(registro, ensure_ascii=False), file=out)

def llamar(nombre, carga):
    if nombre in realizadas:
        return
    inicio = time.time()
    anterior = ps()
    try:
        medicion = directo(url, carga)
    except urllib.error.HTTPError as error:
        guardar(dict(nombre=nombre, inicio=inicio, fin=time.time(), antes=anterior,
                     despues=ps(), http=error.code, error=error.read().decode()))
    else:
        guardar(dict(nombre=nombre, inicio=inicio, fin=time.time(),
                     antes=anterior, despues=ps(), **medicion))

def descargar():
    antes = ps()
    inicio = time.time()
    status, cuerpo, _, ms = peticion(url + "/api/generate", {"model": MODELO, "keep_alive": 0})
    for _ in range(20):
        modelos = ps()
        if not modelos:
            break
        time.sleep(.25)
    guardar(dict(nombre="descarga", inicio=inicio, fin=time.time(), antes=antes,
                 despues=modelos, status=status, ms=ms, done_reason=cuerpo.get("done_reason")))
    assert not modelos

# Cambio de perfil en una única instancia. E12 es una solicitud histórica de prueba.
llamar("largo_actual_2048", larga)
llamar("evaluador_e12_4096", aprobada)
llamar("volver_entrevista_2048", corta)
# Cada pregunta respeta el límite HTTP. Las tres filas se sintetizan en la
# captura para comprobar el motor sin exigir su confirmación previa en SQLite.
datos = json.loads(larga["messages"][1]["content"])
rng = random.Random(1211)
def borde():
    ids = " ".join("".join(rng.choices(string.ascii_letters + string.digits, k=6))
                   for _ in range(145))
    return (A + " Lista ficticia de códigos: " + ids)[:1000]
datos["pregunta"] = borde()
for anterior in datos["intercambios_confirmados"]:
    anterior["pregunta"] = borde()
larga["messages"][1]["content"] = json.dumps(datos, ensure_ascii=False, separators=(",",":"))
(base / "solicitud-frontera.json").write_text(json.dumps(larga, ensure_ascii=False))
llamar("frontera_diagnostica_2048", larga)
descargar()
for n, texto in enumerate(("Astronomía y mapas celestes", "Panadería y tiempos de horno",
                           "Botánica de jardines urbanos", "Encuadernación y fibras de papel",
                           "Óptica y enfoque de una cámara", "Pintura y mezcla de pigmentos",
                           "Geometría de figuras planas", "Meteorología y nubes costeras"), 1):
    carga = dict(corta, messages=[
        {"role": "system", "content": texto + ". " + texto + ". Devuelve el ID lr-inicio."},
        {"role": "user", "content": "Prueba sintética del estado del runner. Devuelve el JSON solicitado."},
    ])
    llamar(f"prefijo_distinto_{n}", carga)
for n in (1, 30):
    carga = json.loads((base / f"solicitud-{n}.json").read_text())
    inicio = time.time()
    status, datos, _, ms = peticion(url + "/api/chat", carga)
    guardar(dict(nombre=f"directo_sin_stream_{n}", inicio=inicio, fin=time.time(),
                 status=status, total_ms=ms, contenido=datos.get("message", {}).get("content"),
                 tokens=datos.get("prompt_eval_count"), carga_ns=datos.get("load_duration")))
descargar()
time.sleep(4)
```

En la prueba de aceptación de Docker, crear un proyecto único mediante `docker compose -p <proyecto-de-ensayo> config` y verificar que no se reutilicen volúmenes de la instalación docente ni se interfiera el puerto de otra instancia. Validar las sondas de SQLite y modelo, elegir una identidad ficticia, crear y continuar un intento y guardar medición, apunte y turno. Reiniciar solo el backend. Confirmar vista, trazas e idempotencia. Una segunda etapa puede usar una interrupción del servicio de inferencia con una entrega pendiente, y comprobar que la evaluación se complete una sola vez después de recuperar el motor. El repositorio conserva procedimientos previos de E22 y perfiles de calidad y carga. Repetir en un host Docker donde se pueda acceder a la API del motor. [Guía de pruebas del repositorio](../specs/001-simulacion-clinica/quickstart.md).

Para RR01, guardar la URL de la API, ubicación del log y ruta a la base nueva que consume el servidor. Ejecutar cada perfil con Node 24 y la interfaz de argumentos del repositorio. Conservar cgroup, reloj, modelo, digests y tiempo de inicio para conciliar `SIRCLE_TURNO_CONFIRMADO`. Los perfiles de cien usuarios pueden sobrepasar los recursos de una estación individual. Recoger tasa de rechazo, distribución de colas, pérdidas de acción y memoria durante y después de la prueba. El criterio de capacidad debe referirse a una mezcla y una distribución de llegadas. Abrir cien sesiones de lectura y encolar cien chats en el mismo instante plantean cargas distintas para SQLite, los workers y Ollama.

```sh
node pruebas/capacidad/rr01_20.ts \
  --base "$ruta_base_ficticia" --url "$url_axum_ensayo" \
  --log "$ruta_log_axum" --ollama-url "$url_motor_ensayo" \
  --salida "$carpeta_auditoria/rr01_20.json"
```

Para revisar el plan de memoria, usar una copia exclusivamente de la base de prueba. Los índices empleados en el banco no definen de por sí la capacidad del escritor. Comprobar también el número de operaciones en curso, registros de SQLite con reintento y tiempo en `busy_timeout`. Antes y después de una prueba larga de inferencia registrar `/api/ps`, los datos del cgroup y `MemAvailable`. Conservar en el informe el valor de configuración de caché del runner tal como aparezca en sus logs, además del valor pedido por la aplicación para contexto. Si los estados se retienen con entradas diversas y la memoria privada vuelve al nivel de servicio tras descargar, el resultado favorece una explicación de retención interna y residencia. Si la memoria privada sigue subiendo en cada ciclo después de descargar con los mismos estímulos, continuar el diagnóstico por componente y asignaciones, con prueba de más de una ventana de residencia.


## F. Control aislado del límite de caché

Tras descargar y detener la primera instancia de auditoría se volvió a iniciar Ollama 0.40.5 con el mismo almacenamiento temporal de pesos y los mismos valores de concurrencia. La única variación de interés para el runner fue `LLAMA_ARG_CACHE_RAM=256`. Un request de la carga capturada del turno 1 completó el ID `lr-inicio`, con 193 tokens de entrada y motivo `stop`. El nuevo log anunció un máximo de 256 MiB de caché de prompts, frente a 8.192 MiB en la instancia de referencia. Esto verifica que se puede probar un presupuesto de caché distinto sin cambiar pesos o código de la aplicación en ese contenedor. Una solicitud validó anclaje de configuración y operación básica. Para adoptar un valor conviene repetir los prefijos diversos, alternar contextos y estimar RAM, prefill y TTFT en pares de ejecuciones. La elección posterior debe registrar qué versión del runner reconoce el argumento y preservar la posibilidad de retirarlo. [Opciones de llama-server](https://github.com/ggml-org/llama.cpp/blob/master/tools/server/README.md), [antecedente de configuración del límite](https://github.com/ollama/ollama/issues/18265).

Para reproducir el control, iniciar una segunda instancia temporal como en el anexo B después de detener la anterior, agregando `-e LLAMA_ARG_CACHE_RAM=256` y utilizando un puerto libre. Enviar con `curl -fsS -H 'Content-Type: application/json' --data-binary @solicitud-1.json http://127.0.0.1:<puerto>/api/chat` la carga capturada. Revisar en los logs el valor efectivo de la caché, el tamaño de slot y el contexto. No cambiar al mismo tiempo los valores de contexto, hilos o número de slots si se quiere atribuir cualquier diferencia observada a ese límite.
