# Preparación de controles de I5

Código base `03f52d77d11fa15d807ec9fd38ecc9b5d8d77702`. El ensayo agregado de planificación tiene huella SHA-256 `bfce15cfc2b1f94d450aef4913a48de6f669ef44e69e9934e17ec4dc3f94c153` en `backend/tests/planificacion.rs`.

| Control | Prueba | Observado |
|---|---|---|
| T071 | Planificación con reloj controlado | 6 aprobadas. La espera conserva su cupo en el límite exacto, se retira después del límite y la siguiente espera conserva su orden. |
| T072 | Trabajadores y mensajes | 8 aprobadas. |
| T073 | Indisponibilidad y enrutador | 4 aprobadas y 2 omitidas por requerir el entorno externo. |
| T074 | Recuperación E22 | 6 aprobadas. |

Reproducir con `cargo test --offline --manifest-path backend/Cargo.toml --test planificacion --test trabajadores --test mensajes --test entrevista_indisponible --test router --test recuperacion_e22`. La suite de planificación se repitió después de añadir la prueba de holgura. Total de la revisión, 24 aprobadas y 2 omitidas.

Este expediente prepara la revalidación de I5. T070 requiere el cierre técnico de T069. Los controles conservan sus marcas pendientes hasta satisfacer sus dependencias y criterios.
