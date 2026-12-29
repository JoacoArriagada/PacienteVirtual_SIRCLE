# Auditoría de integración del Módulo 02

La línea de partida en `feature/prototipo` fue `e98fb86d` con 70 de 129 tareas funcionales marcadas. T068 y T069 se cerraron en `e407cf020b10f6cd279f291a89b3edb0eb6bdae1`. Las 57 filas funcionales abiertas figuran abajo. Las casillas se reservan para los controles completos y se mantienen los 146 IDs.

Los cambios de aplicación se comprobaron desde Axum, el supervisor, SQLite, los perfiles Compose y el frontend compilado. La tabla vincula cada fila abierta con el punto de entrada o el expediente que la soporta, la dependencia directa y la condición del control diferido. Las referencias abreviadas de Rust se resuelven bajo `backend/src` o `backend/tests` según corresponda.

El candidato de código es `aea37d30e4c4bb3e8d93a99ab7f5ff54ca84e912`. `8335deeb90993d656c63c90c69844a2533ed2bbf` contiene la integración de admisión, persistencia y protección. El commit siguiente publica la procedencia en las trazas autorizadas y verifica la reversión.

| Control | Comprobación dirigida |
|---|---|
| T071–T086, T091–T102, T107 y T137–T140 | 72 pruebas Rust aprobadas y dos omitidas por requerir Qwen. Se repitieron los casos afectados por la revalidación del mandato, el preflight y la traza. SQLite temporal en cada prueba. |
| T106, T117–T119 | 37 pruebas de Node sobre recursos, preflight, calendarios, conciliación y dictamen sintético. |
| T108–T113 | Compose verificó memoria, intercambio, suma y publicación exclusiva de frontend en nueve configuraciones. Nginx devolvió la identidad solo en la escucha interna. El doble de preparación rechazó preflight, temperatura, margen, cuota y carga que generaba texto. |
| T075, T086, T095 y T113 | Compilación del binario ordinario y ejecución en loopback con 14 fuentes y SQLite nuevo. Salud y lectura 200, rápida 201, contextual protegida 503 y entrega 201 con evaluación pendiente. El reenvío devolvió 200 con el mismo acuse. |
| T093, T102, T113, T120 y T142 | Compilación integrada de TypeScript y sintaxis de los guiones. Los recorridos visuales y de navegador quedan para la validación del candidato. |
| T071, T107 y T137–T140 | Diez controles adicionales de planificador, enrutador y reversión aprobados desde una copia de archivos extraída del commit del candidato. |

Las primeras pruebas de preparación en la imagen Rust no encontraban `jq`. Se repitieron con el binario y bibliotecas de la imagen local del backend, en un contenedor sin red externa. La prueba de cuota es declarativa; la aplicación de las cuotas, la identidad física de los sensores y un perfil seguro se contrastan antes de cargar el modelo en un anfitrión real.

