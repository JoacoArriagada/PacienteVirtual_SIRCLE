# T139 · diagnóstico de cobertura, selección, referente y validación

Fecha: 2026-12-24  
Candidato limpio probado: `ca18f78e45f8ab6e4256d07d182e7520daa06110`  
Árbol: `b841abcd1a396daed2a2ac5fb438af322e576009`  
Alcance: replay aislado de referencias opacas con metadatos sanitizados. No se tocó B ni se exportó contenido conversacional.

## Criterio de cierre

T139 pide reconstruir el diagnóstico desde las trazas de entrevista y evaluación y conservar, por cada ejemplo, una referencia opaca al original, fuente, familias y motivo de inclusión o descarte. El replay conserva V01–V17 como referencias opacas de la revisión de origen y las enlaza con operaciones **nuevas** generadas en una copia temporal. La tarea no pide afirmar una identidad entre esas operaciones nuevas y IDs de operaciones históricas.

La distinción queda explícita: este cierre demuestra la reproducción del diagnóstico con los metadatos sanitizados disponibles; no afirma correlación de ID histórico a ID nuevo ni identidad entre los motivos históricos y los nuevos.

## Ejecución y resultado

Comando ejecutado desde `backend/` en el candidato limpio:

```sh
cargo test --offline --locked --features dobles-m02 --test diagnostico_trazas correlaciona_referencias_opacas_con_replay_aislado_sin_exportar_conversacion -- --nocapture
```

Resultado: código de salida 0; 1 prueba aprobada, 0 fallidas. El control registró 17 filas, 17 referencias opacas distintas y 17 `operacion_id_nueva` distintos: 10 selecciones de catálogo y 7 rechazos sin despacho. En las 10 selecciones, la traza nueva confirmó el SHA de fuente. Los 7 rechazos no llevan SHA de fuente en la traza porque no hubo selección; sus fuentes y familias permanecen en el sidecar de diagnóstico. Cada fila conserva separados el motivo original y el motivo de la traza nueva. Las 17 filas indican que no exportaron contenido conversacional.

## Trazabilidad y límites

- El sidecar `I8/20261219-T139-preparacion/datos/diagnosticos.csv` guarda la decisión original, dimensión, hecho, familia, SHA de fuente, motivo y SHA de revisión de origen para V01–V17.
- `I8/20261221-T139-replay/datos/correlacion-replay.csv` conserva el primer replay. `ejecucion.log` de este expediente registra una repetición nueva en `ca18f78e`.
- La auditoría de custodia observó que la hoja histórica disponible no expone `operacion_id` y no coincide en SHA con la revisión de origen declarada por el sidecar. Por tanto, el expediente no atribuye a las trazas históricas IDs que no están disponibles.
- No se consultó el corpus C ni se copiaron preguntas, respuestas o pasajes. El doble local se usa solo en el replay aislado para verificar las rutas de selección/rechazo.

## Dictamen de tarea

T139 queda cerrada conforme a su criterio funcional: el diagnóstico de 17 referencias opacas se reconstruyó y contrastó en las trazas de un replay aislado con familias, fuentes y motivos registrados. La limitación sobre IDs históricos está documentada y no invalida el control especificado; sí impide presentar esta evidencia como correlación retrospectiva de operaciones antiguas. T140 puede tomar este diagnóstico como insumo, respetando sus dependencias propias, sin usar el replay para afirmar equivalencia histórica.

## Archivos

- `ejecucion.log`: salida íntegra del control.
- `exit-code.txt`: código de salida.
- `resultados.json`: resumen verificable de conteos y alcance.
- `SHA256SUMS`: huellas del expediente.
