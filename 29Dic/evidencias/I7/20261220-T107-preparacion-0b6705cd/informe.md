# T107 · Preparación de preflight, protección y recuperación

Revisión de candidato: `0b6705cde293d20e074447b09866fd460a6bf5e0` en `feature/prototipo`. Alcance preparatorio con dobles, `rust:1.100-bookworm`, Cargo offline y `CARGO_TARGET_DIR` aislado. No se activó Compose, Qwen ni el observador físico.

## Controles ejecutados

| ID | Control | Resultado | Log |
|---|---|---:|---|
| T107 | Preflight de preparación | 1/1; 20 escenarios simulados, incluido digest discordante antes de cargar | [preparacion.log](../../../../specs/002-optimizacion-recursos/evidencias/I7/20261220-T107-preparacion-0b6705cd/pruebas/preparacion.log) |
| T107 | Guarda de recursos | 8/8; origen de sensor, pérdida, repetición, lectura futura/vencida, presión, temperatura, margen, instancia y contadores | [guarda-recursos.log](../../../../specs/002-optimizacion-recursos/evidencias/I7/20261220-T107-preparacion-0b6705cd/pruebas/guarda-recursos.log) |
| T107 | Protección frente a cola llena | 1/1; protección precede saturación con dos pendientes | [precedencia-proteccion.log](../../../../specs/002-optimizacion-recursos/evidencias/I7/20261220-T107-preparacion-0b6705cd/pruebas/precedencia-proteccion.log) |
| T107 | Ruta ordinaria y pérdida de SQLite | 3/3; salud, pérdida/restauración de base, 503 contextual y respuesta rápida durante protección | [router.log](../../../../specs/002-optimizacion-recursos/evidencias/I7/20261220-T107-preparacion-0b6705cd/pruebas/router.log) |
| T107 | Recuperación con activo | 1/1; retiene activo, espera dos muestras y admite reintento cuando hay cupo | [recuperacion-cupo.log](../../../../specs/002-optimizacion-recursos/evidencias/I7/20261220-T107-preparacion-0b6705cd/pruebas/recuperacion-cupo.log) |

Total dirigido T107: **14/14**. El caso de digest requiere que el modelo no publique marca ni ejecute generación cuando la huella no coincide. El expediente enlaza comandos, oráculo y resultado en [resultados.json](../../../../specs/002-optimizacion-recursos/evidencias/I7/20261220-T107-preparacion-0b6705cd/pruebas/resultados.json); el manifiesto fija el candidato y la configuración de prueba.

## Dependencia y reanudación

T107 permanece abierta: depende de T105, que a su vez espera T104. Cuando T105 esté acreditada en el candidato vigente, repetir el bloque contra esa revisión y cerrar T107 solo si se mantienen arranque ordinario, salud no bloqueante, SQLite ausente, digest inválido, pérdida y recuperación de sensores, precedencia 503/429 y cupo. El drenaje del permiso activo se registra por separado en [T085](../../I5/20261220-T085-preparacion-0b6705cd/informe.md); T085 sigue esperando T084.

No se consumió el corpus C ni se alteraron los 146 IDs.
