# Auditoría de huellas históricas · 22 de diciembre de 2026

Se revisaron todas las entradas reconocibles de `SHA256SUMS` existentes en el momento de la auditoría. Los manifiestos con rutas desde la raíz se resolvieron desde la raíz del repositorio; las demás se resolvieron desde el directorio del manifiesto. El CSV conserva las rutas y las huellas originales y actuales.

| Resultado | Entradas |
|---|---:|
| Coinciden byte a byte | 484 |
| La huella esperada coincide tras convertir finales de línea | 34 |
| Diferencia no explicada por finales de línea | 6 |
| Archivo ausente | 3 |
| Formato no reconocido | 0 |

La transformación de finales de línea identifica una posible causa, pero no verifica la custodia de los bytes originales. Para las seis diferencias restantes se consultó el historial Git accesible de cada ruta y no se encontró un blob con la huella esperada. Los tres logs ausentes estaban ignorados por Git. Su recuperación requiere el depósito original o una copia verificada; hasta entonces permanecen ausentes. No se modificaron los archivos ni sus manifiestos históricos.

Los controles posteriores aportan evidencia independiente en los siguientes expedientes. Sus límites de revisión y entorno constan en cada informe.

- [T081–T087, controles dirigidos](../../I5/20261220-T081-T087-dirigido-ff970e0a/informe.md) para planificación y recuperación; consultar también [T142 candidato](../20261222-T142-candidato-7774fc8/informe.md) para navegador en 7774fc8.
- [CHK090 y escaneo público actual](../20261222-T142-T143-control-independiente/informe.md) para el control que sucedió al `scan_public.mjs` histórico.
- [Resultados y revisiones de T128](../20261222-T128-candidato-7774fc8/informe.md) para la lectura autenticada posterior a los logs de preparación ausentes.

Los resultados posteriores no recuperan los bytes de los expedientes anteriores. [Detalle verificable](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261222-auditoria-huellas-historicas/diferencias.csv).

[Controles dirigidos I5](../../I5/20261220-T081-T087-dirigido-ff970e0a/informe.md).
