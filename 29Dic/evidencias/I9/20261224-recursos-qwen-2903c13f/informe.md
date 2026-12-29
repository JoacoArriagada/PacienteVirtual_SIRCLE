# T005, T115 y Qwen · preflight y preparación de reanudación

Fecha: 2026-12-24 16:11 UTC  
SHA del candidato examinado: `2903c13fe2b00e09bac37c3e9711b9ca56cc2597`  
Árbol del producto: `97fb2b87b596b449fab12588abe9c89bf00fcbd2`  
Worktree aislado: `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_M02_recursos_20261224`  
Alcance: preparación de recursos, contratos y preflight. No se arrancó una pila nueva, no se cargó Qwen y no se despachó inferencia.

## Preflight vigente

Comando ejecutado en este worktree:

```sh
node --experimental-strip-types pruebas/capacidad/preflight-8g.ts "$PWD" m02-recursos-cierre-20261224 red 0 1024
```

El preflight salió con código 2 y causa `margen_de_ram`. Las dos muestras registraron 8,563,916,800 y 8,583,196,672 bytes disponibles. La configuración exige 8 GiB para contenedores y 2 GiB de margen, un total disponible de 10,737,418,240 bytes. Temperatura 44 y 46 °C, PSI full avg10 0, red conectada, Docker 29.10.2, cgroups v2 y cuotas/swap disponibles. Docker informa 16,420,806,656 bytes y el disco comprobado conserva 361,703,137,280 bytes. La salida completa está en `preflight.json`.

La comprobación estática de Compose terminó con código 0:

```sh
docker compose -p m02-recursos-cierre-20261224 -f compose.yaml -f pruebas/capacidad/compose-8g.yaml config --quiet
```

Esta validación no crea recursos y no demuestra cuotas efectivas. El host no satisface el margen, así que el proyecto con nombre único no se arrancó. El proyecto anterior `sircle-m02-i9-20261224-67c5e244` ya tenía frontend, backend e inferencia arriba. Se dejó intacto.

## Identidad y condiciones de Qwen

El contrato fija `qwen3.5:4b`, digest completo `d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04`, y plantilla GGUF SHA-256 `a4aee8afcf2e0711942cf848899be66016f8d14a889ff9ede07bca099c28f715`. La preparación local fija Q4_K_M en CPU, un modelo residente, cuatro hilos, KV f16, cache de prefijos de 256 MiB, `OLLAMA_NUM_PARALLEL=1`, `OLLAMA_MAX_LOADED_MODELS=1`, `OLLAMA_MAX_QUEUE=4` y residencia de 10 minutos. Entrevista usa `num_ctx=2048`, `num_predict=72`; evaluación usa `num_ctx=4096`, `num_predict=1400`. La cola de Ollama no incrementa la admisión global del backend.

La CLI `ollama list` del contenedor preexistente muestra `qwen3.5:4b`, prefijo de ID `d8b0f5e9760c` y tamaño 3.3 GB. Eso solo identifica el modelo visible en esa pila, no acredita digest por respuesta ni configuración efectiva del candidato 2903c13f. No se comprobó una calibración ordinaria vigente para la combinación host, producto, digest, plantilla, presupuesto y régimen actuales. La API deja despacho ordinario cerrado mientras falte calibración compatible. Sin preflight apto no se intenta carga ni calibración.

El archivo `config-contractual.txt` conserva las declaraciones de identidad y límites extraídas del código/configuración. La plantilla y el digest contractual se fijan además en `backend/src/shared/presupuesto.rs`, `backend/src/modules/entrevista/ollama.rs` e `inferencia/preparar.sh`.

## Puertas y continuación

- **T005** sigue abierta. Requiere medir A0 (`ee733de7a03083c3c1492aba041c21ed16ab37de`) con el calendario de T014, equipo apto y medidas efectivas. El fallo del preflight no produce datos A0.
- **T115** sigue abierta. Requiere un perfil físico de 8 GiB, contraste del coste del observador, cuotas/cgroups efectivos, modelo y fallos controlados. La configuración estática no cierra esta tarea.
- **T087, T088 y T120 con motor real** siguen pendientes del camino de aceptación. No hay despacho ni medición clínica Qwen en este expediente.
- **Calibración ordinaria** requiere primero acreditar contador/cota y ventana de ambas clases. El contrato exige muestras frías y residentes por clase/banda y descriptor compatible con host, revisión, digest, plantilla, presupuesto y régimen. La vía de ensayo es por operación ficticia individual autorizada por el planificador. Dobles y muestras simuladas de tests no reemplazan las medidas reales.
- **T121–T136 y SC-15** no pueden empezar hasta T005, T115 y controles reales pertinentes. C continúa sellado hasta verificar 50–100 intenciones comunes independientes. El host insuficiente no impide preparar manifiestos, corpus o scripts en ramas independientes.

Para reanudar, conservar la pila existente hasta confirmar su propietario y ventana. En una ventana exclusiva, repetir inmediatamente el preflight para el SHA limpio elegido y exigir ambas muestras sobre 10 GiB y todas las guardas del contrato. Luego desplegar con nombre de proyecto nuevo, inspeccionar los cuatro cgroups (`memory.max`, `memory.swap.max`, `memory.events`, memoria, CPU, presión y sensores), verificar digest/configuración, acreditar presupuesto y calibración real, y ejecutar una sola solicitud ficticia autorizada por vez. Recién después correr T087/T088/T120 con Qwen y continuar el protocolo de campañas. Si cualquier guarda falla, conservar despacho cerrado y registrar salida y condición exacta de reintento.

## Archivos

- `preflight.json`: muestras frescas, causa de bloqueo y configuración estática resuelta.
- `preflight.exit`: código 2 del preflight.
- `compose-config.log` y `compose-config.exit`: validación estática, código 0.
- `config-contractual.txt`: digest, plantilla y parámetros declarados.
- `SHA256SUMS`: huellas de los cuatro artefactos anteriores y este informe.
