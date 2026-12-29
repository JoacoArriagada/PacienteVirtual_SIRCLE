<!--
Sync Impact Report · Informe de impacto de la enmienda
2.2.0 → 2.3.0 (MINOR). El principio VIII incorpora el perfil de 6 GiB.
La ejecución de M02 usa 6 GiB de servicios y 2 GiB de margen. Se actualizan
su plan, sus contratos y sus tareas. Las cifras históricas conservan su perfil.
Sin secciones retiradas ni marcadores pendientes.
Retirar este comentario tras la revisión humana y antes del commit.
-->

# Paciente Virtual SIRCLE Constitution

El **Módulo 02 — Optimización de recursos** (`002-optimizacion-recursos`) parte del
prototipo local del [Módulo 01](../../specs/001-simulacion-clinica/spec.md)
(`001-simulacion-clinica`). Su objetivo es atender a más estudiantes con el hardware disponible,
reducir las esperas y mejorar la pertinencia de las respuestas. Toda decisión posterior debe
preservar la fidelidad clínica, la independencia de los intentos y el trabajo confirmado.

## Core Principles

### I. El recorrido completo de LR guía la arquitectura

El proyecto debe conservar las funciones del Módulo 01. El docente debe poder observar
cómo un estudiante obtiene un hallazgo y lo usa para justificar una hipótesis inicial.
Cada decisión de arquitectura debe indicar qué parte de este recorrido hace posible o protege.

1. El estudiante entra con una identidad ficticia, elige la actividad de LR y responde u omite
   las **cinco preguntas del pre** antes de ver la introducción clínica, la ficha o el chat.
   Al abrir el caso se cierra el pre. Al reanudar se conserva la decisión.
2. Entrevista a LR con preguntas libres o sugerencias editables. Puede consultar ficha, ayuda
   e indicaciones, explorar, medir, registrar hallazgos, pedir exámenes y guardar apuntes y
   borradores. Debe poder fundamentar una hipótesis principal y contrastar al menos una
   alternativa con evidencia propia. El historial distingue relato, medición e interpretación.
   Confirmar la entrega fija una copia del trabajo, incluso si está incompleto.
3. Tras la confirmación, responde u omite las **siete preguntas del post**, incluso si la
   evaluación sigue pendiente. Solo después de esa decisión puede consultar su propia devolución
   publicada por el docente. Ver la devolución cierra la posibilidad de registrar un post comparable.

El pre y el post comparten tres ítems de percepción con igual redacción, orden y escala de 1 a 5.
Cada momento incluye dos ejercicios de razonamiento en formas equivalentes. Se alternan A→B y B→A
entre intentos y se conserva la secuencia al reanudar. El post añade dos ítems de utilidad.
Antes del piloto, Joaquín Arriagada debe comprobar las claves y documentar la equivalencia prevista
de cada par de ejercicios por objetivo y dificultad. Antes de interpretar cambios, debe
contrastar los resultados por forma y orden. Se registran por estudiante, actividad, intento,
momento y versión del instrumento, separados de la nota clínica. La omisión se registra
como dato faltante y permite continuar sin penalización.

**Evidencia de revisión.** Para CU09 / RF11 / PR15, un intento ficticio completa ambos momentos
y reenvía el post, otro omite el pre y completa el post, y un tercero completa el pre, reanuda
y omite el post. El informe debe mostrar dos pre, dos post y un par completo. En el primer
intento, el docente debe poder seguir la hipótesis hasta el turno y la medición citados y
explicar la nota clínica sin recurrir a la encuesta.

### II. Dos aplicaciones independientes, organizadas por funcionalidad

El monorrepositorio debe tener `frontend/` y `backend/` en la raíz. Cada aplicación se instala,
ejecuta y prueba por separado. El frontend usa HTML semántico, CSS y TypeScript. El backend usa
Rust con Axum. Los estudiantes acceden desde el frontend servido por Nginx y se comunican
con el backend mediante una API REST con JSON.

Axum centraliza la gestión de sesiones e intentos, la recuperación de contexto desde SQLite,
el enrutamiento, la admisión y la planificación global. El backend debe validar las entradas,
autorizar cada operación y confirmar sus efectos antes de comunicarlos como definitivos.

Entrevista, valoración, encuestas y devolución agrupan el código de cada funcionalidad en la
aplicación que la atiende. Por ejemplo, colocar el brazalete es un gesto de valoración en el
frontend. Validar la medición y guardar su valor, unidad y momento corresponde a valoración en
el backend. Se extrae una abstracción compartida cuando al menos dos módulos necesitan el mismo
comportamiento y se pueden identificar ambos usos.

**Evidencia de revisión.** Desde cada directorio debe poder comprobarse su instalación, arranque
y pruebas. El frontend debe permitir ensayar el brazalete con respuestas JSON de ejemplo.
La misma operación, enviada directamente a la API con el navegador cerrado, debe producir una
única medición válida aunque se reenvíe la petición.

### III. Fidelidad a la interfaz y control de la información clínica

El HTML de Semana 5 y su carpeta de recursos se conservan íntegros como referencia de
comparación. La interfaz debe reutilizar la tipografía Roboto, la paleta, los iconos, las
expresiones de los pacientes y los instrumentos del repositorio. Debe conservar los gestos,
la navegación por teclado y el foco visible.

El gestor centralizado de sesiones debe autenticar al solicitante y comprobar vigencia de la
sesión, rol, asignación, propietario, caso, versión, fase y estado del intento antes de cada
lectura, escritura, recuperación o reenvío. Un identificador recibido del cliente nunca basta
para conceder acceso. La interfaz debe descartar respuestas tardías tras cerrar o cambiar
de sesión. El navegador solo recibe datos y recursos autorizados en ese momento. El HTML
de demostración, los hechos reservados, las claves, las rúbricas, las trazas privadas y los
borradores docentes quedan fuera de los archivos públicos y de las respuestas al estudiante.

