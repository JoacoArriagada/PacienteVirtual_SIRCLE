# Recorrido docente local reanudado

El guion `frontend/scripts/verificar-revision-docente.mjs` ejecutó Chromium Headless 156.0.8078.4 contra API y frontend locales con SQLite sintética creada por la prueba `rectifica_con_motivo_y_reproduce_desglose_de_v1_despues_de_v2`. Terminó con código 0. El listado y el detalle devolvieron 200; la rectificación creó revisión 3 y la publicación la hizo visible al titular después de cerrar el post. Mientras el post estaba pendiente la devolución permaneció bloqueada. Docente ajeno obtuvo 403 en listado, detalle y reactivación. El backend real respondió 409 al intentar reactivar la entrega ya evaluada.

La reactivación positiva, reenvío y competencia se ejecutaron con la fixture de la interfaz; el guion no demuestra la reactivación positiva mediante el handler real. El test dirigido backend de rectificación pasó 1/1 con doble. La primera tentativa restringida falló con `PermissionDenied` al abrir loopback; se repitió con permisos de ejecución local y pasó.

La API usó `backend/target/debug/sircle`, la base sintética generada por ese test y el frontend local. El guion tiene SHA-256 `1b8a037b1dae8823d1b436117a692413266806daf7236ab1324fbeb179952cc4`. Se anotó `7774fc8fe3e386bf955eb730e66d44507e214cba` como HEAD de partida, pero durante el trabajo concurrente se modificaron fuentes del backend. Se requiere compilar un candidato limpio y repetir la secuencia para atribuir el resultado al candidato final. No se ejecutó Qwen real.

La huella del binario utilizado es `0b312a4f72d438cd979d003ef662735eb3be7a33f5bbcdb8c8459992d149c59e`. La fuente `backend/src/modules/evaluacion/revisiones.rs` observada tiene SHA-256 `8649d29921aebc1055ed5fb6e23072230380192347a40fc99f35b521e3885774`. La huella del binario identifica lo ejecutado, pero por sí sola no establece una compilación reproducible a partir del HEAD indicado.

La primera descarga Chromium falló con error de cuota `-122` al usar `/tmp`; se reanudó con `TMPDIR` en el espacio de trabajo y se completó. Los servicios locales de ensayo quedaron detenidos. Los resultados de navegador y la base permanecen en `.cache/m02-docente-tmp` como material temporal, sin incorporarse a la matriz.

El [resumen saneado](../../../specs/002-optimizacion-recursos/evidencias/I8/20261222-recorrido-docente-reanudado/resultados.json) y su [manifiesto](../../../specs/002-optimizacion-recursos/evidencias/I8/20261222-recorrido-docente-reanudado/manifiesto.txt) tienen [huellas verificables](../../../specs/002-optimizacion-recursos/evidencias/I8/20261222-recorrido-docente-reanudado/SHA256SUMS).

## Repetición desde candidato limpio

Con dependencias instaladas desde los lockfiles, Chromium compatible, Node 24 y los puertos loopback 8080 y 8081 disponibles, ejecutar desde el clon limpio:

```sh
export SIRCLE_CHROMIUM=/ruta/absoluta/chrome-headless-shell
bash specs/002-optimizacion-recursos/evidencias/I8/repetir-recorrido-docente.sh /ruta/nueva/fuera-del-clon
```

El guion compila el binario, crea el seed sintético en un directorio temporal, inicia API y frontend locales, ejecuta Playwright, guarda únicamente resumen sin identificadores y huellas, y retira los datos temporales al terminar. Los servicios de ensayo y la ejecución de Chromium requieren acceso a loopback. Se verificó su sintaxis con `bash -n`; la ejecución completa queda pendiente del candidato final limpio.
