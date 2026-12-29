# T120 · regresión de navegador en T119

## Resultado

Se repitieron sin editar los guiones `verificar-chat-integrado.mjs` y `verificar-recorrido-modulo01.mjs` sobre el candidato fijado por T119 (`fd41f4e6696ed06884312d950cb4e247775e704f`). El arnés aislado terminó **1 passed, 0 failed**. T089 ya estaba cerrada y la T037/A0 histórica se cotejó como expediente independiente.

## Ejecución

El snapshot Git incluyó únicamente `backend/`, `frontend/` y `datos/`; SHA-256 del archivo de snapshot: `79ea97038a691fbb325b99b1d82c2c4f6acdddce1693970c1ef5b4a11043d64d`. La ejecución usó red Docker `none`, Rust 1.100.1, Node 24.24.0, TypeScript 5.9.3, Playwright Core 1.64.1 y Chromium 156.0.8078.80. Las bases SQLite fueron nuevas, temporales y separadas por guion.

`npm run build` pasó. El arnés se compiló con `cargo test --offline --locked --manifest-path /workspace/backend/Cargo.toml --features dobles-m02 --test navegador_m02 --no-run`. Se ejecutó el binario con `--ignored --exact navegador_rapida_contextual_y_evaluacion_con_permisos_de_un_solo_uso --nocapture`.

## Oráculos observados

- **Chat:** una solicitud rápida y una contextual respondieron HTTP 201; un despacho LR al doble; se conservó foco/turno tras recarga; el estudiante recibió 403 al solicitar una traza protegida.
- **Recorrido completo:** un despacho LR y uno de Evaluador al doble; entrega confirmada; presión 148/85 mmHg y pulso 102/min; post omitido; publicación docente de revisión 2. La traza de evaluación conservó una cita propia a la medición de presión.
- **Visual y semántica:** se guardaron cuatro capturas. Los guiones interactúan mediante roles y nombres accesibles, etiquetas de campos, radios, casillas y regiones; el indicador de foco/restauración pasó. Esto no constituye una auditoría WCAG integral.
- **A0 independiente:** se conserva T037 en `I2/20261217T154228Z-I2-T037`, fijada en `ee733de7a03083c3c1492aba041c21ed16ab37de`. El hash de `pruebas/resultados.json` coincide con su manifiesto. Su resultado no se promedió ni mezcló con el de T119.

## Límite

El modelo y digest que aparecen en las trazas son del doble controlado; no se llamó a Qwen real. Latencia de motor y costes físicos son `null`. SC-15, cupo y comparaciones quedan fuera de este cierre funcional.

## Artefactos

- [`resultados.json`](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261220-T120-fd41f4e/pruebas/resultados.json) · [`SHA256SUMS`](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261220-T120-fd41f4e/SHA256SUMS)
- [Log del arnés](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261220-T120-fd41f4e/pruebas/t120-browser.txt) · [Log de compilación](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261220-T120-fd41f4e/pruebas/cargo-build.txt) · [Build frontend](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261220-T120-fd41f4e/pruebas/frontend-build.txt)
- Capturas y JSON por recorrido bajo [`pruebas/browser/`](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261220-T120-fd41f4e/pruebas/browser)
- [Manifiesto](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261220-T120-fd41f4e/manifiesto.json)
