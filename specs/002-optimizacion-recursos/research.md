# Decisiones de diseño y evidencia · M02

**Fase 0 de Plan · 2026-12-16** · [Especificación](spec.md) · [Constitución 2.1.1](../../.specify/memory/constitution.md)

El punto de partida es `ee733de7a03083c3c1492aba041c21ed16ab37de`. Se contrastaron las fuentes locales con el código. Las decisiones siguientes son hipótesis de ingeniería sujetas a medición. La evidencia disponible describe M01.

## Evidencia que condiciona el diseño

Las claves y nombres de archivo remiten al [inventario del expediente de Semana 17](spec.md#inventario-documental). R0 §8 recoge los objetivos. R4 §§7.2–8.7 precisa la figura 07 (SVG/WebP). La ruta rápida termina en Axum y la autorización precede a la construcción del contexto. T01–T15 de R4 §9.2 son controles propuestos.

| Fuente | Hecho observado y límite | Consecuencia |
|---|---|---|
| R1 §§7–12 y anexos D–F | Con tres intercambios se excluyó un antecedente y una entrada sintética pasó de 2.911 a 1.026 tokens. Hubo alusiones rechazadas por palabras ausentes. Dos escrituras llegaron a calcular para una revisión. No se probó una fuga general. | Indexar antecedentes, presupuestar antes de enviar, validar significado y excluir competencia antes del cálculo. |
| R2 §§8, 11–14, Z2 `resultados/tablas.txt`, figura 06 | El doble HTTP aisló costes del backend, serialización por actor y simultaneidad entre actores. | Reutilizarlo para observar carreras y contar invocaciones. Excluirlo del dictamen de rendimiento real. |
| R3 E01–E03, E10, Z3 `bruto/concurrencia-real`, `mixto-cache256`, figuras 01 y 03 | En CPU con 8 GiB, tres en ráfaga dieron peores p95 de 39,792 s por actor y 39,420 s en mezcla. Cinco alcanzaron 66,260 y 65,250 s. Solicitar 1, 2 o 4 cupos dejó una secuencia efectiva. Falta cuatro. | Serializar globalmente y verificar plazos aun con lugar en cola. Medir de nuevo los escalones. |
| R3 §§5–8, Z3 `memoria.csv`, `serie-ram.csv`, figura 03 | La caché por defecto superó la guarda del servicio. La mezcla limitada a 256 MiB completó 22/22 con pico conjunto de 6.059,6 MiB. Los picos de campañas distintas no se pueden sumar. | Fijar el mismo perfil en ambos brazos y observar muestras simultáneas y drenaje. |
| R3 E04/E08, Z3 `bruto/mezcla/{resumen,integridad}.jsonl`, figura 05 | Entrevistas p95 132,708 s con borrador detectado a 155,776 s de la entrega. Ese intervalo incluye espera y detección. | Separar clase, antigüedad, coste activo y última salida viable. Un turno rápido sigue disponible durante la evaluación. |
| R3 E06/E07/E09, Z3 `bruto/dos-activos/dos-activos.jsonl`, `resistencia-pausada`, `recuperacion-completa`, `timeout-cliente`, figuras 02 y 04 | Dos activos 29/29 en 900 s, p95 30,526 s desde llegada frente a 15,403 s de servicio. Uno rotando 137/137 en 60 min, batería y cuatro hilos. Cien sesiones hicieron 200 lecturas en dos ráfagas. | Conservar relojes, pausas, régimen energético y denominadores. Separar recuperación, lecturas y entrevistas. |

El [acta de M01](../001-simulacion-clinica/evidencias/auditoria-modulo01/acta.md) separa las verificaciones de interfaz, recuperación y calibración de las pendientes en la VM. Conservar el [modelo anterior](../001-simulacion-clinica/data-model.md), su [contrato REST](../001-simulacion-clinica/contracts/api.md) y la [guía de instrumentos](../../docs/modulo-01/instrumento-pre-post.md) bajo la precedencia constitucional vigente.

## Recorridos verificados

Graphify local, `graphify-out/GRAPH_REPORT.md` del 11 de diciembre y `graph.json`, identifica la misma revisión, 1.913 nodos y 4.908 aristas. Se consultó `graphify explain` para `turnos.rs`, `trabajos.rs` y `supervisor.rs` (grados 70, 56 y 85). Los caminos `graphify path` a `ollama.rs` pasan por importaciones de `Invocacion` y `DIGEST_MODELO`. Son relaciones estáticas. El paso por IPC se comprobó leyendo los siguientes archivos bajo `backend/src/`.

1. `bin/sircle.rs` en modo `servir` crea Estado, inicia el supervisor, lanza `trabajos::cola` y sirve `app/router.rs`. Al salir aborta la cola y cierra hijos. `app/trabajadores.rs` arranca el mismo binario en modo oculto `trabajador`. `agentes/supervisor.rs` limpia el entorno, verifica Inicio, mantiene un mutex y pipes por proceso y reemplaza al hijo caído. El inventario puede esperar detrás del intercambio.
2. `modules/entrevista/turnos.rs` en `crear → procesar → confirmar_turno` desprende el trabajo del cliente, clona cabeceras y pregunta, abre IMMEDIATE, reserva por clave y carga candidatos y tres turnos **antes** de probar `shared/ficha_aprobada::literal`. `enviar_con_reserva` renueva durante IPC. `Supervisor::enviar` lanza otra tarea. `mensajes::entrevistar` invoca `Ollama::seleccionar → invocar`. En retorno, `confirmar_actor` reconstruye contexto y `lr/entrevista.rs` relee los hechos. Un fallo de renovación puede abandonar la espera del canal sin detener el cálculo.
3. `modules/evaluacion/entregas.rs` ya congela instantánea, crea trabajo, cambia revisión y guarda acuse en un commit. `trabajos.rs` sondea cada segundo con UPDATE, toma por fecha e ID, construye evidencia y clona la entrada en `inferir`. `agentes/evaluador/inferencia.rs` llama al mismo adaptador. `guardar → revisiones::registrar_base` vuelve a resolver el contexto. La toma de 550 s y el reintento a 15 s sin máximo no garantizan los 240 s.
4. `app/estado.rs` usa `spawn_blocking` y abre una conexión por consulta. `sqlite.rs` activa FK y espera de bloqueo de 5 s. `modules/intentos/vista.rs` recompone una vista amplia. En la ficha de ensayo se usa `instr(CAST(r.contenido AS TEXT), …)` para localizar pasajes de LR. Verificar estos pasajes al importar y conservar una referencia por versión y huella para comprobar vigencia sin releer el documento en cada vista. La primera consulta del ECG marca su lectura. En el cliente, `frontend/src/app/api.ts` transforma 202 en excepción sin conservar detalles. `sugerencias.ts` guarda el pendiente solo en el cierre de la función.

## Decisiones, fundamentos y alternativas

### D1 · Medición antes del cambio (P01–P06)

**Decisión.** Congelar un comparador M01, instrumentar los mismos puntos en ambos brazos y medir cada incremento. Mantener controles con motor real y con doble en series separadas. **Fundamento.** R3 distingue cantidad de HTTP, servicios, esperas y actividad útil. **Alternativas.** Comparar solo con promedios históricos, medir únicamente respuestas correctas o cambiar el límite de RAM entre brazos confunde la causalidad. El [protocolo](contracts/validacion.md) fija la decisión antes de observar resultados.

### D2 · Exclusión por intento y recuperación (P03, P05)

**Decisión.** Conservar las huellas, acuses y tomas SQLite. Añadir exclusión por intento, revisión esperada, registro de ejecución y resolución condicional. La entrega válida puede invalidar explícitamente un turno aún sin confirmar. **Fundamento.** La PK actual separa claves distintas. R1 y `tests/entregas.rs` exigen evitar el doble cálculo y proteger el cierre. **Alternativas.** El mutex por paciente bloquea a compañeros. Un mapa por sesión se pierde al reiniciar. Una transacción durante IPC retiene al escritor.

### D3 · Consultas y vida de la memoria (P01–P03)

**Decisión.** Conservar rusqlite y limitar trabajo bloqueante antes de lanzarlo. Seleccionar columnas e IDs y usar índices del [modelo](data-model.md). Pasar propiedad de la petición, prestar datos al serializar y conservar una sola representación privada de la invocación auditada. **Fundamento.** Hay copias observables de cabeceras, candidatos, entrada y solicitud JSON. Las páginas de archivo, los pesos, KV, estados recurrentes y prefijos pueden sobrevivir legítimamente. **Alternativas.** Posponer un pool permanente, WAL y caché de respuestas hasta observar apertura, espera y duplicación atribuibles. No descargar el modelo por turno ni purgar historia. Corregir únicamente retenciones reproducibles.

### D4 · Recuperación y límite real (P01, P04)

**Decisión.** Buscar por intención, relaciones confirmadas y tiempo del caso. Aplicar presupuesto por clase a la representación final y verificar tokens devueltos. **Fundamento.** Ni tres filas ni bytes medios predicen el espacio. La ausencia de una referencia puede cambiar el significado. **Alternativas.** El historial completo crece con el intento, un resumen libre puede borrar una negación y una base vectorial añade un modelo y almacenamiento ajenos al alcance. El [contrato clínico](contracts/clinica.md) define qué hacer cuando falta espacio.

### D5 · Lenguaje natural acotado (P04–P06)

| Alternativa | Precisión y mantenimiento | Coste previsto y decisión |
|---|---|---|
| Literal actual | Precisa para la sugerencia intacta, pierde paráfrasis | Conservar como señal barata, comprobar el sentido final |
| Normalización, léxico por concepto y patrones revisados sobre hechos indexados | Conserva negación, términos obligatorios, exclusiones y voz. Se revisa cada regla con su fuente. | Elegida. Recorrido acotado de texto y conjunto pequeño de reglas. Medir CPU, bytes y latencia. |
| Distancia de edición o similitud global | Una palabra corta puede invertir la polaridad o cambiar un tiempo | Admitir solo correcciones léxicas inequívocas controladas. Ninguna puntuación global autoriza un hecho. |
| Clasificador ligero aprendido | Requiere ejemplos representativos, calibración, mantenimiento y otro artefacto | Diferido. No hay evidencia de ventaja frente a reglas ni autorización para otro modelo. |
| Clasificar siempre con Qwen | Compite con entrevistas y evaluaciones por el mismo permiso | Reservar Qwen para interpretación contextual necesaria. |

**Fundamento.** R4 §7.4 y R1 §§10–12. `hechos.rs` incluye cinco hechos de ensayo desde `backend/tests/fixtures/{lr,nannu,dan_sparks}/hechos_iniciales.json` y la ficha contiene cuatro sugerencias. La ampliación exige curación real. Si las fuentes no sustentan 50 intenciones distintas, SC-05 queda abierto. No convertir variantes, voces o ausencias arbitrarias en nuevas intenciones.

### D6 · Planificador único interno (P02, P03, P05)

**Decisión.** Un estado pequeño compartido en Tokio selecciona entre tres cabeceras FIFO y la primera entrega elegible. Una toma exclusiva, un permiso de uso único y una barrera durable separan reserva, inicio de inferencia y fin comprobado. **Fundamento.** El mutex de cada pipe solo ordena ese canal. Un futuro cancelado no demuestra que el motor acabó. **Alternativas.** Cuatro semáforos, una cola adicional de solicitantes o soltar automáticamente al destruir el futuro no respetan el límite efectivo. Redis, procesos nuevos y un proxy de permisos son innecesarios.

### D7 · Evaluación y convivencia (P01, P03–P05)

**Decisión.** Notificar tras commit y recuperar en SQLite. Acotar la espera por coste restante y compartir el permiso sin preempción. Proyectar evidencia por criterio y compactar el esquema conservando citas. **Fundamento.** La figura 05 impide prometer ambos plazos con carga arbitraria. **Alternativas.** Prioridad rígida en cualquiera de las clases produce postergación. Reservar ventanas, reducir demanda admisible y, solo ante exceso demostrado, separar grupos de criterios reconciliables son alternativas dentro del mismo motor. Rechazar el perfil si no cumple.

### D8 · Despliegue y evolución (P02, P05, P06)

**Decisión.** Añadir límites parametrizados a Compose, verificar arranque y conservar la preparación de modelo y los Nginx existentes. Separar agente, canal, ejecución y permiso. **Fundamento.** `compose.yaml` actual no aplica las cuotas de Z3. `inferencia/preparar.sh` verifica digest y genera una prueba antes de abrir el acceso. El canal interno de `inferencia/servidor.conf` ya existe. **Alternativas.** Descartar contenedores adicionales, panel, escalado automático y reparto fijo por alumno. Un nuevo trabajador no aporta otro motor.

**Cierre de fase 0.** Se fijan las decisiones necesarias para diseñar. Los costes reales, la capacidad clínica del catálogo, la calibración de tokens y el cupo sostenible son comprobaciones de aceptación pendientes. Ninguna cifra futura se deduce del grafo ni del lenguaje Rust.
