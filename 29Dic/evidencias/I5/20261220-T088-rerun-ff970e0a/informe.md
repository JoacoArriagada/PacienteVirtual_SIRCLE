# T088 · recorridos de navegador repetidos

## Candidato y ejecución

Se repitió el test ignorado de navegador en `feature/prototipo`, sobre el código de `ff970e0a82f99035e1c86167a6f5930fd3fb6a8d`. El HEAD posterior `c68fa1768dcefddbd309e5c18034e1e06c346670` solo añadió/integra evidencia del mismo bloque I5; las cuatro fuentes del navegador se cotejaron por SHA-256 y coinciden con las usadas en la corrida. Se usó Rust `1.100-bookworm`, Node/Playwright local, Chromium `156.0.8078.80`, una base SQLite temporal nueva por guion y puertos loopback efímeros.

Build: `cargo test --offline --locked --features dobles-m02 --test navegador_m02 --no-run` · [log](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261220-T088-rerun-ff970e0a/pruebas/T088-build-navegador.log).

Ejecución: `navegador_m02 --ignored --exact navegador_rapida_contextual_y_evaluacion_con_permisos_de_un_solo_uso --nocapture` · **1/1 PASS en 8.70 s** · [log](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261220-T088-rerun-ff970e0a/pruebas/T088-navegador.log).

## Oráculos observados

- `verificar-chat-integrado.mjs`: el harness comprobó exactamente un despacho autorizado a LR. El JSON registra rápida y contextual HTTP 201, foco y recuperación de turno; una lectura de traza estudiantil devuelve 403. [JSON](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261220-T088-rerun-ff970e0a/pruebas/verificar-chat-integrado.mjs/intercambio-m02.json)
- `verificar-recorrido-modulo01.mjs`: el harness comprobó exactamente dos despachos autorizados, LR y Evaluador. El recorrido conserva entrega, evaluación y publicación. [JSON](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261220-T088-rerun-ff970e0a/pruebas/verificar-recorrido-modulo01.mjs/recorrido.json) · capturas en el mismo directorio.

El test crea dos bases temporales separadas; no comparte los datos de T093. No se usó Qwen real ni perfil físico. Hashes de logs, JSON y capturas están en [SHA256SUMS](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261220-T088-rerun-ff970e0a/SHA256SUMS); hashes de fuentes quedan en [manifest.json](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261220-T088-rerun-ff970e0a/manifest.json).

## T089 · puerta I5 preparada

La evidencia T081–T087 está en [el expediente integrado anterior](../20261220-T081-T087-dirigido-ff970e0a/informe.md): suite I5 52/52, planificador 14/14 y compilación ordinaria PASS. Sus pruebas identifican dos pendientes totales (`las_dos_plazas_pendientes_suman_entrevistas_y_evaluacion_durable`, `la_proteccion_precede_a_la_saturacion_con_dos_pendientes`), permiso global único (`el_evaluador_usa_el_unico_permiso_sin_perder_la_entrevista_admitida`), revalidación, EOF, autorización IPC, barrera y fin acreditado. T078 identifica la ordenación transitoria llegada/secuencia.

`flujo_m02.py estado` al preparar este expediente marcaba 90/129; T088 era la única lista y T089 estaba bloqueada solo por T088. No se modificó `tasks.md`, matriz ni README desde este expediente. La condición exacta para completar la puerta es integrar esta evidencia, marcar T088 tras revisión y luego consolidar EV09–EV11/EV13 en informe, matriz e índice antes de marcar T089.

## Datos pareados y límites

La relación por control, valores de doble, artefactos y hashes está en [pares.csv](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261220-T088-rerun-ff970e0a/datos/pares.csv), con alcance y límites descritos en [addendum](addendum-T088-pares.md). La fila A08/S focal T013 se enlaza con [A08 de la especificación](../../../../specs/002-optimizacion-recursos/spec.md#L54) y [EV10 del plan](../../../../specs/002-optimizacion-recursos/evidence-plan.md#L42). T070 se repitió con --nocapture: 1/1 PASS y stdout SIRCLE_T070_METRICAS conservado. El primer intento sin volumen de registro falló por anyhow ausente y no se considera resultado; véanse logs y cleanup en SHA256SUMS.



