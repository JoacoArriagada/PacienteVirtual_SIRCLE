# T139 · ejemplo opaco de trazabilidad del Evaluador

Fecha: 2026-12-24

## Revisión y comando

- SHA de producto: `d88efa3fdd73168e9b25dc106a8e97b0b0267542`.
- SHA del árbol: `4e3e974aa40ed9da45d38d73b393d490c5962d80`.
- Oráculo: `backend/tests/agente_evaluador.rs::rastrear_criterio_a_evidencia_y_regresion`.
- Comando: `cargo test --offline --locked --features dobles-m02 --test agente_evaluador rastrear_criterio_a_evidencia_y_regresion -- --nocapture`.
- Resultado: salida 0, una prueba aprobada.

El log completo del test también emite el fixture de evaluación para otras aserciones. Para la evidencia de diagnóstico se retuvo únicamente la línea saneada `M02_T139_EVALUADOR` en `resultado-saneado.jsonl`. No se guarda el resto de stdout.

## Diagnóstico reconstruido

La referencia `EV-389e3d3a` es una clave opaca nueva asociada a la operación nueva `389e3d3a0516b2e8f2dd63d0c3b5c249` del replay. La traza restringida de evaluación identifica el criterio `valoracion`, la inclusión de una medición propia y la fuente `mededportal_10181/scenario1/sp_actor/Case A-Asthma.md` con SHA-256 `d8f99a42e1d27ccef03a8d3056360635f2a58a313ea1d506c5c7a60ea634befb`. El motivo de inclusión es que el criterio aplicable conserva una cita propia con procedencia verificable. La familia funcional se registró como `valoracion-presion-lr`.

Este ejemplo pertenece a la ruta del Evaluador y conserva su referencia propia. Comparte la huella de fuente del hecho de inicio LR de V03 del replay anterior, aunque evalúa una medición de presión y usa otra familia. Esa coincidencia de SHA acredita la misma fuente documental, no identidad de ejemplo ni equivalencia entre operaciones. No se enlaza EV con V01–V17 ni con una operación histórica.

## Alcance del vínculo entre rutas

T139 ordena reconstruir el diagnóstico desde los módulos de traza de entrevista y evaluación, y conservar para cada ejemplo una referencia opaca, fuente, familia y motivo. No exige que una referencia de entrevista y una de Evaluador sean la misma fila. Por ello el replay de entrevista V01–V17 y este ejemplo independiente EV son complementarios. Las operaciones de ambos replay son nuevas y sus IDs no se presentan como históricos. Las trazas son de fixtures aisladas y usan dobles locales, sin Qwen real.

## Archivos

- `resultado-saneado.jsonl`: resumen estructurado de un solo ejemplo, sin conversación.
- `comando.txt`: comando exacto.
- `exit-code.txt`: código de salida.
- `SHA256SUMS`: huellas de este expediente.
