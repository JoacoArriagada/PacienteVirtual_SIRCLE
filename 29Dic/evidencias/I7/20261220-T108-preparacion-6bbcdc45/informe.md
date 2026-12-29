# T108 · Preparación de perfiles y límites Compose

## Candidato y protocolo

Se verificó `6bbcdc456982a1196c627e5c5fe0426ef65acea4` con `docker compose config --format json`, usando además `--env-file perfiles/<perfil>.env` para 8, 10, 12, 14, 16, 18 y 20 GiB. No se inició ningún servicio. El oráculo comprueba cuatro servicios (`frontend`, `sqlite-init`, `backend`, `inferencia`), cuotas coherentes entre backend y motor, suma de memoria, `mem_limit == memswap_limit`, y una única publicación del frontend en `127.0.0.1:8080`.

Los ocho casos pasaron. La cuota del motor va de 7168 MiB en 8 GiB a 19456 MiB en 20 GiB; otros servicios reservan 1024 MiB en total. La tabla completa está en [perfiles.csv](../../../../specs/002-optimizacion-recursos/evidencias/I7/20261220-T108-preparacion-6bbcdc45/pruebas/perfiles.csv) y el detalle de controles en [resultados.json](../../../../specs/002-optimizacion-recursos/evidencias/I7/20261220-T108-preparacion-6bbcdc45/pruebas/resultados.json).

## Dependencias

T108 permanece abierta hasta acreditar T106 y T107. Esta verificación estática no inicia Compose, no mide el perfil efectivo y no carga el modelo. Tras cerrar ambas dependencias, repetir la comprobación en el candidato integrado; la aptitud física queda separada en T115.