[HTML de Semana 5](../../docs/referencias/html-semana5/Paciente_Virtual.html) ·
[Recursos audiovisuales](../../recursos-audiovisuales/)

**Evidencia de revisión.** A igual resolución, repetir en ambas interfaces el gesto de colocar
el brazalete sobre el brazo ampliado y tomar la presión. Comparar las capturas, los estados,
las etiquetas y la unidad desde la preparación hasta el resultado y su registro en el historial.
Toda diferencia clínica debe remitir a la fuente autorizada, la versión del caso y la
justificación documentada del cambio. Examinar los archivos que descarga el navegador y
las respuestas de red de una sesión estudiantil para verificar el límite de acceso.

### IV. Cuatro trabajadores con memoria aislada y una sola base de datos

El servicio backend debe ejecutar cuatro procesos trabajadores independientes. Cada uno tiene
identidad fija, canal propio y operaciones autorizadas. Los cuatro deben compartir una instancia
local de Ollama con Qwen 3.5 4B (`qwen3.5:4b`). Un agente puede atender a varios estudiantes.
Se prohíbe depender de una instancia del modelo por estudiante o conservar conversaciones
en una memoria global del agente.

El backend selecciona al trabajador según el intento y le entrega únicamente los datos
autorizados para esa operación. Los trabajadores y el modelo carecen de acceso directo a
SQLite. El backend debe cotejar operación, intento, agente, caso, versión, fase y hablante
en la solicitud y en la respuesta. Una discrepancia debe impedir la confirmación
del resultado y su entrega al estudiante.

| Trabajador | Fuente y operación autorizada |
|---|---|
| LR | Responde en primera persona con el relato aprobado de LR para la fase del intento. Los valores de los instrumentos proceden de valoración. |
| Nannu | Recupera solo su escenario y atribuye cada respuesta a Nannu o a su acompañante según el guion. |
| Dan Sparks | Responde con la historia aprobada de Dan. Los informes de exámenes se consultan por la operación que los habilita. |
| Evaluador | Recibe solo una entrega confirmada, su rúbrica y las evidencias de ese intento. Propone observaciones revisables por criterio, con cita del registro que las sustenta. |

SQLite es la única base de datos. Debe conservar los tres escenarios y sus 14 documentos de
origen, con contenido, rol, ruta y huella de cada fuente. Cada versión clínica enlaza sus
fuentes y su estado de aprobación. SQLite guarda también sesiones, intentos, operaciones,
turnos, mediciones, órdenes, apuntes, hipótesis, encuestas, entregas, evaluaciones y
devoluciones. La memoria debe reconstruirse en cada llamada exclusivamente por **estudiante,
intento y agente**, con la versión clínica fijada al abrir el caso, la fase y la voz vigentes.

El Evaluador debe usar la entrega inmutable y verificar la versión y huella de la rúbrica
aprobada de pregrado avanzado, con las ponderaciones fijadas al abrir el intento. Se excluyen
las encuestas. Cada juicio sobre entrevista, valoración, decisiones, evidencias o hipótesis
debe identificar la actuación, citar su respaldo, explicar la expectativa y proponer una mejora.
Debe distinguir error, omisión e incidencia técnica. Si falta un registro técnico, corresponde
revisión docente sin descuento automático. Solo el docente asignado puede rectificar con motivo
registrado y decidir si publica una devolución y qué versión publica.

**Evidencia de revisión.** Alternar dos estudiantes que entrevistan a LR, intercalar turnos de
Nannu y Dan y reiniciar un trabajador. Cada estudiante debe recuperar únicamente su historia,
con el hablante correcto y una sola copia del turno reintentado. Enviar al evaluador una entrega
que diga «mediría la presión» sin un evento de medición. Debe señalar la falta de registro.
La revisión debe mostrar el criterio, la evidencia disponible, la corrección docente y la
versión que finalmente pudo leer el autor de la entrega.

### V. Arranque local sin credenciales y recuperación del intento

Desde un clon limpio, `docker compose up --build` debe preparar la demostración con imágenes y
modelo de acceso público, sin `docker login`, cuentas del profesor, contraseñas, tokens ni
archivos `.env` con secretos. Debe haber tres servicios permanentes, `frontend`, `backend` e
`inferencia`. Un cuarto servicio temporal, `sqlite-init`, prepara la base, importa las fuentes
de los tres escenarios y termina. El backend comprueba que esa preparación concluyó con éxito.
Solo la interfaz publica un puerto en `localhost`. La API y Ollama se comunican por la red
interna de Compose. La base y los pesos se conservan en volúmenes persistentes.

Si faltan los pesos, inferencia debe descargarlos del registro oficial de Ollama, verificar la
huella del modelo y completar una prueba de carga antes de anunciar que está disponible.
El backend debe verificar la identidad del modelo antes y después de cada inferencia.
Ante un fallo, el arranque debe limitar los reintentos y mostrar el servicio, el motivo y cómo
reintentarlo. Mientras se recupera el motor, el estudiante debe poder retomar el mismo intento,
consultar datos, usar la ruta rápida, registrar mediciones, responder u omitir encuestas y
confirmar su entrega. Se suspende el despacho de inferencias y la evaluación queda pendiente.
Al restablecerse el servicio debe recuperarse una sola evaluación por entrega.

**Evidencia de revisión.** Identificar el equipo local y su configuración. Arrancar con
volúmenes vacíos y comprobar los tres casos, la salida correcta de `sqlite-init`, la respuesta
del modelo y el único puerto publicado. Repetir el arranque con un intento guardado. Provocar
un fallo de carga y comprobar el mensaje de recuperación, el fin de los reintentos y la
reanudación del mismo intento sin duplicar casos, respuestas ni entregas.

### VI. Alcance, reproducibilidad y capacidad demostrada

