# Despacho controlado y continuidad en navegador

La implementación de IPC y drenaje quedó referenciada en `42f25e70ab96207931534643be0bfa8ff3d52d94` y la adaptación de navegador en `af9d57d6b0ed32b62644c1bf8a09e2c2cc65908b`. Se usaron SQLite temporal, trabajadores locales y dobles HTTP restringidos a loopback.

- R01. Bajo el planificador, una toma renovada de más de 30 s terminó en un único borrador y una llamada. La pérdida de renovación dejó una única llamada, cero borradores y conciliación duradera tras el fin. Hasta entonces la ejecución permaneció `enviando`.
- Una entrevista contextual controlada confirmó una sola invocación. La falta de vector y su consumo previo devolvieron 503. El reenvío de la operación confirmada recuperó el mismo acuse.
- Los dos guiones de Chromium comprobaron la rápida 201, la contextual 503 bajo protección y la traza reservada al docente. El recorrido completo conservó la entrega y el post. El guion de chat comprobó el foco y la recuperación del turno al recargar.

Los controles de navegador descritos se ejecutaron con despacho protegido. La verificación positiva contextual se realizó en el backend con doble. Falta el recorrido unificado de navegador con doble y el contraste con Qwen de las ventanas y del coste de servicio. Los controles focalizados mantienen abiertas las decisiones experimentales de T087–T089. [Resultados](../../../../specs/002-optimizacion-recursos/evidencias/I5/despacho-y-navegador/pruebas/resultados.json) · [Huellas](../../../../specs/002-optimizacion-recursos/evidencias/I5/despacho-y-navegador/SHA256SUMS)
