# Procedimiento operativo E12 con API real

## Estado de preparación

No se ha iniciado Docker ni Cargo en esta fase. La pila E12-4096 anterior se detuvo y conserva sus volúmenes. El siguiente build aislado de backend lo ejecuta e12_fase con e12-tabular-experimental y sin dobles-m02; no se usa el checkout principal.

La fixture prioritaria es **B**, identificada por el archivo base uno_de_cuatro.json, SHA-256 2a578e896a8e8702b8d2e1154bea7777a5ca776a9f5c50268f63af6bf78424b3 y export histórico e12-2a578e896a8e8702. Su cota histórica sin compresión era 3.518 B; la reconstrucción tabular experimental confirmada por raíz es 2.563 B. A es tres_de_cuatro.json, SHA f2760e7263827c4302b2c124da576e0badd89427c87610e7cb5620375226749d, cota anterior 3.585 B y cota tabular 2.630 B. No reutilizar los IDs de intento/entrega de los exports previos: son ejemplos posteriores al acuse. Cada ejecución física crea otro intento y entrega por API.

La rúbrica es lr-calibracion-e12, caso P01, actividad lr-ensayo, versión 1, SHA 20ff3e9b8cf0afc3c3ef0d47b8766319eea392b98af4c889c56815d3c6b0728b. El archivo fuente de prueba no trae constancia. La preparación privada de SQLite debe agregar la misma constancia ensayística y sintética que usa versiones_rubrica::cargar en los tests, cargarla con sircle cargar-rubrica-ensayo y seleccionarla con sircle habilitar-rubrica-ensayo. No aplicarla a datos activos ni presentarla como aprobación formal.

## Barreras de arranque

1. Usar un proyecto Compose, imagen backend y volumen de datos exclusivos. Reutilizar pesos verificados solo después de que la pila anterior se detuvo. Mantener 6+2, sensores de solo lectura, cuotas y guardas contractuales.
2. Cargar el modelo sin generación con num_ctx=4096, shift:false, truncate:false en el POST vacío de preparación. Confirmar digest esperado, runner llamacpp, CPU, context_length=4096, cero tokens generados, cero swap/OOM y no iniciar carga si falla preflight. El perfil pausado por batería es compatible con batería 37 % (>15 %); la ventana solo queda apta si el preflight fresco también acredita MemAvailable ≥ 8 GiB, PSI full avg10 < 5, temperatura < 65 °C, cgroup y cuotas. AC no es requisito contractual.
3. Arrancar backend inicialmente sin descriptor (SIRCLE_CALIBRACION_SHA256 vacío). Confirmar /api/estado con despacho cerrado por calibracion_pendiente, DB disponible y modelo verificado. La cola de evaluación debe permanecer pendiente y los registros de Ollama no deben tener POST /api/chat.
4. La imagen privada debe identificar en su manifiesto el mismo source/feature que el exportador compilado. El backend físico se construye con e12-tabular-experimental, sin dobles-m02; no alterar límites, reserva 1.400, margen 1 ni guardas.

## Preparación de B antes de t0

Con sesión de estudiante estudiante-lr, y solo por HTTP normal:

1. POST /api/intentos con {"actividad_id":"lr-ensayo"}. Exigir actividad de ensayo, caso P01, rúbrica SHA esperada y capturar el intento_id nuevo.
2. PUT /api/intentos/{intento}/encuestas/pre con {"estado":"omitido"}. Exigir pre=omitido, estado=atencion.
3. POST /api/intentos/{intento}/turnos con {"sugerencia_id":"inicio","texto":"¿Desde cuándo comenzó?"} y clave de operación nueva. La ruta fixture debe ser literal; esperar 201 y respuesta «Empecé a notar que me faltaba el aire hace dos días.». Si clasifica como contextual IA, el despacho está cerrado y no debe generar; si no da el turno esperado, detener y guardar el error.
4. POST /api/intentos/{intento}/mediciones con {"instrumento":"presion","accion":"toma_completa"}. Verificar 148/85 mmHg y guardar medicion_id.
5. POST /api/intentos/{intento}/ordenes con {"examen":"ecg-inicial","accion":"confirmar"}; después GET /api/intentos/{intento}/ordenes/{orden_id}. Verificar informe taquicardia sinusal, capturar informe_id y orden_id.
6. Preparar las cuatro hipótesis B de fixtures/B/one_of_four.json, usando IDs de esta ejecución, nunca los de los exports previos. Traducir registros así: inicio → [{"tipo":"turno","origen_id":turno_id}]; ecg → [{"tipo":"informe","origen_id":informe_id}]; presion → [{"tipo":"medicion","origen_id":medicion_id}]; lista vacía se conserva vacía. Hacer PUT /api/intentos/{intento}/razonamiento con la revisión actual y el texto íntegro del fixture.
7. Hacer GET del intento. Exigir estado=atencion, pre=omitido, rubric hash correcto, turno/medición/orden/informe y borrador presentes, y ausencia de entrega. Guardar respuesta saneada. No se ha tomado t0 aún.