La simulación y la inferencia deben funcionar en el equipo local. Se mantienen fuera del
alcance el acceso institucional real a SIRCLE, los frameworks de frontend, una segunda base
de datos, los modelos adicionales y los servicios en la nube. Cualquier ampliación debe
justificar el problema observado, la alternativa más simple y la evidencia que la sustenta.

Cada declaración de capacidad debe indicar equipo, revisión del código, imágenes, motor,
huella y cuantización del modelo, configuración efectiva, mezcla de operaciones, frecuencia,
duración, tamaño de muestra y réplicas. Debe distinguir sesiones conectadas, estudiantes
activos, solicitudes en espera e inferencias efectivas. Antes de medir, Joaquín debe documentar
los umbrales aplicables a cada perfil conforme a los objetivos de esta constitución. Solo puede
anunciar un cupo si las réplicas en el equipo de destino acreditan su cumplimiento. El avance
del desarrollo puede continuar con resultados exploratorios identificados como tales. La
validación funcional de un perfil configurable acredita solo su lógica y su configuración.

**Evidencia de revisión.** Informar por separado la carga exploratoria de 20 usuarios, las
100 sesiones abiertas con lectura, medición, chat y entrega, y las 100 preguntas simultáneas.
Estas últimas dos siguen siendo metas de ensayo. Las lecturas sin inferencia y las pruebas
del backend con un doble HTTP de Ollama solo acreditan las operaciones que ejercitaron.

### VII. Contexto relevante y acotado (P01)

El límite de tres intercambios excluyó antecedentes aún guardados. En una prueba sintética
con ese mismo límite, el motor recortó la entrada de 2.911 a 1.026 tokens. Al despachar,
el gestor de contexto debe consultar en SQLite los registros confirmados del intento.
Debe priorizar identidad y voz, versión y fase, pregunta actual, referentes explícitos,
hechos pertinentes y antecedentes necesarios.
Solo debe añadir intercambios recientes que aporten información, sin duplicar hechos ni
reenviar la historia completa. Un resumen debe indicar procedencia y conservar accesibles
los registros originales de hechos críticos, negaciones y cronología.

Cada clase de trabajo debe tener un presupuesto de tokens calibrado con el modelo y su
ventana efectiva. Deben caber instrucciones, plantilla, pregunta, candidatos, memoria y
reserva de salida. Si falta espacio para información necesaria, se debe pedir reformulación
o declarar el límite. Está prohibido truncar en silencio o emitir un juicio con evidencia
incompleta. Si se divide una evaluación, se deben reconciliar los criterios y citas en un
único resultado de la entrega.

**Evidencia de revisión.** Recuperar un antecedente relevante fuera de los últimos tres turnos
en diálogos de 30 a 50 turnos. Comprobar las entradas límite de entrevista y evaluación
contrastando tokens previstos, efectivos y evidencia conservada.

### VIII. Presupuesto de memoria y protección del anfitrión (P02)

Docker Compose debe permitir configurar el presupuesto conjunto de los servicios, incluidos
perfiles de **6, 8, 10, 12, 16, 18 o 20 GiB**, con límites por contenedor que respeten el total.
Para la ejecución del Módulo 02 se usan como máximo 6 GiB para los servicios
y se reservan 2 GiB para el anfitrión. El mínimo de RAM disponible para iniciar el perfil es de 8 GiB en total: 6 GiB de servicios y 2 GiB de margen.
Cada perfil seleccionado para uso real debe verificarse en el entorno efectivo y dejar margen
para el sistema operativo, Docker, el navegador y otras cargas del anfitrión. Debe descartarse
un perfil que exceda la memoria disponible con ese margen.

El modelo residente, sus estados de inferencia y la caché de prefijos explicaron parte del
consumo observado. La auditoría dejó sin determinar la causa exacta del pico de la reunión
y no demostró una fuga general. Se deben acotar residencia, cachés, colas y trabajo activo.
Queda prohibido borrar historial para liberar RAM o extrapolar linealmente el número de
estudiantes a partir de la memoria.

**Evidencia de revisión.** Separar memoria anónima, páginas de archivo, pesos, caché de
prefijos y estados activos en carga, reposo y descarga. Registrar límites efectivos y picos
simultáneos por servicio y del conjunto. Fijar umbrales de presión de memoria, temperatura
y energía por equipo. Al alcanzarlos se debe frenar la admisión o el despacho, informar
la causa y preservar los registros confirmados.

### IX. Persistencia, integridad y recuperación de operaciones (P03)

SQLite debe mantener el estado del intento independientemente de la sesión, la pestaña,
el trabajador y la residencia del modelo. En la auditoría, el historial sobrevivió a
reinicios. Dos escrituras concurrentes sobre la misma revisión generaron dos llamadas
al motor simulado y un solo turno confirmado. El backend debe ordenar las escrituras por
intento antes del cálculo y conservar ese orden hasta resolver cada operación. Solo puede
haber **un turno activo por intento**.

- Cada escritura del intento debe conservar propietario, ámbito, clave de idempotencia y
  huella del contenido. La interfaz debe reconciliar los pendientes al reconectar.
  Con la misma clave y contenido se informa el estado pendiente (202) o se recupera el acuse
  confirmado (200) sin repetir el cálculo. Cambiar el contenido bajo la misma clave produce
  conflicto (409). Repetir deliberadamente una pregunta con otra clave es una operación
  nueva que, si se confirma, debe quedar en el historial aunque use la ruta rápida.
- Las transacciones deben ser breves y cerrarse antes de esperar una cola o inferencia.
  Antes de confirmar, el backend debe revalidar pertenencia, autorización, revisión y reserva.
  Debe guardar turno, traza y acuse de forma atómica y descartar todo resultado obsoleto.
  La entrega y su trabajo de evaluación pendiente deben confirmarse en una misma transacción.
