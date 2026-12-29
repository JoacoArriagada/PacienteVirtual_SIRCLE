# Auditoría funcional I7 y CHK090 · 21 dic 2026

## Alcance y revisión

Base observada al comenzar: `de5436e193d1d2aaf1ce0f07b023db7e3408afac`. Durante la auditoría se integró la instrumentación T090 en `2fd35868ec2e1490220b9ce17950930320db37b9`; el árbol siguió modificado, por lo que ninguno de estos SHAs identifica una revisión limpia de cierre. Los resultados son controles dirigidos sobre dobles, configuración y datos temporales. No se modificaron `tasks.md` ni la matriz central.

Se verificaron los perfiles declarados, guardas con entradas controladas, restauración en copia, las rutas de navegador con doble y la reserva pública. La ejecución de `preflight-8g.ts` rechazó la preparación física. No se levantó Compose ni se inició Qwen real.

## Resultados I7

| ID | Control realizado | Resultado y alcance |
|---|---|---|
| T105 | Preflight de 8 GiB en el anfitrión | **Medición física diferida.** Con régimen de batería el preflight rechazó antes del despliegue: Docker no accesible, disco no verificable y memoria disponible inferior a cuota de 8 GiB más margen obligatorio de 2 GiB. Se conserva el control negativo; no se intentó arrancar contenedores. La revisión/protocolo deben quedar fijados sobre el próximo commit limpio para el cierre funcional. |
| T106 | `preflight-8g.test.ts` y `recursos.test.ts` | Ambos archivos pasaron. Cubren perfiles 8–20 GiB, suma de cuotas, VM/host/disco, presión, swap, OOM, energía, fuentes ausentes o inválidas, origen y lecturas futuras/vencidas. |
| T107 | `preparacion.rs`, `router.rs`, unidades de `recursos.rs` y `planificacion.rs` | Pasaron los controles con dobles. Incluyen pérdida de base, arranque sin observador, bloqueo del canal IA, 503, cola llena, sensor ausente/repetido, reapertura tras dos muestras válidas y conservación del activo. Una prueba unitaria de planificación intentó loopback y fue bloqueada por el sandbox; tras ejecutarla con permiso ampliado, el grupo completo pasó 14/14. |
| T108 | `docker compose --env-file perfiles/<perfil>.env config --quiet` | 7/7 perfiles (8, 10, 12, 14, 16, 18 y 20 GiB) aceptados. Solo se resolvió configuración; no se iniciaron servicios ni se acreditaron cuotas efectivas. |
| T109 | Prueba `preparacion.rs` y guiones de configuración | La prueba con dobles comprueba digest, fallo de preparación y carga sin generación; `preparacion` pasó 3/3. La configuración efectiva del motor y la descarga pública siguen pendientes de equipo apto. |
| T110 | Preflight y casos controlados de preparación | Los casos de cuota, margen, swap, OOM, disco y sensor inválidos pasan en el doble. El preflight real rechazó este anfitrión; no se afirma protección física observada. |
| T111 | Orígenes de lectura y montajes de sensores | Las pruebas verifican ruta exacta, origen y solo lectura, además de respuestas remotas identificadas. No se cotejó la cuota ni los sensores reales de contenedores; Docker local no está disponible. |
| T112 | Guardas de recursos y planificador | `recursos.rs` pasó 13/13 y `planificacion.rs` 14/14. Se comprobó umbral de cuota, presión consecutiva, puerta térmica, lecturas futuras/vencidas, pérdida y repetición, dos muestras para reabrir, prioridad 503 sobre saturación y preservación de una operación activa. |
| T113 | `router.rs` y recorrido de navegador M02 | `router` pasó 3/3 y el recorrido con doble pasó 1/1. La API distingue base, modelo y despacho y mantiene rutas rápidas seguras durante protección; la calibración física continúa condicionada por T087 y el preflight. |
| T114 | Restauración, protección y recorrido docente con doble | `restauracion.rs` pasó 5/5; `router.rs` pasó 3/3; `navegador_m02` pasó 1/1, ejecutando los guiones rápido/contextual y devolución con doble, dos bases independientes y tres despachos autorizados. La prueba CHK090 de navegador también pasó en una base temporal. Falta repetir desde clon limpio del candidato ya integrado; por ello esto es revalidación preparatoria, no cierre T114. |
| T115 | Arranque y contraste físico de Compose | **No ejecutado.** Hito experimental opcional; presupuesto efectivo, coste del observador, Qwen y perfiles extra quedan pendientes. |
| T116 | Puerta I7 | Preparación funcional amplia, pero **no marcar** hasta cerrar T104, fijar T105, completar T114 desde clon limpio y enlazar evidencias en matriz/índice. Mantener pendientes las comprobaciones físicas asignadas a T115. |

