# Addendum · mapa de pares para T088

## Alcance y procedencia

`datos/pares.csv` contiene 20 observaciones/documentaciones emparejadas con su control, fuente, artefacto y SHA-256. El candidato de código es `ff970e0a82f99035e1c86167a6f5930fd3fb6a8d`; `c68fa1768dcefddbd309e5c18034e1e06c346670` integra evidencia del mismo código. No se atribuye a la captura de navegador una revisión de fuentes distinta: los SHA de guiones se cotejaron contra el árbol integrado.

Las filas con varios controles en una celda son controles complementarios ejecutados por separado dentro de los logs referenciados, no una sola carga compuesta. Los valores de coste, espera y plazo están etiquetados como reloj/fixtures sintéticos cuando aplica. El CSV no afirma tiempos de producción, costes reales, mediciones del anfitrión ni perfil Qwen.

## Controles reflejados

La fila `T088 / A08 · S focal T013 · EV10` enlaza la ráfaga con [A08 de la especificación](../../../../specs/002-optimizacion-recursos/spec.md#L54), [EV10 del plan de evidencia](../../../../specs/002-optimizacion-recursos/evidence-plan.md#L42) y [T013](../../../../specs/002-optimizacion-recursos/tasks.md#L87). El oráculo y resultado de la fila no cambiaron.

- T081–T082: límite de saludo y cierre de hijo, autorización IPC de un uso, cuatro identidades y ausencia de POST previo al permiso.
- T083–T086: preparación sin texto, cancelación/EOF, incertidumbre con pérdida SQLite y reinicio, barrera de drenaje, límite de dos pendientes y precedencia de protección 503 sobre saturación 429.
- T087: despacho/costes de fixture, plazos, reintento con nueva toma, renovación mayor que 30 s, pérdida de toma y reactivación competida. La salida detallada JSON `SIRCLE_T070_METRICAS` quedó capturada en el rerun exacto con `--nocapture` descrito abajo; el log de suite anterior solo acredita el test PASS, no conserva `println!`.
- T088: S focal T013, guiones de chat y recorrido docente, FIFO/recovery, revalidación e ID/revisión consumida, permiso global y progreso entre clases. S focal es el helper sintético del comparador; no es una carga viva frente a dos servicios.

El oráculo A0 de T037 queda aparte, en `../I2/20261217T154228Z-I2-T037/pruebas/resultados.json` (SHA-256 `293485c425f528e232b5d50c43abb419eb4e3c5c05b89390c5dfab70d8080a7b`); no se reutilizó ni copió a este expediente.

## Límite de cierre

Esta tabla vuelve localizables los controles y evita convertir dobles/salidas de fixture en evidencia física. T088 y T089 se mantienen abiertas hasta que el agente principal revise e integre los criterios, fuentes y dependencias en la matriz/índice. El contraste de Qwen real y mediciones físicas siguen en sus puertas de aceptación.

## Control T070 ejecutado

Se repitió el control exacto con `--nocapture` sobre una copia aislada del commit `ff970e0a82f99035e1c86167a6f5930fd3fb6a8d`. Fuente `backend/src/app/planificacion.rs`, SHA-256 `2b0267ad0fa5dd160741a77f764f9dd77ddaedcf487d8508891ec9a062261bf5`. El comando fue `cargo test --offline --locked --manifest-path backend/Cargo.toml --features dobles-m02 --lib app::planificacion::pruebas::t070_reproduce_la_competencia_con_la_misma_oferta_costes_y_fallo -- --exact --nocapture`, dentro de `rust:1.100-bookworm`, con volúmenes Cargo `sircle-m02-cargo-registry` y `sircle-m02-codex-target` y `CARGO_TARGET_DIR=/cargo-target/m02-t070-ff970`. Resultado válido: **1/1 PASS**; el stdout JSON conserva llegadas, bandas de coste, inicio y resultados de seis ofertas. Los costes y offsets son sintéticos de fixture: no son mediciones físicas ni Qwen. No se usa SQLite. El primer intento falló porque el container sin volumen de registro no tenía `anyhow` en modo offline; se conserva con exit 101 y queda explícitamente excluido del resultado. El reintento con los volúmenes Cargo pasó. Logs y cleanup están listados en `SHA256SUMS`.