- Toda reserva debe tener vigencia y una salida verificable ante rechazo, vencimiento,
  desconexión o reinicio. El servidor debe recuperar, reconciliar o liberar la operación
  e indicar cómo retomarla sin duplicarla. Los respaldos deben permitir restaurar intentos,
  versiones y evidencias con integridad referencial.

**Evidencia de revisión.** Reconciliar los acuses con SQLite tras doble envío, dos pestañas,
cierre antes de recibir respuesta, caída del motor, reinicio y restauración. Debe haber cero
confirmaciones perdidas y cero efectos duplicados.

### X. Fidelidad clínica y pertinencia de la respuesta (P04)

El mismo criterio de pertinencia rige para los tres pacientes y ambas rutas. Cada afirmación
clínica debe enlazar con un hecho aprobado y su pasaje o con un registro autorizado del
intento. Se prohíbe inventar antecedentes, cifras, acciones o evolución. El tiempo del caso
depende de la fase y los eventos documentados. Reabrir el navegador no cambia esa cronología.

En entrevista, Qwen debe seleccionar entre candidatos autorizados o abstenerse. El backend
debe validar intención, referente, negación, temporalidad, voz y vigencia antes de mostrar
texto aprobado. Una alusión puede ser pertinente sin repetir las palabras del turno anterior.
El referente debe enlazar con el turno y hecho confirmados. Si hay varios posibles, se pide
aclaración. Se debe distinguir el desconocimiento documentado del paciente, la ausencia de
datos en el guion y la indisponibilidad técnica. La falta de datos nunca implica una
negativa clínica.

**Evidencia de revisión.** Comprobar «¿Y eso?» con y sin referente, una pregunta fuera del
guion, voces alternadas de Nannu y cronologías de LR y Dan. Preguntar por una medición no
la ejecuta. Un valor solo puede proceder del registro correspondiente y comunicarse por
una voz autorizada para conocerlo.

### XI. Eficiencia computacional y enrutamiento por intención (P05)

El enrutador debe resolver la operación después de autorizarla y comprobar si ya existe.
Las lecturas, mediciones, reenvíos confirmados y demás operaciones deterministas deben
evitar llamadas a Qwen. La coincidencia literal del prototipo evitó inferencias, pero
dejaba fuera variantes de una misma intención.

- **Ruta rápida determinista.** Debe reconocer formulaciones libres equivalentes mediante
  reglas revisadas, sin exigir una sugerencia ni coincidencia textual exacta. La meta es
  un catálogo ampliable de **50–100 intenciones frecuentes** con respuestas naturales
  respaldadas por los casos. «¿Cómo se siente?», «¿Cómo está?» y «¿Cómo se encuentra hoy?»
  pueden compartir intención si el estado autorizado permite una respuesta inequívoca.
  Se debe validar, registrar y responder sin pasar por colas de inferencia.
- **Ruta de inferencia.** Las preguntas complejas, específicas, temporales o dependientes
  del historial que requieran interpretación deben pasar por admisión. «¿Está peor que ayer?»
  exige una comparación sustentada. Una semejanza superficial nunca autoriza una respuesta
  rápida. Si falta un referente indispensable, se solicita aclaración.
- **Reutilización.** Toda caché de aplicación debe respetar caso, versión, fase, voz,
  intención y visibilidad. Para datos variables debe aislar por intento y revisión,
  invalidar entradas obsoletas y comprobar la fuente vigente antes de responder.

**Evidencia de revisión.** Medir cobertura, falsos positivos, derivaciones a IA e inferencias
evitadas con paráfrasis, negaciones y preguntas compuestas ajenas al ajuste de reglas.
El ahorro solo se acepta si conserva precisión, naturalidad y coherencia clínica.

### XII. Concurrencia limitada y planificación global

En la ruta de IA, la cola de admisión debe comprobar disponibilidad, capacidad, coste
estimado, orden del intento y plazo desde la llegada. Distribuye las entrevistas entre colas
lógicas independientes de LR, Nannu y Dan Sparks. Solo se encolan la entrada y las referencias
necesarias. Si se agota el cupo o el plazo resulta inviable, se debe comunicar saturación
y un reintento seguro, sin dejar reservas bloqueadas.

1. El backend asigna una secuencia creciente de llegada. La política inicial es **FIFO**
   (*First In, First Out*) entre entrevistas elegibles. El planificador global compara
   las primeras solicitudes elegibles de las tres colas y elige la de menor secuencia
   sin alterar el orden del intento.
2. El perfil inicial admite **una inferencia activa global** y **hasta dos entrevistas
   pendientes en total**. El planificador debe comprobar la disponibilidad del trabajador
   y adquirir el permiso común antes de revalidar el intento, armar el contexto definitivo
   y despachar. Solo se libera el permiso cuando consta el fin o la cancelación efectiva
   del trabajo. Cerrar la conexión del cliente no acredita esa cancelación.
3. El Evaluador tiene su propia cola FIFO persistente en SQLite y comparte el permiso
   global. Debe despacharse en ventanas de menor carga, con prioridad creciente por
   antigüedad y una espera máxima definida. Cada ejecución requiere una reserva vigente.
   Los fallos transitorios admiten reintentos espaciados y limitados. Ante un fallo
   permanente o al agotar los reintentos, se debe habilitar la recuperación manual
   trazable. La entrega debe seguir disponible.

**Evidencia de revisión.** Verificar orden de despacho, ocupación global, espera máxima por
intento y avance de ambas clases con entrevistas y entregas intercaladas. Ninguna solicitud
puede quedar pendiente indefinidamente. Cambiar los cupos exige demostrar capacidad efectiva
y estabilidad en el equipo de destino.

### XIII. Aprendizaje supervisado y versionado (P06)

