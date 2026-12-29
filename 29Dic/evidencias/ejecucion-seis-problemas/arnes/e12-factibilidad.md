# Factibilidad E12 real — revisión ligera

Fecha: 2026-12-27 (America/Santiago)
Checkouts cotejados: B `e1a233bddfdba77163c3f9fc501b329845bdeb68`; arnés integrado `d450bed843311839924e55248602d66b7c38fce2`.
Estado del arnés al revisar: `experimental/m02-validacion`, worktree limpio. No se inició servicio, motor, compilación ni Docker.

## Hallazgo y bloqueo

El arnés de `d450bed8` es apto para observar una entrega HTTP ya preparada y comprobar lista/detalle docente, rúbrica, juicios, citas y traza. No prepara la entrada del Evaluador ni autoriza su despacho. `ejecutarE12Http` exige primero que estado y marca de preparación estén disponibles, y después emite un POST único; informa explícitamente `permisoVectorAcreditado: false` (ver `pruebas/capacidad/comparar.ts`, `ejecutarE12Http`, líneas aproximadas 809–879 y 984–993). El procedimiento de [ejecucion-servicio.md](pruebas/capacidad/ejecucion-servicio.md) también declara que preparación externa debe fijar intento, evidencia, revisión, rúbrica, plantilla y vector; el ejecutor no instala el vector.

En backend B, el descriptor `control.modo=ensayo` se lee y fija en configuración, con `agente`, `intento_id`, `huella_contenido`, `ventana_efectiva`, margen y plazo (`backend/src/app/calibracion.rs:18–27, 83–90`). Durante el despacho, el planificador exige que agente, intento y hash coincidan (`backend/src/app/planificacion.rs:353–360`). El worker crea/selecciona la entrega, prepara el contexto persistido, construye `Evaluar`, calcula `huella_solicitud` y recién entonces compara/consume el control (`backend/src/modules/evaluacion/trabajos.rs:194–209`). `Evaluar.entrada` incluye la entrega; el ID de entrega se genera al aceptar el POST (`trabajos.rs`, creación de entrega; ver `lower(hex(randomblob(16)))`). Así que su hash exacto no está disponible antes de ese POST por el flujo HTTP normal, mientras que un descriptor ensayo exacto debe estar cargado antes del despacho. La entrega puede entrar en cola y el worker puede tomarla inmediatamente; no hay una pausa de preparación ni recarga del descriptor en esta ruta.

`vector_de_doble` no resuelve la carrera: está bajo `#[cfg(feature="dobles-m02")]`, acepta una entrega ya guardada y llama a `preparar_contexto` antes de construir `Evaluar` (`trabajos.rs:581–585`). Es infraestructura de pruebas, no una ruta de producción para preautorizar E12. No la ejecuté y no activé el feature.

## Material offline encontrado

No encontré DB/SQLite persistente utilizable en los árboles `backend/tests` y `specs/002-optimizacion-recursos`; las fixtures presentes son JSON/Rust que los tests cargan en servidores/DB temporales. Hay material lógico para la receta: `backend/tests/fixtures/rubricas/lr-e12-v1.json` y el oráculo `backend/tests/fixtures/evaluacion/uno_de_cuatro.json` (incluye `rubrica_sha256`, cuatro criterios y prioridad `hipotesis-2`). No es un snapshot de intento/entrega con IDs opacos, sesiones, docente asignado o estado listo para despacho. Por tanto no usarlo como si fuera un ensayo real ni inventar cookies, IDs, hashes o cuota.

## Receta reproducible mínima si se despeja el bloqueo

1. En la ventana física liberada, antes de cualquier entrega, registrar revisión/SHA, digest de modelo y plantilla, evidencia de capacidad/entorno, generación vigente, estado API y marca de preparación. Para un descriptor de Evaluador que declare ventana efectiva 4096, respaldar esa cifra con evidencia real de la ventana del motor; el literal `num_ctx:4096` de la solicitud sólo expresa el valor pedido, no prueba por sí mismo la ventana efectiva.
2. Preparar por API normal el intento LR, evidencia y borrador, rúbrica versionada, asignación docente y sesiones. Registrar IDs reales de turno/medición/informe ECG y fijar el fixture/oráculo. No reescribir referencias después de observar la evaluación.
3. Antes de entrega, congelar un manifiesto privado con API, preparación, modo, intento, actividad, revisión, clave, cookies, modelo/digest y referencias; fijar `rubrica_sha256` y citas por criterio en el oráculo. Cotejar SHA de oráculo/rúbrica y entradas del manifiesto.
4. Si se usa `modo: ensayo`, además se necesita una forma de obtener y cargar la huella exacta de `Evaluar` que incluya la entrega antes de que el worker la despache. La implementación actual no expone esa pausa; mientras siga así, detenerse aquí. No transformar el arnés loopback o `vector_de_doble` en autorización física.
5. Sólo con esa barrera resuelta y control físico autorizado: ejecutar el manifiesto una vez con `node --experimental-strip-types pruebas/capacidad/comparar.ts --manifiesto <privado> --salida <directorio-nuevo>`. Preservar el resultado aunque no cumpla visibilidad/oráculo. Comparar lista/detalle docente, citas exactas, hash de rúbrica, traza y marca/estado antes y después; no reintentar una respuesta incierta.

