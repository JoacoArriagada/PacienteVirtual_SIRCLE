# T090 · contador parcial de copias en integridad de entrega

En `backend/src/modules/evaluacion/integridad.rs`, `detectar_observado` suma bytes de cadenas UTF-8 que se copian explícitamente al detectar acuses sin evento. Cada referencia ausente copia el identificador al conjunto de deduplicación, incluso si ya existe; una referencia nueva copia además su identificador y la clave al resultado. La cuenta usa la longitud en bytes de esas cadenas. Un acuse cuyo evento existe no produce esas copias.

`entregas::confirmar` pasa la observación de la petición a la función. El evento `copias_integridad_entrega` publica `bytes_copiados` y la cobertura `ids_y_claves_de_acuses_sin_evento`. El identificador de observación lo incorpora el mecanismo común de trazas. Con observador deshabilitado la función conserva el resultado funcional y no emite evento.

La señal cubre exclusivamente esas copias explícitas en el detector de integridad de la entrega. No mide otras copias en el detector, construcción de la instantánea, SQLite, serialización, IPC, entrevistas ni otras fases de evaluación. Por eso `copias_bytes` permanece `null` para el total por operación. Un cero del evento indica que no hubo esas copias en el detector, no que la operación carezca de copias.

## Control reproducible

Comando `cargo test --offline --locked --manifest-path backend/Cargo.toml cuenta_las_copias_de_identificadores_de_acuses_sin_evento --lib`. Se creó una base SQLite temporal en memoria con una clave de cinco bytes y un identificador de cuatro. El resultado esperado fue una incidencia y 13 bytes (dos copias del identificador y una de la clave); se observó ese valor. Al eliminar el acuse se esperaron y observaron cero incidencias y cero bytes. También se comprobó el mismo resultado funcional sin observador. La prueba pasó 1/1, 0 fallidas.

El primer intento de repetir la prueba después de añadir el caso cero falló antes de iniciar Cargo: el sandbox informó `Quota exceeded` al preparar el montaje de `.codex`. La repetición con acceso ampliado ejecutó el mismo comando y pasó. Se requiere observar y correlacionar esta señal en una serie corta antes de integrarla en el CSV de campaña; el control unitario no es una medición M.

## Revisión de fuentes

La base de producto es `7774fc8fe3e386bf955eb730e66d44507e214cba`. Los archivos modificados todavía no tienen commit propio:

- `backend/src/modules/evaluacion/integridad.rs` · SHA-256 `ab4c0483368cfcb18b55e9b5562f77c614ca256883d10bd398b89bed57c9e78f`.
- `backend/src/modules/evaluacion/entregas.rs` · SHA-256 `8cd5a1792389dc08f5c0b324d833209b1e204ac7861d8398a533111fd8004b7b`.