Guardar conversaciones, recuperar memoria y rectificar una evaluación no actualizan los
pesos de Qwen. Se prohíbe incorporar automáticamente conversaciones, errores estudiantiles
o correcciones de una entrega a respuestas de otros intentos o al entrenamiento.

Joaquín debe revisar cada mejora reutilizable, identificar si el fallo proviene de la
cobertura, la selección, el referente o la validación y justificar la corrección con
fuentes autorizadas y resultados reproducibles. Debe registrar qué ejemplos acepta o
descarta y por qué. Se deben versionar el catálogo, las reglas, las instrucciones y los
ejemplos aceptados, preservar las versiones previas y permitir la reversión.
Un eventual ajuste de pesos exige datos
autorizados, revisión de privacidad, artefactos identificables y validación independiente.

**Evidencia de revisión.** Separar desarrollo, validación y prueba por familias lingüísticas.
Antes de activar una versión, demostrar su efecto sobre ejemplos inéditos, repetir las
regresiones clínicas y comprobar que los intentos previos conservan su fundamento.

### XIV. Observabilidad y trazabilidad

Cada operación debe poder rastrearse desde la recepción hasta la respuesta y la confirmación
en SQLite. Las trazas restringidas deben vincular intento, operación, ejecución, agente,
voz, revisión, ruta, versiones, origen del hecho o evidencia y motivo de aceptación o
rechazo. El identificador de correlación nunca otorga permisos. La telemetría ordinaria debe
excluir secretos, credenciales, datos personales innecesarios y textos completos del alumno.

**Evidencia de revisión.** Informar por ruta, agente y clase los siguientes indicadores.

- p50 y p95 de espera y respuesta de extremo a extremo. Distinguir recepción, reserva,
  admisión, cola, despacho, comunicación entre procesos, inventario, carga, procesamiento
  de entrada, generación, validación y confirmación. Registrar bloqueos de escritura.
- Tokens de entrada y salida, contexto efectivo, recortes, inferencias reales, ocupación y
  antigüedad de colas, CPU, RAM/VRAM, presión, intercambio, eventos de falta de memoria,
  temperatura y alimentación.
- Solicitudes ofrecidas, admitidas, rechazadas, reintentadas y completadas, errores,
  recuperación y turnos útiles por minuto. Solo cuentan como útiles los turnos pertinentes,
  persistidos y asignados al intento correcto. Informar cuántos cumplieron el plazo.

## Principios de Ingeniería de Software

Estas doce reglas se aplican transversalmente a los principios I–XIV. Cada cambio debe poder
justificarse por un requisito vigente y verificarse sin debilitar las garantías del intento.

- **KISS.** Se debe elegir el cambio más sencillo que satisfaga el requisito y sus criterios
  de aceptación. Toda complejidad adicional debe resolver una limitación identificada.
- **SOLID.** Se deben separar responsabilidades y aislar dependencias cuando su combinación
  dificulte un cambio concreto o una prueba independiente. Cada interfaz o capa nueva debe
  resolver esa dificultad sin introducir abstracciones artificiales.
- **DRY.** Las reglas que deban mantenerse y evolucionar juntas deben tener una definición
  común. Por ejemplo, ambas rutas de entrevista deben aplicar la misma regla de visibilidad
  clínica. Para extraer una abstracción compartida rige el criterio de dos usos del principio II.
- **YAGNI.** Se deben diferir las funciones, capas y abstracciones que ningún requisito vigente
  necesite. Una previsión de crecimiento por sí sola no justifica otro servicio.
- **SoC (separación de responsabilidades).** Cada función debe distinguir presentación,
  reglas del dominio y acceso a datos. La interfaz recoge la acción del estudiante y el
  backend decide si está permitida, determina su efecto clínico y lo persiste.
- **Alta cohesión y bajo acoplamiento.** Cada componente debe reunir las reglas de su función
  y depender solo del contrato necesario para colaborar con otros. Cambiar el orden de
  despacho debe ser posible sin modificar los guiones clínicos ni los trabajadores.
- **SSOT (fuente única de verdad).** SQLite es la fuente autoritativa de las versiones
  clínicas, los permisos y el estado confirmado de cada intento. Las vistas, cachés y
  memorias de trabajo deben poder reconstruirse o descartarse sin perder ese estado.
- **Fail Fast.** Antes de reservar capacidad o construir contexto, el backend debe rechazar
  entradas inválidas y accesos indebidos, detectar revisiones obsoletas y resolver reenvíos
  conforme al principio IX. Ninguno de estos casos debe provocar una nueva inferencia.
- **Defense in Depth.** La API debe autorizar la operación, el gestor de contexto debe limitar
  los datos entregados al agente y el backend debe verificar la respuesta antes de confirmar
  y antes de exponer información. Ningún control puede depender solo de la interfaz.
- **Graceful Degradation.** Ante un fallo parcial deben continuar las funciones que conserven
  sus garantías. Si falla Ollama, rige la continuidad del principio V. Si no se puede comprobar
  un permiso o confirmar una escritura, se debe impedir el acceso o informar que la operación
  sigue sin confirmar, según corresponda.
- **Testability.** Las decisiones de autorización, enrutamiento, selección de contexto y
  despacho deben poder probarse por separado con entradas versionadas y resultados esperados
  reproducibles. Las pruebas con dobles deben distinguirse de las que ejercitan el motor real.
- **Evidence-Based Engineering.** Toda optimización debe identificar el problema, la línea
  base, la métrica y el criterio de aceptación. Se debe demostrar el efecto en condiciones
  comparables y comprobar que se conservan la calidad clínica, el aislamiento y la integridad.

## Arquitectura objetivo y restricciones arquitectónicas

El diagrama recoge la arquitectura objetivo del Módulo 02 según el informe consolidado de
Semana 17 (§§7.2–7.3 y 8). Las flechas continuas representan solicitudes, datos y resultados.
Las flechas discontinuas indican controles obligatorios. Las líneas sin flecha indican el
soporte físico. Cada despacho selecciona un único trabajador. Para invocar a Ollama necesita
el permiso vigente del planificador y el contexto construido tras revalidar el intento.