La configuración de presupuesto define Evaluador con ventana solicitada máxima 4096 y salida 1400 (`backend/src/shared/presupuesto.rs`, `Clase::Evaluacion`). El descriptor ordinario exige bandas completas (10–64 muestras frías y residentes) y plazo dentro del límite (`calibracion.rs:64–81`); la variante ensayo exige huella/intento/ventana/margen/plazo (`83–90`) y vuelve a acotar el prompt exacto en el despacho (`Ensayo::presupuesto` → `acotar`). No hay en esta revisión mediciones nuevas ni cuota autorizada: 4096 queda pendiente de evidencia física válida.

## Ejecutado

Sólo lectura de código, fixtures e historial del arnés. No se cambió el repo. No se ejecutó extractor, DB, Node adicional, Rust, Docker ni carga física.

## Addendum de flujo por fases (corrección)

La primera versión describió demasiado ampliamente el bloqueo: la API puede aceptar/confirmar una entrega con despacho cerrado, dejar el trabajo pendiente y permitir extraer el `Evaluar` desde el SQLite del backend mientras el servicio no despacha. Eso habilita un split submit/prepare/observe fuera del arnés combinado. No elimina la carrera del worker si despacho no permanece cerrado; tampoco hace que el modo actual del arnés soporte una pausa. La carga de calibración se toma de variables de entorno al iniciar `vigilar_recursos`; si no hay configuración, el instalador termina; con configuración inválida también termina (`backend/src/app/estado.rs:363–365, 401–412`). Un cambio posterior del archivo no produce una recarga. La opción de fases requiere sostener despacho cerrado, extracción desde la DB real y reiniciar el backend con descriptor ya fijado antes de abrir despacho.

Split submit/observe reproducible, sin modificar el arnés aún:

- Iniciar un observador docente persistente antes de la entrega, con reloj monotónico absoluto compartido dentro del mismo host (`process.hrtime.bigint()` en ms). Guardar `t0` y su equivalente UTC como metadatos de auditoría. El observador debe seguir consultando la lista cada segundo desde t0; registrar las rondas negativas/errores y detener al primer detalle íntegro o al límite de 240 s.
- Enviar exactamente un POST de entrega mientras el despacho del Evaluador permanece cerrado; fijar t0 inmediatamente antes del envío. Guardar acuse 201, IDs, revisión y rúbrica; si el envío es incierto, no repetir.
- Con el trabajo aún pendiente, extraer del SQLite exacto el `Evaluar` que usaría el worker, serializarlo como hace `huella_solicitud`, construir también la solicitud del Evaluador y calcular el hash de ambos con la ruta canónica del backend. Verificar que DB, entrega e intento coinciden con el acuse; no editar campos para que coincidan.
- Calcular la cota de bytes/BPE de la solicitud completa (system + user + marco de plantilla) y exigir `<=2695` para dejar `1400` de salida y al menos margen 1 en ventana 4096. Sólo con cota y evidencia real de ventana efectiva se podría considerar descriptor; luego reiniciar backend con configuración y hash congelados, y observar el despacho bajo el mismo t0. Cualquier demora cuenta contra 240 s. Si la huella o cota no coincide, mantener cerrado y no despachar.

Esto es una receta de factibilidad, no una autorización ni una propuesta para instalar ahora. El arnés actual `ejecutarE12Http` no implementa fases: exige `despacho.disponible`/`ensayo_restringido` antes del POST y observa después de recibir acuse (`comparar.ts:870–915`). Debe agregarse una modalidad split explícita antes de que pueda correr esta receta con auditoría de t0.

## Cota BPE disponible

Revisé el artefacto histórico `specs/001-simulacion-clinica/evidencias/h3/T060/uno-de-cuatro.json`, que conserva la solicitud completa de una evaluación del caso E12. Su solicitud tiene `system=529` bytes y `user=2990` bytes UTF-8; más el marco Qwen auditado de 99 bytes, la cota conservadora BPE del backend es **3618 tokens**. Con `num_ctx=4096` y `num_predict=1400`, quedan 2696 tokens antes de margen, o 2695 con margen 1. **3618 excede 2695; no se debe proponer instalar un descriptor para ese vector.** Es evidencia histórica, no la huella del futuro intento; cualquier intento futuro requeriría extraer su prompt exacto y volver a medirlo. La traza histórica reporta `context_length=4096`, pero eso no reduce la cota conservadora.

El artefacto `auditoria-modulo01/e12-real.json` registra invocaciones de 189.1 s y 206.1 s (menos de 240 s en esa corrida); T060 registra `duracion_invocacion_ms=335295` (más de 240 s). No acreditan la latencia actual ni incluyen el tiempo de extracción/reinicio. Por eso no puede afirmarse que split prepare y despacho terminen en 240 s; el observador debe empezar en t0 y cubrir continuamente el límite, y un caso con cota >2695 no llega a la fase de instalación.
