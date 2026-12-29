# T128 · lectura B autenticada · candidato `7774fc8` · 22 dic 2026

## Resultado

Sobre el SHA de producto `7774fc8fe3e386bf955eb730e66d44507e214cba` pasaron dos rondas de 100 lecturas cada una: **200/200 propias**, sin error, cruce ni duplicado. Los p95 fueron **323 ms** y **311 ms**, bajo el límite funcional de 1 s. Se consultaron 100 historiales propios y se denegaron 100 accesos a intentos ajenos. Cada muestra quedó conciliada con su intento. El CSV informa diferencias descriptivas de −115 ms y −73 ms frente a las referencias históricas de 438/384 ms; no son una afirmación de mejora ni de hardware.

## Ejecución aislada

Se usó Node 24.18.0, el ejecutor versionado en el candidato y una base SQLite nueva en `/tmp`. El API escuchó solo en `127.0.0.1:18089`; se usaron identidades ficticias generadas para la prueba. No se inició Compose ni un servicio de modelo. La API reportó `modelo.disponible=false`; no hubo recepciones, intervalos de entrevista/evaluación ni eventos de inferencia en el log. El material original del catálogo se leyó para preparar la copia efímera, sin escribir sobre `datos/`; C y sus originales sellados no se consultaron.

## Comandos

```sh
backend/target/debug/sircle preparar --db /tmp/m02-t128-7774fc8/lectura.sqlite \
  --fuentes datos --rubrica-ensayo
SIRCLE_CATALOGO_ENSAYO=1 OLLAMA_URL=http://127.0.0.1:39997 \
  backend/target/debug/sircle servir --direccion 127.0.0.1:18089 \
  --db /tmp/m02-t128-7774fc8/lectura.sqlite
node --experimental-strip-types pruebas/capacidad/sesiones_abiertas.ts \
  --modulo m02 --lectura-pura --usuarios 100 --url http://127.0.0.1:18089 \
  --base /tmp/m02-t128-7774fc8/lectura.sqlite \
  --salida /tmp/m02-t128-7774fc8/lecturas.json \
  --log /tmp/m02-t128-7774fc8/server.log --espera-http 5
python3 specs/002-optimizacion-recursos/evidencias/I8/20261222-T128-candidato-7774fc8/sanear.py \
  /tmp/m02-t128-7774fc8/lecturas.json \
  specs/002-optimizacion-recursos/evidencias/I8/20261222-T128-candidato-7774fc8/lecturas-saneadas.json
node --test pruebas/capacidad/perfiles.test.ts pruebas/capacidad/comparar.test.ts
cargo test --offline --locked --manifest-path backend/Cargo.toml --test autorizacion
```

Las pruebas Node pasaron 28/28 y autorización Rust pasó 5/5 en este SHA. La primera invocación Rust falló antes de que cuatro pruebas enlazaran servidores loopback efímeros (`PermissionDenied`, 1 aprobada/4 fallidas). Se repitió con permiso de loopback y pasó 5/5; fue una restricción del sandbox, no un fallo de aserciones de autorización. El registro está en `resultados.json`.

## Alcance y ausencias

Esto cierra la parte funcional de solo lectura de T128 después de T120. No ejecuta las diez ráfagas R, el perfil físico B, Qwen real, SC-15 ni una afirmación de capacidad. Son controles separados de campaña futura. El informe T128 existente de `fd41f4e` se conserva intacto; este paquete lo reemplaza para el candidato actual.

## Evidencia

- [Resultados y reanudación](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261222-T128-candidato-7774fc8/resultados.json)
- [Métricas por ronda](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261222-T128-candidato-7774fc8/datos/metricas.csv)
- [Lecturas pseudonimizadas](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261222-T128-candidato-7774fc8/lecturas-saneadas.json)
- [Log de API reducido](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261222-T128-candidato-7774fc8/api-log-saneado.txt)
- [Manifiesto y huellas](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261222-T128-candidato-7774fc8/manifiesto.json) · [SHA256SUMS](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261222-T128-candidato-7774fc8/SHA256SUMS)