```mermaid
flowchart TB
    U["Estudiantes"] <-->|HTTP local| F["Frontend · TypeScript y Nginx"]
    F <-->|REST / JSON| API

    subgraph B["Backend · Rust / Axum"]
        API["API"] --> SM["Gestor de sesiones e intentos"]
        SM <-->|Permisos y revisión| DB[("SQLite")]
        SM -->|Operación autorizada| R{"Enrutador de peticiones"}

        R -->|Intención inequívoca| FAST["Ruta rápida determinista"]
        FAST <-->|Hechos vigentes| DB
        FAST --> V["Validación de resultado y revisión"]

        R -->|Entrevista con IA| A["Control de admisión"]
        A --> QL["FIFO · LR"]
        A --> QN["FIFO · Nannu"]
        A --> QD["FIFO · Dan Sparks"]
        R -->|Entrega| T["Fijar entrega y crear trabajo en una transacción"]
        T --> DB
        T -->|Acuse confirmado| API
        T --> QE["FIFO persistente · Evaluador en SQLite"]

        QL --> S["Planificador global de inferencias"]
        QN --> S
        QD --> S
        QE --> S
        S -->|Trabajo con permiso global| RV["Revalidar intento y reserva"]
        SM -.->|Autorización vigente| RV
        RV -->|Solo si sigue autorizado| C["Gestor de contexto definitivo"]
        C <-->|Evidencia autorizada| DB

        C --> L["Agente LR"]
        C --> N["Agente Nannu"]
        C --> D["Agente Dan Sparks"]
        C --> E["Agente Evaluador"]
        S -.->|Permiso obligatorio| L
        S -.->|Permiso obligatorio| N
        S -.->|Permiso obligatorio| D
        S -.->|Permiso obligatorio| E
        L --> V
        N --> V
        D --> V
        E --> V
        V --> P["Confirmación idempotente"]
        P -->|Persistir| DB
        P -->|Respuesta tras confirmar| API
    end

    L <--> O["Ollama · Qwen 3.5 4B compartido"]
    N <--> O
    D <--> O
    E <--> O
    H["Hardware local · CPU, RAM y disco · Límites de Docker Compose"]
    H --- F
    H --- B
    H --- O
```

**Despliegue local.** Docker Compose debe limitar el consumo conjunto y por contenedor
según el principio VIII. Solo `frontend` publica un puerto en `localhost`. Nginx sirve la
interfaz y comunica las peticiones con la API interna de `backend`. El servicio `inferencia`
aloja el único motor compartido. El inicializador temporal `sqlite-init` termina antes de
que el backend acepte solicitudes. SQLite funciona como base embebida en volumen persistente.

Los gestores, el enrutador, las colas, el planificador y la validación son responsabilidades
internas del backend. Deben funcionar dentro de los límites de los principios IV y V, sin
añadir servicios, procesos ni contenedores para cada componente, cola o estudiante. Los
cuatro trabajadores conservan sus procesos independientes y canales propios.

**Entrada y elección de ruta.** El estudiante interactúa con la API Rust/Axum mediante el
frontend. El gestor de sesiones debe autorizar cada operación y coordinar el acceso a SQLite
y al contexto del intento según el principio III. Tras resolver posibles reenvíos, el
enrutador distingue operaciones deterministas, entrevistas con IA y entregas para evaluación.
Las lecturas autorizadas se devuelven sin crear turnos. En la ruta determinista, el backend
debe validar y persistir cada turno antes de responder, sin encolarlo ni consumir inferencias.

**Admisión y entrega.** La admisión debe comprobar el plazo de cada petición y aplicar un
cupo común a las tres colas de entrevista. El perfil inicial permite hasta dos entrevistas
pendientes en total. Ante saturación debe indicar cómo reintentar sin duplicar la operación.
Al confirmar una entrega, el backend debe guardar la copia inmutable y un único trabajo
del Evaluador en la misma transacción de SQLite. El acuse permite continuar al post sin
esperar la inferencia.

**Planificación global.** El planificador administra las prioridades, la capacidad y la
concurrencia de inferencia. Aplica FIFO entre entrevistas elegibles de las colas lógicas
de LR, Nannu y Dan Sparks. La cola FIFO del Evaluador persiste en SQLite y gana prioridad
por antigüedad según el principio XII. Ambas clases comparten el límite inicial de una
inferencia activa. Solo el planificador puede otorgar el permiso para el trabajo seleccionado.

**Despacho y contexto.** Una vez obtenido el permiso, el gestor de sesiones debe revalidar
la autorización, el intento y la reserva. Solo entonces el gestor de contexto puede construir
el contexto definitivo con la evidencia vigente de SQLite, dentro del presupuesto de tokens.
Si la revalidación falla, el backend debe detener el despacho. Ninguna transacción debe
quedar abierta durante la espera o la inferencia.

**Acceso a Ollama.** Ningún agente, incluido el Evaluador, puede invocar a Ollama sin un
permiso vigente del planificador global para esa ejecución. El trabajador seleccionado debe
comprobarlo antes de cada llamada y puede intercambiar datos directamente con Ollama sin
añadir un proxy, microservicio ni contenedor. El planificador solo libera el permiso cuando
consta la finalización o la cancelación efectiva del trabajo.

**Resultado y visibilidad.** El trabajador debe devolver el resultado del motor al backend
por su canal. El backend debe cotejar la identidad de la operación, la pertinencia clínica,
la evidencia y la revisión vigente. Para cada turno debe confirmar en SQLite el resultado,
la traza y el acuse de forma atómica antes de responder. El borrador del Evaluador queda
restringido al docente asignado. El estudiante solo puede consultar la versión publicada
cuando cumpla las condiciones del principio I.

