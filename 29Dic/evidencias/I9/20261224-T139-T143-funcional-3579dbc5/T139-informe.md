# Revalidación T139, T140, T141, T142 y T143

Fecha: 2026-12-24

## Candidato y aislamiento

- SHA de producto: `3579dbc59ef5e989c942e7eafa405d7a1b3970e6`.
- SHA del árbol: `7cffb3a4612bb57c4156d465b2c38cf937e65e2a`.
- Pruebas Rust emplearon fixtures SQLite temporales e independientes en `backend/tests/fixtures/mod.rs`.
- Las rutas de evaluación usaron doble local. No se inició Docker ni Qwen real.

## T139 y vínculo entre rutas

El replay de entrevista en [el cierre previo](20261224-T139-cierre-ca18f78e/informe.md) conserva V01–V17 como referencias opacas y operaciones nuevas. Este candidato vuelve a recorrer la prueba de traza del Evaluador y emite un registro nuevo con su propia referencia opaca.

La referencia del Evaluador es `EV-2e5fe62f`, operación nueva `2e5fe62f3324217912a0d72114883196`. La traza cita una medición propia del criterio `valoracion`, fuente `mededportal_10181/scenario1/sp_actor/Case A-Asthma.md`, rol `sp_actor`, SHA-256 `d8f99a42e1d27ccef03a8d3056360635f2a58a313ea1d506c5c7a60ea634befb`, familia `valoracion-presion-lr` y motivo `criterio_aplicable_con_cita_propia_y_procedencia_verificada`. El resultado saneado está en `backend/T139-evaluador-diagnostic.jsonl`.

T139 requiere reconstruir el diagnóstico desde los dos módulos de trazas y retener referencia opaca, fuente, familia y motivo por ejemplo. No exige que las referencias de entrevista y Evaluador sean la misma fila. Por eso el ejemplo EV es independiente. Comparte una huella de documento con V03, pero su familia y objeto clínico difieren. La igualdad de fuente no se interpreta como identidad de ejemplo ni mapeo histórico. Ningún ID histórico se atribuye.

Comando: `cargo test --offline --locked --features dobles-m02 --test agente_evaluador rastrear_criterio_a_evidencia_y_regresion -- --nocapture`. Salida 0, 1 aprobada. El wrapper conservó solo la línea diagnóstica saneada.

## T140 y T141

T140 ejecutó `cargo test --offline --locked --features dobles-m02 --test catalogo_reversion cambiar_y_revertir_el_catalogo_solo_afecta_altas_nuevas`. Salida 0, 1 aprobada. Comprueba V2 temporal, reversión a V1, fijación por alta y conservación de intento, traza y entrega previos.

T141 ejecutó `cargo test --offline --locked --features dobles-m02 --test agente_evaluador rectifica_con_motivo_y_reproduce_desglose_de_v1_despues_de_v2`. Salida 0, 1 aprobada. Comprueba motivo, cita propia, autorización, rechazos y conservación del desglose previo.

## T142 y T143

Entorno de navegador: Node `v24.24.0`, Chromium headless de Playwright en `/home/joaquin/.cache/ms-playwright/chromium_headless_shell-1248/chrome-headless-shell-linux64/chrome-headless-shell`, frontend instalado con `npm ci --offline`.

- E22: `cargo test --offline --locked --features dobles-m02 --test recuperacion_e22`, 23/23 aprobadas.
- Recorrido integrado: `SIRCLE_CHROMIUM=<ruta> SIRCLE_MODO_IA=doble cargo test --offline --locked --features dobles-m02 --test navegador_m02 navegador_rapida_contextual_y_evaluacion_con_permisos_de_un_solo_uso -- --ignored`, 1/1 aprobada.
- Frontend: `npm --prefix frontend test` bajo Node 24 y `SIRCLE_CHROMIUM` configurado, 23 aprobadas, 0 fallidas y 2 pruebas omitidas marcadas por el propio paquete.
- CHK090: `cargo test --offline --locked --features dobles-m02 --test observabilidad chk090_busca_los_ocho_testigos_en_entrada_salida_traza_y_registros`, 1/1 aprobada con ocho testigos sintéticos.
- Escaneo público de `frontend/dist`: 96 archivos, cero testigos y cero archivos de datos prohibidos. Salida en `frontend/T143-public-scan.json`.

El primer frontend completo encontró que un fixture esperaba texto exacto aunque la UI adjunta la acción segura al aviso. Se completó el fixture de estado con `despacho` y la aserción pasó a buscar el aviso dentro del texto. La repetición pasó. El cambio está en el commit `3579dbc5` y solo toca el test frontend.

## Reanudación

Los resultados cubren los controles enumerados sobre el SHA indicado, con dobles para rutas de inferencia. No acreditan aceptación con Qwen real ni campaña SC-15. T144 requiere mantener en el crosswalk los oráculos y ausencias por control y agregar la fuente R4 ya localizada por el integrador. T145 debe reflejar el alcance verificado y sus faltantes.
