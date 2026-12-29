# Seam de pruebas y recorrido HTTP combinado de T107

Fecha: 2026-12-24. SHA nuevo de candidato/pruebas: `f05de19e5a4a2b39e024440b5bedca09864651fc`. Árbol: `962b6e64144ca5b7bf8752fd39b2e513580f071f`. Las cinco suites corrieron antes del commit de código sobre exactamente ese árbol de archivos; `f05de19e` selló los mismos contenidos probados y no incorporó otros cambios de producto después de la ejecución.

## Aislamiento del seam

El seam se compila únicamente con `feature = "dobles-m02"`. Añade muestras sintéticas saludables, una pérdida de sensor inyectada sin avanzar el planificador, retención y fin acreditado de un permiso sintético, y lectura de pendientes. El campo de planificación de doble también queda tras el feature. Las compilaciones ordinarias no incluyen estos métodos, constructor de muestras ni estado adicional. El repo ya prohíbe combinar `dobles-m02` con compilación release.

No se configura `Supervisor` ni `Ollama`, no se arma ni habilita el doble HTTP y no se hace petición de inferencia. El permiso retenido es una ficha sintética del planificador para reservar el slot global. El test observa que la ruta protegida y la respuesta rápida no pueden llegar a generación porque el estado no tiene esos componentes.

## Suites ejecutadas

| Suite | Comando | Resultado |
|---|---|---:|
| Preparación | `CARGO_BUILD_JOBS=1 cargo test --offline --locked --features dobles-m02 --test preparacion` | 3/3 |
| Router | `CARGO_BUILD_JOBS=1 cargo test --offline --locked --features dobles-m02 --test router` | 4/4 |
| Recursos | `CARGO_BUILD_JOBS=1 cargo test --offline --locked --features dobles-m02 --lib app::recursos::pruebas` | 13/13 |
| Planificador | `CARGO_BUILD_JOBS=1 cargo test --offline --locked --features dobles-m02 --lib app::planificacion::pruebas` | 15/15 |
| Conversión HTTP | `CARGO_BUILD_JOBS=1 cargo test --offline --locked --features dobles-m02 --lib modules::entrevista::turnos::pruebas` | 1/1 |

Todas terminaron con código 0. Las salidas completas se guardan en `pruebas/`.

## Recorrido HTTP combinado

`proteccion_http_precede_a_429_con_cola_llena_y_retenida_activa` prepara intentos aislados para evitar conflictos de reserva. Retiene un permiso sintético, llena las dos plazas pendientes por HTTP y confirma `pendientes=2`. El seam invalida el sensor sin avanzar el planificador, de modo que la siguiente petición entra cuando coexisten la muestra inválida y la cola llena. Esa petición devuelve 503 `proteccion_activa`, nunca 429 `cola_saturada`. La admisión protegida drena ambas pendientes con 503.

Mientras el permiso sigue activo, `m02_doble_esperar_fin` agota el timeout. Una pregunta de la ruta rápida se guarda con 201 durante la protección. Una sola muestra válida conserva el 503. La segunda abre de nuevo la guarda. Con el permiso sintético todavía retenido, dos nuevas llamadas ocupan la cola y una tercera devuelve 429 `cola_saturada`, que demuestra la diferencia entre protección activa y cola llena. Solo `fin_acreditado` libera el permiso, tras lo cual las dos llamadas en espera pasan el planificador y fallan en la etapa de ejecución porque la fixture carece de Supervisor/Ollama. El error ya no lleva `proteccion_activa`.

## Alcance de tareas

| Tarea | Evidencia nueva o revalidada | Alcance que queda cubierto |
|---|---|---|
| T107 | `recursos::perder_la_fuente_durante_la_actividad_exige_dos_lecturas_para_reabrir` y `planificacion::la_proteccion_desaloja_pendientes_y_retiene_la_inferencia_activa` | Pérdida durante actividad, cierre del despacho, pendientes rechazados y permiso activo retenido. |
| T107 | `recursos::exige_dos_muestras_nuevas_y_no_renueva_una_lectura_repetida`, `recursos::una_fuente_ausente_futura_o_vencida_cierra_el_despacho` y `recursos::preflight_rechaza_muestras_futuras_y_vencidas` | Repetición, origen ausente, marca futura y lectura vencida no habilitan despacho; se requieren dos muestras nuevas. |
| T107 | `planificacion::la_proteccion_precede_a_la_saturacion_con_dos_pendientes`, `turnos::proteccion_precede_a_la_respuesta_de_saturacion` y `router::proteccion_http_precede_a_429_con_cola_llena_y_retenida_activa` | Cola llena y sensor inválido simultáneos: la petición HTTP recibe 503 antes de intentar saturación 429; con guarda abierta, el cupo agotado sí produce 429. |
| T107 | `router::arranque_sin_observador_preserva_la_ruta_segura_con_despacho_protegido` y `router::proteccion_http_precede_a_429_con_cola_llena_y_retenida_activa` | Respuesta contextual 503 y ruta rápida 201. La fixture no configura Supervisor/Ollama ni dispara inferencia. |
| T107 | `planificacion::la_guardia_reabre_con_activo_y_solo_acepta_reintento_con_cupo`, `recursos::perder_la_fuente_durante_la_actividad_exige_dos_lecturas_para_reabrir` y `router::proteccion_http_precede_a_429_con_cola_llena_y_retenida_activa` | Una lectura no basta; la segunda reabre la admisión. El permiso sintético se conserva hasta `fin_acreditado`; mientras siga ocupado, la cola se satura. |
| T109 | Suite de preparación y configuración controlada | Descarga/configuración simulada, digest, carga sin generación y rechazo seguro. No acredita perfil efectivo real ni Qwen. |
| T110 | Preparación y recursos | Decisiones de margen, cuotas y entradas controladas. Cuotas de Compose activas no se miden aquí. |
| T111 | Recursos | Lectura/validación de contadores, identidad, origen y valores inválidos. No es captura de sensores vivos por contenedor. |
| T112 | Recursos y planificador | Guardas por pérdida, repetición, vigencia, presión, umbrales, activo y dos muestras de recuperación. |
| T113 | Router y preparación | GET de estado, denegación de IA y ruta rápida durante protección con fixture. Calibración real sigue ausente. |
| T114 | Ninguna de estas suites cierra su recorrido completo | No se repitió clon/restauración completa ni todos los escenarios 4/4/6 y retorno a servicio sobre este SHA. El test nuevo tampoco prueba Qwen. |
| T115–T116 | No ejecutadas | Medición física/SC-07 pendientes; T116 no se cierra con esta evidencia aislada. |

T107 dispone ahora de evidencia explícita para las condiciones señaladas, aunque el tablero y su cierre siguen a cargo de integración. Los controles T109–T113 reciben evidencia parcial de sus componentes compartidos. No se marcaron tareas ni se modificó la matriz.

## Incidencias durante la construcción

La primera versión de la prueba no pudo formar dos pendientes porque la fixture reutilizaba una identidad y un intento, lo que activó idempotencia y conflictos de reserva. Se corrigió aislando ocho identidades e intentos. La prueba final dirigida y la suite router completa pasan. No queda una falla de la versión final.

## Huellas

`SHA256SUMS` incluye informes, resultados, cinco logs y las fuentes que definen el seam y la cobertura.