## Decisiones clínicas y versiones de caso

Si el HTML y el caso original difieren, Joaquín debe registrar ambas fuentes, sus valores,
la fase y el fundamento de la decisión en el caso autorizado. Si las fuentes no permiten
resolver una discrepancia, el dato queda fuera de las respuestas y de la puntuación
hasta aclararlo. El desarrollo de las funciones independientes puede continuar. La
[especificación del Módulo 01](../../specs/001-simulacion-clinica/spec.md) fijó para LR
la valoración inicial previa a intervenciones con **148/85 mmHg y pulso de
102/min**. Los **128/78 mmHg y 112/min** pertenecen a la referencia visual. Solo una orden
confirmada habilita el informe textual del ECG inicial. Reenviarla recupera la misma orden.

Joaquín debe contrastar la ficha española, los hechos, instrumentos, informe, rúbrica,
ponderaciones y claves educativas con sus fuentes y registrar los resultados de las pruebas
de consistencia. Ficha, instrumentos y rúbrica deben coincidir en la versión fijada al inicio.
Toda corrección crea una nueva versión y conserva el fundamento de los intentos en curso
y entregas previas.

La habilitación de una actividad académica formal conserva los controles de aprobación
de contenidos y rúbricas del rol docente en la plataforma. El desarrollo, las pruebas y
las demostraciones técnicas pueden utilizar versiones de ensayo identificadas y datos
ficticios sin habilitar esa actividad ni atribuirles una aprobación clínica.

[Diseño del Módulo 01](../../docs/modulo-01/diseno.md)

## Recursos y evidencia del Módulo 02

La referencia principal es `4 - Informe consolidado y propuesta arquitectonica.md`, versión
1.0 del 2026-12-16, en el expediente de Semana 17, «4 - Informe consolidado con figuras y
evidencias». Sus secciones 3–6 documentan los hallazgos y las secciones 7–10 fundamentan la
arquitectura objetivo. Los resultados siguientes corresponden al prototipo medido. La
arquitectura completa del Módulo 02 queda por validar.

**Perfil de referencia.** La campaña principal de rendimiento usó la revisión `ee733de7`,
un Intel Core i5-12500H, unos 15,29 GiB visibles para Docker, Ollama 0.40.5 y Qwen 3.5 4B
Q4_K_M en CPU. El presupuesto conjunto de **8 GiB** sin intercambio de contenedores se
distribuyó en 7.168 MiB para inferencia, 512 para backend y 256 para cada uno de los
servicios frontend e inicializador. El anfitrión queda fuera de esa suma.

El perfil inicial de validación usa un modelo residente, caché de prefijos de 256 MiB,
residencia de diez minutos y cola interna de Ollama de cuatro solicitudes. Esta cola no amplía la
admisión del backend. La entrevista solicita 2.048 tokens de contexto y hasta 72 de salida.
La evaluación solicita 4.096 y hasta 1.400. Se debe verificar la configuración efectiva. Solicitar
uno, dos o cuatro cupos de motor produjo una sola secuencia activa en la versión probada.

| Escenario observado con 8 GiB | Resultado y alcance |
|---|---|
| Un estudiante activo | Menor carga funcional observada por paciente. |
| Resistencia individual con pausas | 137/137 turnos en 60 minutos rotando pacientes, p95 de 16,250 s. |
| Dos activos durante 15 minutos | LR y Dan, pausas de 35 y 50 s. 29/29 turnos, p95 de 30,526 s incluida la espera. |
| Ráfagas breves de tres sin evaluación | Mayor escalón repetido dentro de 40 s. Peor p95 por actor de 39,792 s y mixto de 39,420 s con caché de 256 MiB. |
| Ráfagas de cinco | Se confirmaron todos los turnos. El p95 llegó a 66,260 s por actor y 65,250 s en mezcla. |
| Entrevistas con evaluación | p95 de entrevista de 132,708 s. La consulta docente detectó el borrador persistido a los 155,776 s de la entrega. |
| 100 sesiones de lectura autenticada | 200/200 lecturas en dos ráfagas, p95 de 438 y 384 ms, sin inferencias. |

Con la caché predeterminada, el servicio de inferencia superó el 95 % de su cuota y
se activó una parada preventiva. La mezcla con caché de 256 MiB completó 22/22 turnos.
La hora de resistencia usó batería, cuatro hilos y pausas. Otras corridas se interrumpieron
por energía o temperatura. Estas condiciones deben acompañar cualquier uso de las cifras.

**Criterios provisionales.** Para comparar con esa línea base se usarán p95 de entrevista
≤ 40 s incluida la espera, ≤ 240 s desde entrega hasta resultado persistido visible al
docente, al menos 95 % de confirmaciones y al menos 95 % de selecciones esperadas en los
controles etiquetados. El aislamiento, la ausencia de duplicados y la conservación de toda
confirmación son obligatorios. La revisión académica de la calidad pedagógica corresponde
a la demostración y entrega final del módulo.

Cuatro estudiantes carecen de una medición equivalente. Tres en ráfaga no acreditan carga
sostenida. La distribución de cinco estudiantes entre LR, Dan y Nannu (2–2–1) es una meta
de validación. El máximo absoluto sigue indeterminado. Para ampliar el cupo se debe contrastar
la demanda de inferencias por minuto y clase con la capacidad útil sostenible, dejando margen
para variaciones, sin sumar máximos por agente.

**Trazabilidad documental.** En el mismo expediente, el análisis de reunión del 2026-12-04
(`fuentes/analisis-reunion-avances-paciente-virtual.md`, §8) recoge los antecedentes.
Los problemas P01–P06 corresponden a `fuentes/1 - Investigación y Auditoria.md`, §§7–12.
Los contratos del Módulo 01 usan P01, P02 y P03 para LR, Nannu y Dan Sparks, respectivamente.

