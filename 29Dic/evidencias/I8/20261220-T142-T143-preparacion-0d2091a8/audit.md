# Bloque E · preparación aislada sobre `0d2091a8`

Este análisis no cambia el worktree ni marca tareas. La copia pública se construyó desde el commit `0d2091a8857d054f381bc843e7dd4e71f591aeb8`; no se copiaron datos de C, bases SQLite, conversaciones ni expedientes del estudiante.

## T138

La evidencia anterior ejecutó `rubricas` 3/3 y `actividad_formal` 2/2 en `fcdd1eb5`. Los cuatro archivos que definen esos controles y su lógica de rúbrica/formal son byte idénticos en el commit actual. La evidencia se puede reutilizar como preparación; T138 sigue abierta hasta T102.

## T139

El CSV sanitizado mantiene 17 referencias opacas distintas. Las 17 filas coinciden con los metadatos de catálogo por `(hecho, familia)` y por `(hecho, SHA de fuente)`, pero solo forman 10 claves diagnósticas distintas. Las trazas sí muestran su `operacion_id` y el hecho/revisión de fuente; el CSV no lleva un `operacion_id` original. Un replay crea otro ID y no asigna de forma única las referencias repetidas. No atribuir V01–V17 a un replay; falta el crosswalk original V→traza custodiado. Mantener T139 abierta.

## T140/T141

Los nueve archivos de prueba/código/configuración usados por la preparación de `0610e8d2` son byte idénticos al commit actual. Se pueden reutilizar como controles parciales: versionado/reversión 1/1, regresiones clínicas 6/6 y rectificación aislada 1/1. No equivalen al par de campaña completo: el expediente tiene seis filas de pares, no reconcilia todavía las 17 referencias y T140 sigue dependiendo de T139. No tocar B ni cambiar el catálogo.

## T142

Preparar un expediente único que enlace, sin duplicar, recuperación E22, regresión de LR/M01, E12, navegación/teclado/capturas, restauración, permisos y carreras. Repetir en el candidato congelado después de T141. T142 permanece bloqueada por T141.

En esta preparación pasaron `node --check` 3/3 sobre `verificar-recorrido-modulo01.mjs`, `verificar-chat-integrado.mjs` y `controles-entrevista-m02.mjs`. Son controles de sintaxis únicamente. La recuperación E22 necesita el backend Rust; el recorrido de navegador necesita el backend/DB de ensayo. Ambos se ejecutarán después de T141 en copia y SHA congelado.

## T143

`node scripts/build.mjs` terminó con código 0 en la copia frontend. El paquete normal de 86 archivos se escaneó contra los ocho testigos sintéticos de `frontend/tests/fixtures/reserva-publica.json`: cero coincidencias y ningún archivo SQLite/DB/CSV/TSV/Markdown. El [resultado](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261220-T142-T143-preparacion-0d2091a8/t143-public-scan.json) y el [manifiesto de bytes](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261220-T142-T143-preparacion-0d2091a8/public-manifest.csv) registran el alcance. Esto prepara el control público, pero no verifica entradas/salidas/trazas/logs del backend; esos controles CHK090 deben repetirse en copia después de T142. T143 permanece abierta.

## Reanudación

Tras T102, T138 puede repetirse y cerrarse. T139 requiere la correlación custodiada de las referencias originales con trazas; un replay no la sustituye. Tras resolver T139, repetir T140/T141 sobre una copia y la versión congelada. Entonces ejecutar T142, CHK090 completo T143 y seguir a T144/T145. T146 exige el dictamen auténtico de Joaquín; no está preparado ni inferido aquí.
