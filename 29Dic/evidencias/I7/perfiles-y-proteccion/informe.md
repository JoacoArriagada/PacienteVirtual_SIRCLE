# Cuotas configurables, preparación y protección de recursos

Referencia M01 `ee733de7a03083c3c1492aba041c21ed16ab37de`. Revisión previa `1649ae07795b0711d08580ef3f9e459c55ca984e`. Configuración `d6c9874fdeddfdbf694ac2c7969e1befb9099089` y protección de despacho `6c174a796bb5311c657f12bcafb386a6439fe0e7`.

El 18 de diciembre de 2026 UTC, `docker compose config --format json` aceptó los siete archivos de `perfiles/`, el valor predeterminado y `SIRCLE_INFERENCIA_MIB=23552`. Para cada variante se comprobó la suma de los cuatro límites, igualdad de `mem_limit` y `memswap_limit` por servicio y que el único puerto publicado era el del frontend en `127.0.0.1:8080`.

El doble de preparación publicó dos marcas distintas tras dos cargas vacías correctas. Rechazó una supuesta carga que generó texto, una cuota sin aplicar y memoria insuficiente. Los controles del backend distinguieron una muestra repetida o futura, dos muestras válidas y presión consecutiva. También verificaron la puerta térmica, la procedencia de los seudoarchivos por tipo de montaje y la separación entre salud de SQLite y el estado de despacho.

Queda pendiente contrastar los seudoarchivos por servicio en contenedores reales, medir el arranque y verificar recuperación bajo el régimen calibrado. Docker Compose pudo procesar los archivos en el equipo de ejecución. El daemon y el modelo no estaban disponibles para los ensayos. Este expediente es funcional y estático. EV13 y EV15 permanecen abiertos para la comparación física de T115 y la validación final.

[Resultados](../../../../specs/002-optimizacion-recursos/evidencias/I7/perfiles-y-proteccion/pruebas/resultados.json) · [Huellas](../../../../specs/002-optimizacion-recursos/evidencias/I7/perfiles-y-proteccion/SHA256SUMS)
