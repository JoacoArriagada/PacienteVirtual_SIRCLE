# Vigencia de recorridos docentes y degradación

**Actualización posterior.** El nuevo [control integrado T114](../I7/t114-vigilante-integrado.md) enlaza la secuencia completa, el vencimiento automático y el retorno de la misma entrega en una fixture. Pasó 1/1 en el árbol de trabajo. T114 continúa abierta hasta satisfacer sus dependencias y fijar el candidato de cierre.

El recorrido docente de T093/T102 registrado en `I6/20261221-T102-replay` se ejecutó en `2fd35868ec2e1490220b9ce17950930320db37b9`. El diff hacia `7774fc8fe3e386bf955eb730e66d44507e214cba` cambia `backend/src/modules/evaluacion/revisiones.rs::ultima`, que obtiene la última revisión consultada por el recorrido. El SHA de la prueba histórica no demuestra por sí solo esa frontera en el candidato posterior. La reactivación positiva en la interfaz se simuló mediante fixture; E22 comprueba el handler real por separado.

En T114, `backend/tests/t114_retorno.rs` y `I7/20261222-candidato-7774fc8/pruebas/t114-secuencia-degradada.rs` preparan `manual=1` mediante SQL. Las pruebas unitarias de `gestionar_plazos` ejercitan por separado los límites de 480 y 240 segundos. El expediente respalda ambas partes individuales, pero todavía no encadena el vencimiento automático con el retorno de la misma entrega.

| Comando o control | Expectativa | Resultado | Causa | Reanudación |
|---|---|---|---|---|
| `docker info --format '{{.ServerVersion}}'` | Consultar el servicio Docker para reproducir el recorrido docente en una copia aislada | Permiso denegado al conectar con `/var/run/docker.sock` | Socket Docker inaccesible desde este entorno | Disponer de un daemon autorizado o reproducir con servicios locales y una base de ensayo aislada |
| `command -v chromium` y búsqueda local de ejecutables de Chromium | Encontrar el navegador para ejecutar `frontend/scripts/verificar-revision-docente.mjs` | Sin ejecutable localizado | Chromium no está instalado en las ubicaciones consultadas | Proveer Chromium y Playwright, preparar la base sintética y ejecutar el guion sobre el candidato vigente |
| Inspección de `backend/tests/t114_retorno.rs` | Enlazar vencimiento automático con recuperación de la misma entrega | La transición a manual se prepara en SQLite | Fixture del recorrido | Preparar un reloj o llegada controlada y observar el cambio mediante el procesador de plazos antes de reactivar la misma entrega |

T144 registra 62 controles y 32 responsabilidades con oráculo y referencias. Su generador conserva como parciales las filas sin resultado individual e identifica E12 y E22 como controles con doble. El resultado de la suite general no aporta por sí mismo la correspondencia individual que falta para las otras filas. R4 permanece no comparable hasta disponer de su fuente.
