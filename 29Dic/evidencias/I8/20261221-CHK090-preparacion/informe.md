# CHK090 · auditoría de reserva pública y aislamiento · 21 dic 2026

## Resultado preparatorio

Se construyó el frontend con Node 24 y se escanearon los 86 archivos del paquete público (806.274 bytes) contra ocho testigos sintéticos, más el texto ECG reservado sin orden: cero coincidencias, cero rutas/extensiones prohibidas.

El navegador recorrió una base temporal con dobles en tres fases y revisó 119 respuestas API; no encontró marcadores reservados. En backend pasaron 7 controles de autorización, observabilidad y visibilidad. La [auditoría I7](../../I7/20261221-auditoria/informe.md) contiene los comandos, límites, rechazo del preflight físico y resultados estructurados.

## Estado y límite

Este artefacto no cierra T143: depende de T142, que debe repetir la regresión sobre el candidato limpio y consolidar sus controles. El backend de observabilidad revisó texto, clave, cookie e identidad del ensayo; no se afirma un cotejo de todos los ocho testigos contra cada log. Repetir esa cobertura sobre el candidato final. La verificación se hizo con datos ficticios y loopback; no se abrió el corpus C ni se usó Qwen real.
