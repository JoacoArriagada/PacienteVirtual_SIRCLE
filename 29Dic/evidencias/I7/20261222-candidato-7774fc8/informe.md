# I7 · protección funcional, restauración y retorno

## Revisión y pruebas

El candidato funcional es `7774fc8fe3e386bf955eb730e66d44507e214cba`. La suite completa del backend pasó en worktree limpio: 39 suites, 214 aprobadas, cero fallidas y 11 ignoradas. No se inició Qwen ni Compose. El detalle de comandos y reanudación por cuota queda en [resultados I6](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261222-candidato-7774fc8/pruebas/resultados.json).

Los controles de perfiles y Compose se reutilizan del [análisis limpio 2fd](../20261222-T105-T116-auditoria-limpia-2fd/informe.md). Se compararon los archivos de Compose, perfiles, configuración de inferencia, scripts de preparación y sensores: no cambian en `7774fc8`. Las diferencias a `calibracion.rs` y `planificacion.rs` añaden casos en módulos de prueba, sin cambiar las guardas de producto. Se mantiene el límite del informe de origen: sin medición de cuotas efectivas ni arranque físico.

## Alcance por tarea

| Tarea | Resultado utilizable |
|---|---|
| T105 | Revisión fijada y protocolo 8 GiB con etapas separadas. La medición de arranque y primera respuesta queda diferida: el preflight rechazó el host. |
| T106 | Siete repartos, opción superior, suma, presión, swap/OOM, origen, secuencia y edades de sensores pasan con entradas sintéticas. |
| T107 | Preparación, base ausente, digest, salud, protección con cola y retorno se comprueban en Rust con dobles. |
| T108 | Compose por defecto y los siete perfiles pasan 8/8; overlay de sensores válido, sin iniciar servicios. El único puerto publicado es loopback. |
| T109 | Tres intentos, digest, descarga pública, carga vacía y red interna se verifican por configuración, shell y dobles. La disponibilidad efectiva de un motor real queda pendiente. |
| T110 | Los bloqueos funcionales por margen, cuota, presión, swap y falta de verificación pasan con datos controlados. Docker/cgroups del host real no son legibles. |
| T111 | Lecturas acotadas, origen, identidad, secuencia y rechazo de datos faltantes/falsos se prueban con dobles; no se afirma telemetría real del host. |
| T112 | Umbral y reingreso tras muestras válidas, 503 antes de 429 y conservación de la barrera se ejercitan en los unitarios y E22. |
| T113 | Salud no espera al canal; consulta/rápida seguras permanecen disponibles durante caída e IA queda bloqueada. |
| T114 | En `t114_retorno`, la suite limpia confirma caída, consulta/rápida, cero evaluación, reactivación y una sola evaluación/revisión/traza/acuso. Una sonda de secuencia independiente sobre el mismo SHA amplía la ventana degradada con medición, registro en ficha, apunte, entrega y cierre del post; pasó 1/1. El harness, su hash y el comando están en `pruebas/t114-secuencia-degradada.rs` y `resultados.json`. La transición a manual se prepara en SQLite de ensayo; no se atribuye al umbral automático. La suite cubre aparte los bordes 480/240 y restauración 5/5. |
| T116 | La puerta funcional EV13/EV15 queda respaldada por guardas, configuración, copia/restauración 5/5 y retorno con doble. El cierre no acredita el contraste físico opcional de T115. |

Las fuentes 4/4/6 y los perfiles 8/8 están en el expediente reutilizado. La suite completa en `7774fc8` confirma la revisión actual y contiene todas las pruebas Rust, incluidas las nuevas de retorno, sobrepresupuesto y restauración.

## Resultado físico y condición de reanudación

El preflight requirió 10 GiB disponibles para el perfil de 8 GiB más margen; observó 9,82 GiB. También faltó acceso verificable a Docker/cgroups y al espacio de almacenamiento. Por eso no se midieron arranque frío/repetido, primera respuesta contextual, cuotas efectivas ni Qwen. T115 permanece opcional y sin marca; para activarlo se requiere un host Linux con Docker/cgroups legibles, disco verificado y el margen de memoria necesario.

No se abre C ni se consultan originales sellados. Ningún resultado de dobles se presenta como perfil real o mejora de capacidad.
