# I5 · T081–T087 verificados en el candidato integrado

## Revisión y controles

La ejecución aislada usó `ff970e0a82f99035e1c86167a6f5930fd3fb6a8d`; el HEAD al generar el paquete fue `e59f8db253aa96f4d5c88479d46f13ec8c94805f`. Los commits posteriores de documentación no cambiaron las fuentes I5. Se verificaron **31/31 hashes** entre la copia de ejecución y el worktree. El informe de ejecución original está en [informe-ejecucion.md](informe-ejecucion.md), los comandos/resultados en `pruebas/`, y el cotejo de fuentes en [fuentes_sha256_ejecucion.json](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261220-T081-T087-dirigido-ff970e0a/fuentes_sha256_ejecucion.json).

| ID | Criterio acreditado | Resultado |
|---|---|---:|
| T081 | Saludo versionado/generación y control de hijo silencioso con cierre al vencer 5 s. | 9/9 workers + regresión 1/1 a 5,03 s |
| T082 | Reto correlacionado de un uso; cuatro identidades solo envían después de consumir autorización. | 9/9 workers |
| T083 | Preparación no genera; marca solo tras comprobar carga. | 1/1, 20 escenarios con dobles |
| T084 | EOF, ejecución incierta, reinicio y pérdida de SQLite retienen barrera hasta conciliación. | Incluido en 52/52 y recuperación E22 21/21 |
| T085 | Apagado suspende admisión y drena hasta fin acreditado. | Unitarios 14/14 + repetición exacta 1/1 |
| T086 | FIFO/cupo y precedencia 503 antes de 429; lecturas autorizadas continúan. | Planificación 10/10, router 3/3 y lectura 1/1 |
| T087 | Plazo, coste, renovación del Evaluador >30 s y toma perdida con dobles. | Recuperación E22 21/21 + planificador 14/14 |

La suite I5 dirigida pasó **52/52**; `cargo build --offline --locked --bin sircle` también pasó. El primer runner devolvió 127 porque `sh -lc` quitó Cargo del PATH; se conserva el log y el reintento con `sh -c` pasó. No se habilitó Qwen real.

## Estado de tareas

Tras cotejar la evidencia y confirmar dependencias, se marcaron T081–T087. T088 permanece abierta hasta repetir los dos recorridos de navegador sobre el candidato congelado; T089 permanece abierta hasta T088. El estado integrado se registra en [integracion.json](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261220-T081-T087-dirigido-ff970e0a/integracion.json). No se acredita calibración física ni los hitos SC-15/cupo.