## CHK090 / preparación de T143

Se compiló `frontend/dist` con Node 24. El paquete resultante contiene 86 archivos y 806.274 bytes. Un escaneo de los ocho testigos sintéticos de `frontend/tests/fixtures/reserva-publica.json` encontró cero coincidencias y ningún archivo fuera de las extensiones públicas permitidas.

En el navegador, `frontend/tests/reserva_publica.test.ts` pasó con una base temporal y loopback: 86 archivos comprobados, 119 respuestas API revisadas en tres fases (antes del pre, atención y antes de publicar) y cero coincidencias. `backend/tests/autorizacion.rs`, `observabilidad.rs` y `visibilidad.rs` pasaron 7/7: aislamiento por titular, proyección por fase y saneamiento de observaciones. No se guardaron bases ni cuerpos de respuesta; el expediente conserva solo conteos.

Este resultado complementa el escaneo frontend anterior, pero sigue siendo preparación para T143. Falta su dependencia T142 sobre el candidato funcional limpio y la consolidación de sus otros controles. No se inspeccionó el material ciego C ni se tocaron sus originales.

## Fallos y reanudación

| Comando/control | Expectativa | Resultado | Causa | Reanudación |
|---|---|---|---|---|
| `cargo test ...` lanzado desde la raíz | Encontrar el manifiesto Cargo | Código 101: no existe `Cargo.toml` en la raíz | El crate vive en `backend/` | Repetir desde `backend/`; suites relacionadas pasaron. |
| `cargo test --features dobles-m02 --lib app::planificacion` sin permiso ampliado | 14/14 pruebas | 13 pasaron; una devolvió `PermissionDenied` al enlazar loopback | Restricción del sandbox, no fallo de oráculo | Prueba aislada y suite completa repetidas con permiso ampliado; 14/14. |
| Preflight de 8 GiB con argumento `batería` | Aceptar el modo energético | Código 2 con uso del comando | CLI espera el valor ASCII `bateria` | Se repitió con `bateria`; el control se ejecutó y rechazó el entorno por causas físicas registradas. |
| Preflight de 8 GiB en régimen `red` | Acreditar Docker, disco, margen y red | Rechazado: Docker no accesible, disco no verificable y anfitrión sin alimentación de red | Docker local no respondió; host en batería | Reanudar solo con Docker local verificable, margen ≥10 GiB más memoria adicional y energía/margen en condiciones. |
| Preflight de 8 GiB en régimen `bateria` | Acreditar Docker, disco y RAM ≥10 GiB | Rechazado: Docker no accesible, disco no verificable y RAM disponible <10 GiB | Docker no responde y la muestra disponible fue ~9,82 GiB | No arrancar carga; repetir preflight en host apto y con margen comprobado. |

La matriz completa de comandos, códigos, conteos, preflight y condiciones está en [resultados.json](../../../../specs/002-optimizacion-recursos/evidencias/I7/20261221-auditoria/pruebas/resultados.json). El preflight de campo se invocó con un mínimo de disco diagnóstico de 1.024 MiB; no es una reserva suficiente para imágenes, pesos, SQLite y respaldo ni permite aceptar el perfil. La compilación y la corrida se hicieron con fixtures y dobles; no constituyen evidencia de Qwen real, capacidad, ahorro de RAM ni cuotas efectivas.