- `fuentes/2 - Investigacion capacidad máxima agentes(1).md`, §§11–14, y
  `fuentes/2 - evidencias capacidad agentes.zip` documentan el backend con motor simulado
  (`resultados/tablas.txt`, figura 06).
- `fuentes/3 - Rendimiento.md`, E01–E10, y `fuentes/3 - evidencias rendimiento.zip`
  documentan la campaña real. Las figuras 01–05 resumen los resultados. Para los dos
  estudiantes rige la medición desde la llegada de `bruto/dos-activos/dos-activos.jsonl`.
- El diagrama 07 de `figuras/` se interpreta con la corrección del consolidado, §7.2.
  La ruta determinista termina en el backend y el planificador controla el despacho
  antes de construir el contexto de inferencia.

## Revisión en Spec Kit

Joaquín decide el paso entre etapas de Spec Kit según los criterios verificables de cada
etapa. Debe registrar el resultado esperado, la evidencia obtenida, las desviaciones y la
decisión de avanzar o corregir. Para los cambios ejecutables, la evidencia debe identificar
la versión, el entorno, los pasos de reproducción, las pruebas y las métricas pertinentes.
Un criterio incumplido debe quedar abierto hasta que la evidencia demuestre su cumplimiento.

Cada historia debe enlazar su caso de uso, los principios aplicables y un resultado observable.
Cada plan debe identificar el responsable de cada regla, la evidencia exigida y cómo revertir
el cambio sin perder datos. Toda revisión de cambios debe verificar el cumplimiento de esta
constitución y conservar la trazabilidad de las ocho responsabilidades por agente del
[contrato del Módulo 01](../../specs/001-simulacion-clinica/contracts/agentes.md).

La entrega funcional del Módulo 02 puede cerrarse desde un clon limpio mediante pruebas
reproducibles de recorrido, fidelidad clínica, aislamiento, integridad, restauración, colas,
degradación protegida y configuración de perfiles. Las pruebas controladas acreditan sus
propios resultados. Los perfiles por encima de 6 GiB quedan como opciones de configuración fuera del
cierre funcional y de la campaña de este módulo.

La aceptación técnica con motor real es un hito distinto. Debe cubrir el recorrido de LR, la
paridad visual y por teclado, pre/post, calibración, aislamiento, arranque y recuperación. La revisión, rectificación y
publicación de devoluciones se verifican con una cuenta docente de ensayo. Se debe comprobar
tanto la resolución sin inferencia como una pregunta contextual que requiera Qwen real.
La revisión de aislamiento debe buscar marcadores ajenos en entradas al modelo, respuestas,
trazas y registros de SQLite, incluso con cambios de voz, reconexión y reinicio.

Las comparaciones deben usar datos ficticios, bases aisladas, casos y respuestas esperadas
versionados, perfiles reproducibles y condiciones comparables. Separar arranque en frío,
modelo residente, ráfagas, llegadas programadas y uso con pausas. La aceptación técnica con motor real
requiere instalación desde un clon limpio, restauración verificada y evidencia de estabilidad
de memoria, colas y calidad bajo la carga declarada en el entorno identificado.

[Guía de aceptación](../../specs/001-simulacion-clinica/quickstart.md) ·
[Instrumento pre/post](../../docs/modulo-01/instrumento-pre-post.md)

## Governance

**Responsabilidad técnica.** Joaquín Arriagada es responsable de la planificación, el
desarrollo, la arquitectura, la implementación, la optimización y la validación técnica
del proyecto. Las investigaciones realizadas y las decisiones adoptadas responden a los
objetivos previamente conversados con el profesor Andrés Santos. Dentro de esta constitución,
Joaquín tiene autonomía para adoptar decisiones técnicas, arquitectónicas y metodológicas.
Debe documentar el problema, la decisión, sus fundamentos, la evidencia y sus límites.

**Supervisión académica.** El profesor Andrés Santos orienta el proyecto y aporta
retroalimentación periódica. Joaquín puede presentar avances, decisiones, resultados y
dificultades en las reuniones. La celebración de una reunión, la respuesta del supervisor
y su aprobación no son requisitos para iniciar, continuar o cerrar una etapa técnica.
La revisión general del profesor se reserva para la demostración y entrega final del
módulo, con el recorrido funcional, los resultados, las limitaciones y las evidencias.

**Permisos de la plataforma.** La autonomía de desarrollo no concede permisos sobre los
intentos de estudiantes. Se conservan la autorización por rol y asignación, la revisión
de incidencias y la facultad exclusiva del docente asignado de rectificar y publicar
devoluciones. Estos controles se aplican a las actividades y entregas correspondientes.

**Precedencia y enmiendas.** Esta constitución prevalece sobre especificaciones, planes,
guías y decisiones de implementación. Las exigencias anteriores de aprobación del supervisor
para avanzar o ratificar resultados técnicos quedan sustituidas por los criterios de
evidencia de esta versión. Toda excepción que modifique sus reglas requiere una enmienda
documentada.

1. Quien propone un cambio identifica el principio afectado, el problema observado, la
   alternativa más simple y la prueba que permitiría decidir. Registra el efecto sobre los
   intentos en curso y las entregas anteriores cuando corresponda.
2. Joaquín Arriagada revisa la evidencia, verifica el cumplimiento de las garantías clínicas
   y de seguridad, decide sobre la enmienda y registra su autoría, motivo y fecha.
3. Al aprobar una enmienda, se actualizan esta constitución y su historial en el repositorio y
   se identifican las especificaciones o planes afectados. La versión mayor cambia al retirar
   o redefinir una regla de forma incompatible, la menor al añadir o ampliar una regla y el
   parche al aclarar la redacción sin modificar su alcance.

**Versión** 2.3.0 · **Ratificación inicial** 2026-11-25 · **Última enmienda** 2026-12-24
