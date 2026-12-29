# I7: guardas, recursos y restauración con dobles

Candidato de código: `25e54999201a15bc5ed3f5b3d1e4a45f16591aac` (árbol `1341d08ac6387cb069eb71fa37c066b90853b8b3`). La copia aislada conservó los commits previos y el corpus C no fue modificado. El candidato contiene la protección integrada y los dos casos de sensor. Alcance: T105–T114 y T116; **este expediente es preparación funcional, no cierre de tareas**.

## Controles ejecutados

- Rust en Docker Linux sin red y con `CARGO_TARGET_DIR`/volumen dedicado: `cargo test --offline --locked --lib --test preparacion --test router --test recuperacion_e22 --test restauracion` — **42/42**: 23 unitarios, 3 de preparación, 8 de recuperación E22, 5 de restauración y 3 del router. Oráculo: sin fallos y salidas esperadas de cada doble. La suite incluye pérdida de sensores, muestras repetidas/futuras/vencidas, recuperación con dos lecturas válidas, preflight, SQLite ausente/restaurada, arranque protegido y continuidad de rutas seguras.
- Node: `node --test pruebas/capacidad/preflight-8g.test.ts pruebas/capacidad/recursos.test.ts` — **9/9**. Comprueba perfiles, cuota superior, margen, presión, energía, límites, contadores y fuentes inválidas.
- Compose estático — **9/9** variantes: default 8 GiB, perfiles 8/10/12/14/16/18/20 GiB y cuota superior 23552 MiB. Oráculo: suma, `mem_limit` igual a `memswap_limit` por servicio, inicializador presente y único puerto publicado `127.0.0.1:8080`.
- El coordinador repitió los dos casos de sensores en el candidato integrado `25e54999`: **2/2**. Esta repetición se registra como dato recibido del coordinador y no se suma a los 42 anteriores.

Los logs completos están en [`pruebas/`](../../../../specs/002-optimizacion-recursos/evidencias/I7/20261219-guardas-copia/pruebas); las entradas por ID, comandos, oráculos, resultados, artefactos y dependencias están en [`pruebas/resultados.json`](../../../../specs/002-optimizacion-recursos/evidencias/I7/20261219-guardas-copia/pruebas/resultados.json). El manifiesto fija revisión, protocolo y SHA-256 de fuentes y controles.

## Estado y reanudación

No se marca T105–T114 ni T116 en `tasks.md`: T105 consume T104, que sigue abierta; T114 consume T088, que sigue abierta además de T113; T116 consume T114. Se prepararon controles independientes para los sucesores y se dejan sus condiciones de reanudación por ID en resultados.json. Tras cerrar T104/T088 en el candidato vigente, repetir restauración/copia y los tres escenarios de T114, actualizar este expediente y cerrar solo las filas con sus dependencias satisfechas.

No se ejecutó `docker compose up --build`, Qwen real, la inspección física de cgroups/sensores ni mediciones de host; el equipo de prueba no aportó un perfil de campaña. La especificación permite dobles para la lógica de protección, por lo que esto no bloquea la entrega funcional con dobles. Los controles físicos opcionales siguen separados en T115 y requieren un host con margen verificado de 2 GiB además de la cuota elegida. El estado público mínimo y las rutas rápidas quedan cubiertos por pruebas de backend; el recorrido de navegador y el cotejo con las fuentes 4/4/6 deben repetirse cuando T088 esté listo.

C permanece sellado. No se alteraron los 146 IDs.
La rama principal avanzó después a 96d6aeab7187ca5686a357fbe873c091213938f5. Entre 25e54999 y ese HEAD, el diff tocó backend/src/app/planificacion.rs (T070) y archivos de evidencia/tasks; los archivos de recursos, router, Compose y restauración de este bloque no cambiaron. La suite aquí registrada no se volvió a ejecutar sobre 96d6; repetir la regresión de planificador que consume T112 en el HEAD vigente antes de marcar cierre.


Revalidación posterior en c63dc50c3d1c85be58eb83abc21c08ba322b5597: lib fuente 2/2 y router 3/3. Los controles de sensores y estado se repitieron tras T070; T114 y T116 permanecen en preparación hasta satisfacer T088, T113 y T114.