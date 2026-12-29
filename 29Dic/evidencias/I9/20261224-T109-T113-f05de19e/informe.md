# T109–T113 · revalidación funcional de preparación y guardas

Producto probado: `f05de19e5a4a2b39e024440b5bedca09864651fc`, árbol `962b6e64144ca5b7bf8752fd39b2e513580f071f`. Las pruebas se ejecutaron antes del commit sobre el mismo árbol de archivos y el commit selló exactamente esos contenidos. La compilación usa `dobles-m02` para los controles deterministas. El seam queda ausente de compilaciones ordinarias.

## Resultados por tarea

| Tarea | Evidencia y comando | Resultado de cierre funcional | Pendiente separado |
|---|---|---|---|
| T109 | `CARGO_BUILD_JOBS=1 cargo test --offline --locked --features dobles-m02 --test preparacion` | 3/3, código 0. Verifica preparación, digest, carga sin generación, no publicación de marca ante fallo y recuperación del catálogo. El `awk` portable ya está en este candidato. | No se declara el modelo listo por esas pruebas. Perfil efectivo de CPU/caché/secuencia y generación clínica dependen de activar el motor con calibración vigente. |
| T110 | Preparación 3/3 y `cargo test --lib app::recursos::pruebas` 13/13 en el mismo árbol. | Margen, preflight, límites, origen y condiciones de protección se prueban con entradas controladas y la práctica queda segura si no hay verificación. | El preflight actual del host fue rechazado. No se afirma aptitud operativa presente. |
| T111 | Suite `app::recursos::pruebas` 13/13. Revisión de `compose-host-sensores.yaml` y lectura observada en el despliegue aislado anterior de `67c5e244`. | Lecturas mínimas de sensores y cgroups, origen, secuencia y rechazo de datos inválidos están cubiertos. El despliegue anterior observó `memory.max`, `memory.swap.max=0`, eventos OOM y sensores dentro de cgroups. | Las cuotas de una nueva serie se deben volver a medir al desplegar su candidato. La suite de dobles no reemplaza esa lectura. |
| T112 | `cargo test --lib app::recursos::pruebas` 13/13 y `cargo test --lib app::planificacion::pruebas` 15/15. | Pérdida, lecturas repetidas/futuras/vencidas, umbrales, activo retenido, prioridad 503/429 y reapertura tras dos muestras quedan probados. | No se ejecutó carga real de Qwen ni perfil superior. |
| T113 | `cargo test --test router` 4/4 y las suites de preparación y `turnos` 1/1. | Estado disponible sin esperar al canal, causa de despacho bloqueado, ruta rápida segura y denegación contextual quedan probados. El endpoint operativo anterior reportó `calibracion_pendiente` y despacho cerrado. | Sin calibración vigente se conserva cerrado el despacho ordinario. |

## Comandos completos

```sh
CARGO_BUILD_JOBS=1 cargo test --offline --locked --features dobles-m02 --test preparacion
CARGO_BUILD_JOBS=1 cargo test --offline --locked --features dobles-m02 --test router
CARGO_BUILD_JOBS=1 cargo test --offline --locked --features dobles-m02 --lib app::recursos::pruebas
CARGO_BUILD_JOBS=1 cargo test --offline --locked --features dobles-m02 --lib app::planificacion::pruebas
CARGO_BUILD_JOBS=1 cargo test --offline --locked --features dobles-m02 --lib modules::entrevista::turnos::pruebas
```

Cada comando terminó con código 0. Logs completos y resultados están en [el expediente de T107](../../../../specs/002-optimizacion-recursos/evidencias/I9/20261224-T107-seam-integrado-f05de19e/pruebas).

## Revisión de alcance

T109 queda cerrado solo en configuración y fallos controlados, tal como delimita la fila de `tasks.md`. T110–T113 cierran las guardas y el estado funcional. Ninguno de estos cierres afirma entrevista contextual o evaluación con Qwen, calibración ordinaria, perfil nuevo efectivo, mejora de memoria/latencia/capacidad o SC-15.

T114 sigue abierto hasta repetir clon limpio, restauración y retorno completo en este candidato, incluida la versión revisada de `backend/tests/t114_retorno.rs`. T115 queda como contraste físico diferido. T116 espera T114.

Los SHA del informe, resultados, fuentes y evidencias referenciadas constan en `SHA256SUMS`.
