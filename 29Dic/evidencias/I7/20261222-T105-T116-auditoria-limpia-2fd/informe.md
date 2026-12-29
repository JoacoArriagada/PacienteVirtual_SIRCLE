# I7 · auditoría funcional T105–T114 y T116 · 22 dic 2026

## Alcance

Se actualizó este expediente el 22 dic 2026 para el candidato `2fd35868ec2e1490220b9ce17950930320db37b9`. B01–B08 se capturaron el 21 dic en una exportación temporal limpia y filtrada que contiene solo `backend`, `datos`, Compose, perfiles, sondas de capacidad, `inferencia` y la configuración frontend. El control integrado nuevo de T114 se ejecutó el 22 dic en el candidato limpio con una prueba añadida. No se extrajo ni leyó `C`. Las pruebas usan SQLite temporal, servidores dobles y entradas controladas. No se inició Compose, no se cargó el modelo y no se invocó Qwen real.

El árbol compartido tenía cambios sin confirmar. Para atribuir los resultados al SHA pedido, el bloque principal se ejecutó sobre la exportación de Git del commit. La huella SHA-256 de esa exportación filtrada y las fuentes relevantes constan en [resultados.json](../../../../specs/002-optimizacion-recursos/evidencias/I7/20261222-T105-T116-auditoria-limpia-2fd/resultados.json). El primer intento de compilar en un `CARGO_TARGET_DIR` nuevo bajo `/tmp` terminó antes de ejecutar pruebas por `Disk quota exceeded`; se eliminó solo ese directorio temporal y se repitió la misma suite usando la caché Cargo existente. La repetición pasó 33/33.

## Resultado por tarea

| Tarea | Controles y resultado | Límite / reanudación |
|---|---|---|
| T105 | Se fijó como revisión observada `2fd3586`, perfil comparativo de 8 GiB y protocolo de arranque con separación de Compose, vista usable, verificación del motor, carga, caché y primera respuesta contextual. | No se midió arranque. T104 sigue abierta. El preflight físico previo rechazó Compose inaccesible, disco sin verificar y 9,82 GiB disponibles frente a 10 GiB mínimos. Reanudar en un host Linux con Docker verificable, disco dimensionado y ≥10 GiB disponibles más consumos adicionales declarados. |
| T106 | Las dos suites Node pasaron; `app::recursos` pasó 13/13. Se cubren siete perfiles, cuota superior, fuentes incompletas, presión, swap/OOM, temperatura, energía, antigüedad y reapertura tras dos muestras. | Preparación reutilizable; depende de T105. No acredita sensores ni decisión física. |
| T107 | `preparacion` 3/3, `router` 3/3, `recuperacion_e22` 22/22, `app::recursos` 13/13 y `app::planificacion` 14/14. La preparación ejecuta 20 variantes del shell con utilidades dobles, incluido fallo de digest antes de carga. | Preparación con reloj/dobles; depende de T105. Repetir después de fijar T105. |
| T108 | Ocho configuraciones Compose (default y perfiles 8/10/12/14/16/18/20 GiB) pasaron el oráculo: suma, cuota de backend/motor, `mem_limit == memswap_limit`, volúmenes, inicializador y único puerto loopback. | No se levantaron servicios ni se midió cuota efectiva. Depende de T106/T107. |
| T109 | `sh -n` y `node --check` pasaron; la prueba de preparación con doble aceptó carga vacía solo con digest exacto y marca `done_reason=load`, respuesta vacía y cero tokens. El script limita a tres intentos. | Sin registro público real, configuración Nginx dentro de imagen ni lectura efectiva de cola/caché/CPU. Repetir en revisión integrada después de T108. |
| T110 | La preparación y `app::recursos` prueban cuota, margen, disco SQLite, swap/OOM, presión, temperatura, energía, instancias y lecturas vencidas/futuras. | No se verificaron Docker, VM, RAM ni cargas del host en vivo. La precondición física falló como consta arriba; no declarar motor disponible. Depende de T109. |
| T111 | Compose resolvió el overlay de sensores; cuatro rutas se declararon de solo lectura y no hay socket Docker montado. La prueba de contadores exige instancia, `no-store`, tipo, longitud y cuerpo exactos. | Los valores/orígenes no se contrastaron con sensores del anfitrión; la configuración usada por el overlay fue ficticia. Depende de T110. |
| T112 | `app::planificacion` pasó 14/14 y los tests de recursos/reintentos pasaron. Se comprueban protección antes de saturación, retención del activo, dos muestras nuevas y reingreso solo con cupo. | Reloj y lecturas simuladas; no demuestra vigilancia física a 1 s ni umbrales medidos en host. Depende de T111. |
| T113 | `router` pasó 3/3: estado sin motor, pérdida/retorno de SQLite, 503 contextual y respuesta rápida 201 durante protección. Los unitarios de calibración incluidos en `--lib` también pasaron. | Sin Chromium disponible, no se repitió interfaz de estado ni todas las operaciones seguras en navegador. Depende de T112. |
| T114 | B01–B04 y B08 aportan restauración 5/5, flujo sin motor, pruebas de evaluación/publicación con doble y fuentes 4/4/6. El nuevo `t114_retorno` pasó 1/1 en una exportación limpia del candidato: deja cero evaluaciones durante la caída, conserva operación rápida/lectura, simula la entrada manual, reactiva con docente y confirma una sola evaluación, revisión, traza y acuse al volver el doble. | La caída a manual se representa con una actualización controlada de SQLite; no se esperan los plazos automáticos ni se prueba una caída física. El test integrado de doble no usa Qwen. No se repitieron guiones Chromium: `SIRCLE_CHROMIUM` no está configurado y no hay navegador instalado en rutas habituales. T100–T102 siguen abiertas; depende de T113 y T088, que está cerrado. |
| T116 | Los controles de configuración, guardas, restauración y degradación aportan preparación reutilizable para EV13/EV15. | No cerrar puerta: T105–T114 siguen condicionadas por T104→T103→T102 y por sus dependencias en cadena. T116 espera T114. No se editó `tasks.md` ni `matriz.csv`. |