| ID | Código o expediente disponible | Dependencia que consume | Control y condición de reanudación |
|---|---|---|---|
| T070 | comparar.ts y banco de I5 | T069 habilita el ensayo focal | Fijar y contrastar el protocolo previo con iguales llegadas, fallos y costes en copia. |
| T071 | tests/planificacion.rs y pruebas de app/planificacion.rs | T070 fija llegadas y costes | Completar matriz y repeticiones de las carreras en la revisión del cierre. |
| T072 | tests/trabajadores.rs y tests/mensajes.rs | T070 fija el doble de los cuatro canales | Consolidar la matriz completa, incluido EOF después de autorizar. |
| T073 | tests/router.rs y tests/entrevista_indisponible.rs | T070 fija la protección y la carga de prueba | Repetir ambos órdenes de recuperación sobre HTTP y documentar precedencia. |
| T074 | tests/recuperacion_e22.rs | T070 fija las inyecciones de fallo | Completar SQLite inaccesible y reinicio con motor previo vivo en el mismo expediente. |
| T075 | router::recibir, Estado::recibir y operaciones::registrar_ejecucion | T071–T074 prueban ingreso y recuperación | Repetir ingreso, retroceso de reloj, conservación de t0 y ventana de recuperación en la revisión de cierre. |
| T076 | planificacion::Colas y supervisor::vigilar | T075 aporta secuencia y tiempo | Consolidar FIFO de los tres canales, dos pendientes y saltos con oráculo por canal. |
| T077 | planificacion::solicitar y app/calibracion.rs | T076 aporta el orden de admisión | Verificar escenarios completos de cota superada y caducidad. Los costes reales quedan en T087. |
| T078 | trabajos::procesar_controlada y migración 0020 | T077 aporta plazo y coste completo | Conservar evidencia del orden legado bajo 29 y de la última ventana con entrega urgente. |
| T079 | planificacion::Planificador y trabajos::cola | T078 aporta la cabecera durable | Completar repeticiones de desconexión y exclusión entre ambas clases. |
| T080 | turnos::ejecutar_planificada y trabajos::ejecutar_controlada | T079 entrega el permiso e ID reservados | Registrar prueba negativa de sesión, toma y mandato perdidos antes de proyección y envío. |
| T081 | agentes/supervisor.rs y app/trabajadores.rs | T080 aporta permiso y contexto revalidados | Consolidar el control de saludo, reto, cancelación y correlación por los cuatro agentes. |
| T082 | autorizacion_ipc.rs y Ollama::invocar_autorizada | T081 entrega el reto consumible | Conciliar una llamada por permiso, digest, presupuesto y barrera en fallos de transporte. |
| T083 | inferencia/preparar.sh, servidor.conf y sircle conciliar-motor | T082 aporta fin y generación de motor | Dobles verifican carga vacía. Probar parada acreditada y arranque de una segunda instancia al aceptar el motor. |
| T084 | Supervisor::enviar_autorizado, Operacion::resolver_reserva_en y fin_acreditado | T083 identifica la instancia del motor | Consolidar fallos antes y después de barrera con resultado físico y derecho a confirmar independientes. |
| T085 | sircle servir, Estado::con_epoca_persistida y trabajos::cola | T084 conserva desenlace durable | Repetir apagado, reinicio y recuperación con una copia aislada y ejecución incierta. |
| T086 | error_admision, frontend/src/app/api.ts y comparar.ts | T085 aporta recuperación y exclusión | Completar ráfaga, saturación y protección concurrente en HTTP con ambas clases. |
| T087 | calibracion.rs, control de doble y recuperación E22 | T086/T051/T071/T072 aportan integración, límites y oráculos | Conservar los cuatro pasos con dobles. Repetir ventanas y costes reales en perfil seguro antes de T121. |
| T088 | Guiones de chat y recorrido M01 más tests/navegador_m02.rs | T087/T037/T013 aportan despacho y referencias | Ejecutar navegador y recorrido con el candidato fijado. Enlazar resultado real solo al aceptar Qwen. |
| T089 | Expediente I5 | T088 acredita el recorrido integrado | Dictaminar EV09–EV11 y EV13 con invariantes de cola y recuperación. |
| T090 | Calendario M en comparar.ts y observador de I1 | T089 fija la referencia de planificación | Congelar entregas y oferta M y ejecutar el control de referencia con copia y doble. |
| T091 | tests/recuperacion_e22.rs y pruebas de trabajos.rs | T090 fija el oráculo de entrega | Consolidar orden legado, plazos, errores y ciclos después de fijar la entrada M. |
| T092 | tests/agente_evaluador.rs y tests/version_rubrica.rs | T090 fija el oráculo del Evaluador | Repetir E12 y controles de cita, rúbrica y exclusiones. A/B real se retoma con el motor. |
| T093 | tests/visibilidad.rs, recuperación E22 y guion de revisión | T090 fija la entrega y los roles | Ejecutar navegador docente con rectificación, post y reactivación por ciclo. |
| T094 | migrations/0020_evaluacion.sql y sqlite.rs | T078/T091–T093 consumen orden, integridad y visibilidad | Completar reversión en copia y registro de huellas, citas, acuses y repetición. |
| T095 | entregas::confirmar, aviso de trabajo y cabecera SQL | T094 aporta llegada y secuencia durables | Registrar orden con SQL invertido y factor de reloj en ambas épocas. |
| T096 | trabajos::con_renovacion, reintento_seguro y conciliación atómica | T095 aporta toma y ciclo propios | Adjuntar casos de 15/30 segundos y pérdida de renovación con una sola llamada. |
| T097 | trabajos::gestionar_plazos y Estado::con_epoca_persistida | T096 aporta estado físicamente conciliado | Repetir topes de 240/480 segundos, demora visible, resultado tardío y recuperación bajo presión. |
| T098 | evaluacion/evidencia.rs, criterios.rs, integridad.rs y rubricas.rs | T097 aporta trabajo elegible y entrega congelada | Cotejar exclusiones, incidencias y ausencia de criterios aplicables con el oráculo de T092. |
| T099 | agentes/evaluador/inferencia.rs y perfil.rs | T098 aporta únicamente la evidencia aplicable | Registrar frontera de tamaño y presupuesto, incluido exceso indispensable sin juicio parcial. |
| T100 | trabajos::guardar, revisiones::registrar_base y evaluacion/traza.rs | T099 aporta propuesta y citas acotadas | Acreditar unicidad y reversión transaccional con toma vencida, error de persistencia y borrador válido. |
| T101 | /api/entregas/{id}/reintentos y trabajos::abrir_ciclo | T100 aporta borrador, toma y estado durable | Verificar recuperación positiva, 409, titularidad y acuse en el mismo candidato. |
| T102 | devolucion/revision.ts, publicacion.ts y evaluacion/publicacion.rs | T101 aporta motivo, ciclo y disponibilidad | Ejecutar revisión docente, publicación elegida, post y relectura del titular en navegador. |
| T103 | Comparador M y controles E12/E22 | T102 aporta revisión y publicación ordinarias | Consolidar M, E12 y E22 con reloj/doble. Visibilidad real queda para T129. |
| T104 | Expediente I6 | T103 entrega integridad, referencias y visibilidad | Dictaminar EV06, EV11 y EV12 sobre un clon del candidato. |
| T105 | Guía y protocolo previo de arranque de I7 | T104 aporta referencia de I6 | Fijar la referencia y el protocolo. La medición de arranque corresponde a T115. |
| T106 | pruebas/capacidad/recursos.test.ts y preflight-8g.test.ts | T105 fija perfil y protocolo | Incorporar pruebas de orígenes y límites al expediente y contrastar el perfil real cuando proceda. |
| T107 | tests/preparacion.rs, tests/router.rs y guardas de planificacion.rs | T105 fija las condiciones del arranque | Consolidar inyecciones de muestra, cola llena y recuperación con doble. |
| T108 | compose.yaml y perfiles/*.env | T106/T107 acreditan reparto y guardas | Adjuntar resultado de los siete perfiles, predeterminado y cuota superior. Efectividad física al activar. |
| T109 | inferencia/preparar.sh y ambos Nginx | T108 aporta la cuota declarada | Adjuntar prueba de carga vacía, digest y fallo del preflight. CPU y caché efectivas se verifican al activar. |
| T110 | sircle preparar --preflight-compose, Estado y preflight interno | T109 aporta preparación verificable | Reproducir aceptación y rechazo en copia y comprobar margen y Docker/VM reales antes de cargar. |
| T111 | compose.sensores.yaml, recursos.rs y escucha interna de frontend | T110 aporta constancia y reparto | Contrastar bytes, identidad, cgroups y orígenes reales; probar fuente ausente y puerto público. |
| T112 | recursos::Guardia, vigilar_recursos y autorización IPC | T111 aporta fuentes y vigencia | Consolidar dos muestras nuevas, precedencia y barrera ante pérdida durante un activo. |
| T113 | GET /api/estado y frontend/src/modules/intentos/seleccion.ts | T112 aporta el motivo de suspensión | Verificar vista, continuidad segura y regreso con guardas de la revisión fijada. |
| T114 | Guía, restauración y guiones I5 | T113 y T088 aportan arranque y recorridos | Ejecutar restauración y tres escenarios en clon limpio con doble; comprobar carga real al aceptar el motor. |
| T116 | Expediente I7 y restauración | T114 aporta degradación y retorno | Cerrar EV13 y EV15 con evidencias de despliegue protegido en copia. |
| T120 | pruebas/capacidad y guiones adaptados | T119 y T089 fijan el ejecutor y el candidato | Ejecutar el recorrido independiente A0 y B con doble, luego Qwen para su propia puerta. |
| T128 | sesiones_abiertas.ts --lectura-pura y evidencia focal I8 | T120 aporta la regresión del candidato | Repetir las dos ráfagas autenticadas con 200 lecturas y cero inferencias. Dejar p95 físico para la campaña. |
| T138 | tests/rubricas.rs, tests/actividad_formal.rs y tests/agente_evaluador.rs | T102 aporta revisión y publicación | Consolidar prueba de rectificación aislada en segunda actividad y autorización formal. |
| T139 | GET docente de traza de turno y de criterio | T137 y T138 aportan antes de activación y aislamiento | Registrar familias, motivo y referencias opacas en un expediente sin conversaciones de estudiantes. |
| T140 | sircle cargar-catalogo-ensayo y tests/catalogo_reversion.rs | T139 aporta diagnóstico y T069 dicta el subconjunto | Ejercitar alta antigua, nueva y nueva tras reversión en una copia, con oráculos inéditos. |
| T141 | Traza histórica, huellas y evidencia de rectificación | T140 aporta los dos catálogos y la reversión | Emitir pares y dictamen EV08/SC-16 del candidato, incluidos motivos por ejemplo. |
| T142 | recuperacion_e22.rs, guías de navegador y pruebas de restauración | T141 aporta reversión y rectificación | Repetir controles transversales sobre un clon del candidato y registrar revisión. |
| T143 | Control de reserva pública, fixtures ajenos y trazas autorizadas | T142 aporta recorridos e identidades | Repetir CHK090 y cotejar el paquete público del candidato. |
| T144 | Matriz EV y expedientes I1–I8 | T143 aporta aislamiento y exclusión de reserva | Auditar oráculos, revisiones y huellas por A/E/R4 y responsabilidades. |
| T145 | Informe previsto en el plan de evidencias | T144 aporta expediente completo | Consolidar resultados y límites para Andrés Santos tras los controles. |
| T146 | sircle, clon y dictamen externo custodiado | T145/T128/T116 aportan informe, lecturas y restauración | Reservar para la aceptación funcional de Joaquín. |

El [inventario de las 72 filas marcadas](../../specs/002-optimizacion-recursos/evidencias/cobertura-marcada.csv) registra dependencias, rutas existentes y control transversal de cada fila. Los tramos T001–T067 conservan sus expedientes de I1 a I4 en el índice. Se cotejaron las rutas de acceso, entrega, entrevistas y procedencia que consumen T075, T080, T095 y T137. T117–T119 conservan la implementación de `pruebas/capacidad/perfiles.ts` y `comparar.ts`. T137 conserva la prueba de reversión sobre intentos previos y posteriores a la selección. El ejecutor y los oráculos de recursos se repitieron con Node.

Las 17 filas físicas quedan sujetas al hito opcional. SC-15, el cupo, las mejoras comparativas y la vigencia de un perfil real requieren sus mediciones. C sigue sellado.