Las mutaciones llevan claves Idempotency-Key nuevas y ASCII; usar X-Revision-Esperada donde lo exija la API. No se reenvía ninguna mutación si su acuse es incierto: consultar la operación por clave o el estado del recurso.

## Ventana de entrega y observación (240 s)

Antes del último POST, iniciar el observador docente de solo lectura con una sesión docente-demo. Sondear GET /api/actividades/lr-ensayo/entregas cada segundo y filtrar por el intento_id recién preparado; guardar hora UTC, primer estado visto, cambios, evaluacion_id, estado_logico, motivo y aviso_tardio_ms. La primera observación debe caer en t0+1 s. El observador no crea, reintenta ni confirma operaciones.

Con observador activo, marcar t0 inmediatamente antes del único POST /api/intentos/{intento}/entrega con {"revision_esperada":revision_actual}. Capturar HTTP, cuerpo, clave, entrega_id, reloj monotónico y UTC. Mantener t0 original para todo el plazo; si el acuse o el resultado son inciertos, consultar estado/trazas, nunca mandar un segundo POST.

Después del 201, mientras la calibración siga cerrada y antes de cualquier /api/chat:

1. Respaldar la SQLite activa con el comando soportado sircle respaldar a una copia nueva. No copiar/editar el archivo SQLite activo ni tocar tablas.
2. Ejecutar el puente ya compilado por e12_fase solo contra esa copia. Entradas: path de copia, entrega_id literal del acuse y margen 1; salida única con modo generation_performed=false. El exportador y el backend deben corresponder al mismo source/feature. Verificar la DB inmutable antes/después.
3. Cotejar intento/entrega/rúbrica y la cota del payload compacto. B actual debe ser ≤ 2.695 B y el hash debe proceder del vector exacto de esta entrega. Si identidad, cota, template o hash no coinciden, no crear permiso y no reiniciar.
4. Crear descriptor de ensayo acotado al intento nuevo, agente evaluador, huella exportada, ventana 4096, margen 1, plazo menor de 240.000 ms y vencimiento posterior al límite de observación. Calcular SHA del descriptor.
5. Actualizar el SHA expuesto a Compose y recrear solo backend (up -d --force-recreate backend). docker compose restart no basta: conserva las variables antiguas. Inferencia no se recrea; así mantiene la generación 4096 que se coteja al instalar el descriptor.
6. Esperar /api/estado en ensayo_restringido y verificar /api/ps/log: mismo modelo y digest, runner CPU y 4096; generación nueva del proceso backend ligada al motor actual. Confirmar que no existe otra ejecución activa y observar el primer /api/chat originado por la cola del planificador. Sin ese estado/permisos no se despacha.
7. La evaluación se envía una vez por el planificador; observar la misma entrega hasta resultado o t0+240 s. Guardar lista docente, GET de evaluación/traza, tokens, tiempos, resultado, cgroup y logs. B espera un acierto, dos errores y la omisión restante según el oráculo; priorizar que la contradicción del ECG cite el informe taquicardia sinusal. La calidad se coteja con fixtures/B/one_of_four.json.

Objetivo operativo de preparación/export/recreación: ≤30 s desde el 201, dejando al menos 210 s de la ventana. Si el puente no entrega de inmediato la misma cota validada en seco, la ventana se cancela sin reintento ni bypass de guardas.

## A, solo si B cierra bien

Crear un intento nuevo por API; no reutilizar el de B ni los IDs de la fixture anterior. Repetir preparación, observación y descriptor con fixtures/A/three_of_four.json, rubric/hash idénticos y evidencia IDs frescos. Su cota compacta esperada es 2.630 B. Ejecutar A solo si B concluyó de forma inequívoca, guardas y estado inicial son equivalentes, queda presupuesto de anfitrión/batería y raíz lo mantiene autorizado.

## Bundle post-POST confirmado por e12_fase

El exportador se prepara offline como backend/tests/e12_vector_export.rs, compilado antes de la ventana con features dobles-m02 e12-tabular-experimental. En servicio físico se usa imagen aislada con e12-tabular-experimental solamente. El export toma la copia SQLite y entrega_id del acuse, y recibe SIRCLE_E12_DB_COPY, SIRCLE_E12_DELIVERY_ID, SIRCLE_E12_MARGEN=1, SIRCLE_E12_EXPORT_FILE; falta anexar la invocación exacta/target del test cuando e12_fase confirme el bundle final. No se compila ni reconstruye después de t0.

## Límites actuales

Los exports anteriores quedan como fixtures y controles durables; no autorizan su ejecución, pues sus cotas sin tabular exceden 2.695. La compactación es experimental, aislada y reversible. Esta preparación no acredita CA-19, SC-07 ni SC-15 hasta observar el motor real, el resultado docente y su persistencia en el servicio con el candidato nuevo.
