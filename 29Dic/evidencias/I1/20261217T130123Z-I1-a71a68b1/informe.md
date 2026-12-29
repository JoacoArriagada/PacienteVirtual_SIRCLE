# EV01 · Nueva comprobación previa del laboratorio

**2026-12-17 UTC.** El verificador de T004 se probó sobre tres clones aislados en disco persistente. A0 y A se fijaron al árbol histórico `ee733de7`. B quedó en la revisión documental `a71a68b1`. A y B aún carecen de la instrumentación de T009. Rige la [referencia de I1](../20261217T124202Z-I1-1501dea0/informe.md).

| Brazo | RAM disponible 1 (MiB) | RAM disponible 2 (MiB) | Disco disponible (MiB) | Dictamen previo |
| --- | ---: | ---: | ---: | --- |
| A0 | 9080 | 9091 | 389132 | Margen de RAM insuficiente |
| A | 8968 | 9109 | 389132 | Margen de RAM insuficiente |
| B | 9165 | 9280 | 389132 | Margen de RAM insuficiente |

Docker rootless 29.10.2 informó cgroups v2 y soporte de cuotas de memoria y swap. El laboratorio declaró 8.192 MiB para el conjunto y 2.048 MiB adicionales de reserva. Las seis lecturas quedaron por debajo de 10.240 MiB. El primer intento en memoria también se descartó por almacenamiento insuficiente. Pasar a disco persistente resolvió esa causa.

Se aprobaron cuatro controles unitarios para cuotas, aislamiento de volúmenes, sensores y causas de rechazo. La prueba local del verificador observó dos lecturas por brazo. El entorno se mantuvo sin contenedores de ensayo, carga de Qwen, comparaciones de rendimiento ni inferencias. Los valores efectivos por servicio, el digest y los parámetros del modelo quedan pendientes.

- [Salida de comprobación previa y huellas del verificador](../../../../specs/002-optimizacion-recursos/evidencias/I1/20261217T130123Z-I1-a71a68b1/preflight.json).
- [Comando de reproducción y comprobaciones efectivas pendientes](../../../../specs/002-optimizacion-recursos/quickstart.md#comprobación-previa-del-perfil-de-laboratorio-de-8-gib).

**Decisión.** T004 sigue abierta hasta verificar el perfil efectivo en un anfitrión apto. T005 espera esa verificación. Los tres registros de origen y sus huellas se conservan en el directorio privado `archivo-m02/laboratorio-i1-20261217/`.
