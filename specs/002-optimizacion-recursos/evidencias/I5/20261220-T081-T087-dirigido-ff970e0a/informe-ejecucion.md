# I5 · revisión T081–T089

La repetición Rust se ejecutó sobre el código de `feature/prototipo` en el commit `ff970e0a82f99035e1c86167a6f5930fd3fb6a8d`. El HEAD actual al consolidar el expediente es `e59f8db253aa96f4d5c88479d46f13ec8c94805f`; los commits posteriores del alcance revisado solo añaden evidencia/docs y tareas, sin cambiar fuentes I5. La prueba usó copia aislada `_tmp_m02_a_i5_0d2091a8` dentro de la raíz para que Docker aceptara el bind; se retiró tras copiar logs. Los SHA-256 de bytes de las 31 fuentes de control y la comparación con el checkout están en `fuentes_sha256_ejecucion.json`.

Estado vigente de M02: **83/129** tareas funcionales marcadas; **T081** sigue siendo la única lista y T082–T089 están bloqueadas en cadena. Este agente no cambió tasks.md.

## Resultados dirigidos

- **T081 saludo de 5 s:** 1/1, 5.03 s. Un hijo Unix silencioso no emitió `Inicio`; el método devolvió el error esperado y la comprobación de PID no encontró el hijo después de `kill_on_drop`.
- **Suite I5:** **52/52** (mensajes 4, planificación 10, recuperación E22 21, router 3, trabajadores 9, reenvíos 5). Incluye reto único/duplicado, cancelación y EOF, 503 antes de 429, pérdida de SQLite y reinicio con barrera, renovación del Evaluador >30 s y pérdida de toma.
- **T083 preparación sin generación:** 1/1, 20 escenarios con dobles.
- **Planificador unitario:** 14/14. **Carril de lectura autorizado:** 1/1. **T085 drenaje exacto:** 1/1. `cargo build --offline --locked --bin sircle`: PASS.

La primera invocación en el bind autorizado usó `sh -lc`, que quitó el PATH de Cargo y dio 127 para los controles; se conserva ese log. El reintento corrigió a `sh -c` y añadió `/usr/local/cargo/bin`, con todos los controles Rust en 0.

## Pendiente por ID

| ID | Evidencia disponible | Estado |
|---|---|---|
| T081 | 9/9 workers y control nuevo de saludo/PID, más suite 52/52 | Lista para que el principal integre/evalúe; no marqué la fila |
| T082 | 9/9 workers: reto unívoco, permiso consumido, cuatro identidades | Bloqueada por T081 |
| T083 | 1/1 preparación, 20 escenarios; script/config con hashes actuales | Bloqueada por T081–T082 |
| T084 | EOF, incertidumbre, reinicio/SQLite dentro de 52/52 | Bloqueada por T081–T083 |
| T085 | unitarios 14/14 + repetición exacta de drenaje 1/1 | Bloqueada por T081–T084 |
| T086 | planificación 10/10 y router 3/3; precedencia 503/429 | Bloqueada por T081–T085 |
| T087 | recuperación 21/21, incluye toma >30 s/renovación y pérdida de toma | Bloqueada por T086 y dependencias anteriores; motor real corresponde a T121 |
| T088 | sólo antecedente heredado de navegador 1/1; no repetido en este turno | Bloqueada por T087; requiere Node, frontend compilado y `SIRCLE_CHROMIUM` para `#[ignore]` |
| T089 | puerta no ejecutada | Abierta hasta T081–T088 y sus dependencias |

T088 se reanuda configurando Node, frontend y Chromium y ejecutando los dos recorridos (chat y recorrido docente) sobre el candidato fijado, con JSON/capturas. No se ejecutó Qwen real ni se usó C. `SHA256SUMS` cubre los logs y artefactos incluidos.