## Comandos ejecutados

El bloque Rust se ejecutó en la exportación limpia con `--offline --locked --features dobles-m02`:

```text
cargo test --test preparacion --test recuperacion_e22 --test router --test restauracion  → 33/33
cargo test --lib                                                                         → 46/46
cargo test --test entrevista_indisponible                                                → 1 passed, 2 ignored
cargo test --test agente_evaluador                                                      → 18 passed, 2 ignored
node --test pruebas/capacidad/preflight-8g.test.ts pruebas/capacidad/recursos.test.ts   → 2 archivos passed
python3 verificar_compose.py --root <copia-limpia>                                      → 8/8 y overlay
python3 verificar_fuentes.py --root <copia-limpia> --bin <binario-local>               → 14 fuentes, 4/4/6
sh -n inferencia/preparar.sh && node --check inferencia/recursos.mjs                  → correcto
```

La guía pide repetir las secciones 3–5 en clon limpio y usa `navegador_m02` para los guiones. La auditoría I7 anterior registró 1/1 con navegador y doble durante integración; se conserva como preparación reutilizable, no como repetición limpia aquí.

## Repetición y T114 · 22 dic

El test dirigido anterior `catalogo_rapido_y_operaciones_seguras_continuan_sin_motor` se volvió a correr hoy y pasó 1/1. La repetición de la suite amplia en el sandbox pasó `preparacion` 3/3, pero `recuperacion_e22` obtuvo 6/23: los otros 17 casos fallaron al abrir `TcpListener` con `PermissionDenied: Operation not permitted`. La repetición de unitarios pasó 45/47 por la misma restricción en dos casos. Estos resultados actuales se registran aparte de los pases 33/33 y 46/46 del 21 dic; no se atribuye al código un bloqueo del socket del sandbox.

El nuevo test [backend/tests/t114_retorno.rs](../../../../backend/tests/t114_retorno.rs) se documenta en [T114 · retorno con doble](t114-retorno.md). Pasó 1/1 con un doble local, tanto en el worktree como en una exportación limpia del SHA 2fd a la que se agregó solo el test. La ejecución normal del sandbox falló al bindear loopback y se volvió a ejecutar con autorización local. El flujo deja explícito el límite: el paso a manual se simula en SQLite, no se espera el temporizador de producción. El control demuestra la reactivación docente y una sola evaluación al retornar el doble; sigue siendo una prueba funcional sintética, sin Qwen real ni Compose.

## Preflight físico anterior

El comando ya registrado fue:

```text
node pruebas/capacidad/preflight-8g.ts $PWD m02-audit bateria 0 1024
```

Expectativa: Docker accesible, disco verificable y al menos 10 GiB disponibles para cuota de 8 GiB y margen de 2 GiB. Resultado: código 2, `docker_cgroup_o_limites`, `disco` y `margen_de_ram`; Docker no accesible, disco no verificado, memoria disponible `10541977600` bytes (~9,82 GiB), menor que `10737418240` bytes (10 GiB). Causa: el host de ejecución no satisface la precondición del perfil. Reanudar solo con Docker/cgroups verificables, espacio real requerido para imágenes/modelo/base/respaldo y memoria suficiente más consumos adicionales. Referencia: [resultados del preflight anterior](../../../../specs/002-optimizacion-recursos/evidencias/I7/20261221-auditoria/pruebas/resultados.json).

La secuencia concreta de pruebas, oráculos, estados, fuentes y huellas está en [resultados.json](../../../../specs/002-optimizacion-recursos/evidencias/I7/20261222-T105-T116-auditoria-limpia-2fd/resultados.json); el resumen de perfiles está en [perfiles.csv](../../../../specs/002-optimizacion-recursos/evidencias/I7/20261222-T105-T116-auditoria-limpia-2fd/perfiles.csv). El recorrido integrado y la repetición actual están descritos en [T114 · retorno con doble](t114-retorno.md). La limitación de red local que afectó una repetición no escalada también consta allí. `SHA256SUMS` cubre este expediente.
