# Cobertura de guardas T107 en 67c5e244

Fecha: 2026-12-24. SHA de producto y pruebas: `67c5e2446b6560e57df0f4cdebc34bf095e75488`. Árbol del producto: `0d236e5b69fe101d16907ebbe0dc827b337e61c2`. Los commits posteriores del worktree solo añadieron expedientes I9. No hubo cambios en código de producto.

## Suites focales ejecutadas

| Comando | Esperado | Observado | Código |
|---|---:|---:|---:|
| `CARGO_BUILD_JOBS=1 cargo test --offline --locked --features dobles-m02 --lib app::recursos::pruebas` | 13 aprobadas | 13 aprobadas, 0 fallidas | 0 |
| `CARGO_BUILD_JOBS=1 cargo test --offline --locked --features dobles-m02 --lib app::planificacion::pruebas` | 15 aprobadas | 15 aprobadas, 0 fallidas | 0 |

Los logs completos están en `pruebas/recursos.log` y `pruebas/planificacion.log`. Las suites de preparación (3/3) y router (3/3) del mismo producto están en los expedientes `20261224-T107-preparacion-67c5` y `20261224-T107-router-67c5`.

## Trazabilidad de las condiciones T107

| Condición | Prueba ejecutada en 67c5 | Cobertura observada |
|---|---|---|
| Sensor perdido durante actividad | `recursos::perder_la_fuente_durante_la_actividad_exige_dos_lecturas_para_reabrir`; `planificacion::la_proteccion_desaloja_pendientes_y_retiene_la_inferencia_activa` | La guarda cierra al perder una lectura; deniega esperas y mantiene la inferencia activa sin autorizarla hasta acreditar el fin. |
| Muestra repetida, futura o vencida | `recursos::exige_dos_muestras_nuevas_y_no_renueva_una_lectura_repetida`; `recursos::una_fuente_ausente_futura_o_vencida_cierra_el_despacho`; `recursos::preflight_rechaza_muestras_futuras_y_vencidas` | Las muestras inválidas no abren la guarda y la recuperación empieza con dos lecturas nuevas y recientes. |
| Saturación y prioridad de protección | `planificacion::la_proteccion_precede_a_la_saturacion_con_dos_pendientes` | Con dos pendientes, el motor saturado produce rechazo de saturación; al pasar a protegido, el rechazo siguiente es protección. |
| Continuidad segura sin IA | `router::arranque_sin_observador_preserva_la_ruta_segura_con_despacho_protegido`; pruebas de `preparacion` | La pregunta contextual devuelve 503, una pregunta rápida persiste con 201 y el estado conserva despacho deshabilitado. El test de preparación no publica marca con carga inválida. |
| Reapertura tras dos lecturas | `planificacion::la_guardia_reabre_con_activo_y_solo_acepta_reintento_con_cupo`; pruebas de `recursos` | Una lectura válida no basta. La segunda permite reingreso cuando se liberó el permiso y todavía se aplica el límite de cupos. |
| Conversión de errores a HTTP | `modules::entrevista::turnos::pruebas::proteccion_precede_a_la_respuesta_de_saturacion` está en el candidato y comprueba 503 para protección y 429 para saturación. | Este filtro no se ejecutó en esta revalidación. El router sí ejecutó la respuesta 503 durante protección, mientras la precedencia a cola llena se comprobó en `planificacion`. |

## Estado de cobertura

Las pruebas ejecutadas cubren los estados deterministas de sensor, muestra, permiso y cola, además de la ruta HTTP segura durante protección. Hay una brecha limitada para declarar la cláusula HTTP completa de T107: no se ejecutó la prueba de `turnos::pruebas` que convierte ambos rechazos a 503/429 y no existe una prueba HTTP que mantenga la cola llena al mismo tiempo que activa protección. La cobertura actual sí demuestra precedencia en la cola y respuestas mapeadas en fuentes separadas, pero no una petición HTTP integrada bajo saturación. Reanudar con el filtro `CARGO_BUILD_JOBS=1 cargo test --offline --locked --features dobles-m02 --lib modules::entrevista::turnos::pruebas` y decidir si la puerta exige añadir esa prueba de integración. No se modificó `tasks.md` ni se cerró T107.

## Huellas

`SHA256SUMS` verifica los informes, logs y fuentes que fijan estas pruebas.
