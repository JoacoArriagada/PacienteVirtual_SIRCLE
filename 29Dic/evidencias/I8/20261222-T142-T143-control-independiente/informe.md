# I8 · controles independientes para T142/T143 · 22 dic 2026

**Estado de cierre:** CHK090 y el escaneo público pasan en `7774fc8`; T142 permanece abierta y T143 no se marca porque depende de T142.

## Resultado

Este expediente añade controles funcionales de E12/E22 y CHK090 y un escaneo renovado del paquete público. La suite completa del clon limpio `7774fc8fe3e386bf955eb730e66d44507e214cba` pasó **39 suites, 214 aprobadas, 0 fallidas y 11 ignoradas**, con `TMPDIR` dentro del workspace. El resumen central con comando, SHA y condiciones está en [resultados de la suite limpia](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261222-candidato-7774fc8/pruebas/resultados.json). Los SHA-256 de las seis fuentes de prueba, fixture y build usados en este suplemento coinciden byte a byte con ese commit. El árbol compartido tenía cambios documentales y de evidencia al inspeccionarlo; la suite limpia central está fijada al commit.

## Controles que pasaron

- `cargo test --offline --locked --manifest-path backend/Cargo.toml --features dobles-m02 --test entregas --test turnos_reenvio --test recuperacion_e22`: **30/30** en el worktree compartido (entregas 2/2, reenvíos E12 5/5 y recuperación E22 23/23). Incluye la prueba de reversión T100. Se usaron dobles, sockets loopback locales y SQLite temporal.
- CHK090 focal (`chk090_busca_los_ocho_testigos_en_entrada_salida_traza_y_registros`): **1/1**. Ocho testigos sintéticos enviados por la ruta denegada; se observaron cinco respuestas API y 55 eventos, con cero coincidencias no autorizadas. El estudiante recibe 403 y el docente 200; el testigo autorizado de traza aparece y los siete restantes no. La salida conserva conteos y no copia los testigos.
- `node --check` pasó para `verificar-recorrido-modulo01.mjs`, `verificar-chat-integrado.mjs` y `controles-entrevista-m02.mjs` (**3/3**).
- Sobre el worktree fijado a `7774fc8` se ejecutaron `node frontend/scripts/build.mjs` y el escáner: paquete de **86 archivos / 806274 bytes**, ocho testigos sintéticos, cero coincidencias y cero archivos `.sqlite`, `.db`, `.csv`, `.tsv` o `.md`. El manifiesto se generó de nuevo desde esa salida y fija SHA-256 por ruta. Node fue `v22.23.4`; la herramienta de escaneo usa solo Node y no requiere navegador.

## Recorrido de navegador y vigencia

El [recorrido T120](../20261220-T120-fd41f4e/informe.md) pasó 1/1 sobre `fd41f4e`, con Node 24.24.0 y Chromium 156.0.8078.80. Sus checksums pasan y los blobs de sus dos guiones y `navegador_m02.rs` coinciden con `7774fc8`; esa identidad del harness no basta para reutilizar el resultado. Entre ambos commits cambiaron 27 archivos de fuente de backend/frontend, incluidos router, evaluación/revisión, trabajos, API, selección y devolución. No hay una prueba E2E sobre la aplicación de `7774fc8`; el recorrido T120 queda como antecedente histórico.

Node 24.18.0 está disponible, pero no se encontró Chromium/Chrome en los caminos locales revisados. El intento de humo con Firefox del sistema (`firefox.launch({ executablePath: "/usr/bin/firefox" })`) terminó con `SIGSEGV` al iniciar Playwright Juggler; no equivale al control Chromium. **Reanudación de T142:** disponer de un binario Chromium compatible con Playwright, establecer `SIRCLE_CHROMIUM` y ejecutar `cargo test --offline --locked --manifest-path backend/Cargo.toml --features dobles-m02 --test navegador_m02` sobre `7774fc8`, conservando navegador, capturas, respuesta y SHA.

## Fallos y límites

La primera ejecución E22 dentro del sandbox falló al abrir loopback (`PermissionDenied`, 17 fallos de preparación de los tests); la repetición autorizada pasó 23/23. Un intento local adicional en clon limpio agotó la cuota de disco antes de iniciar los tests. Ese bloqueo quedó resuelto por la suite central, repetida con `TMPDIR` dentro del workspace; no queda pendiente de ejecución Rust limpia.

El entorno disponible reportó Node `v22.23.4` para build/escaneo; Node 24.18.0 está instalado para Playwright, pero falta Chromium. `node --check` y el escaneo estático no acreditan el navegador. El build y escaneo del candidato limpio pasaron y su árbol quedó limpio tras retirar el enlace temporal a `node_modules`. Tampoco acreditan arranque físico, Qwen real ni carga.

La validación del expediente anterior `I8/20261220-T142-T143-preparacion-0d2091a8/SHA256SUMS`, ejecutada desde su carpeta, encontró dos entradas stale: `public-manifest.csv` figura como `b1c542d3…b90dfe7` pero sus bytes producen `ffc0fdbb…bb83b78`; `scan_public.mjs` figura como `37231fdd…f24914b` pero sus bytes producen `fd8b9ae8…55026af`. Los archivos históricos no se reescribieron. Este suplemento genera su propio manifiesto y checksum.

## Reanudación y custodia

La suite limpia central de `7774fc8`, CHK090 y el escaneo público pasan. La falta de navegador sobre la aplicación del candidato impide cerrar T142 y, por dependencia, T143. C permaneció sellado, no se consultaron originales custodiados y no se usó Qwen real.

Evidencias: [resultados y huellas](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261222-T142-T143-control-independiente/resultados.json), [escaneo público](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261222-T142-T143-control-independiente/public-scan.json), [manifiesto del paquete](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261222-T142-T143-control-independiente/public-manifest.csv), [script de escaneo](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261222-T142-T143-control-independiente/scan_public.mjs) y [SHA-256](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261222-T142-T143-control-independiente/SHA256SUMS).
