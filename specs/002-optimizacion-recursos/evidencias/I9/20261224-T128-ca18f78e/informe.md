# T128 · lectura B autenticada en `ca18f78e`

Fecha: 2026-12-24. Candidato de producto `ca18f78e45f8ab6e4256d07d182e7520daa06110`, árbol `b841abcd1a396daed2a2ac5fb438af322e576009`. Se usó backend local con SQLite temporal, API solo en loopback `127.0.0.1:18090`, sin Compose y sin servicio Qwen disponible.

## Ejecución

```sh
backend/target/debug/sircle preparar --db /tmp/m02-t128-ca18f78e-r2/lectura.sqlite --fuentes datos --rubrica-ensayo
SIRCLE_CATALOGO_ENSAYO=1 OLLAMA_URL=http://127.0.0.1:39997 \
  backend/target/debug/sircle servir --direccion 127.0.0.1:18090 \
  --db /tmp/m02-t128-ca18f78e-r2/lectura.sqlite
node --experimental-strip-types pruebas/capacidad/sesiones_abiertas.ts \
  --modulo m02 --lectura-pura --usuarios 100 --url http://127.0.0.1:18090 \
  --base /tmp/m02-t128-ca18f78e-r2/lectura.sqlite \
  --salida /tmp/m02-t128-ca18f78e-r2/lecturas.json \
  --log /tmp/m02-t128-ca18f78e-r2/server.log --espera-http 5
```

Resultado observado: 200/200 lecturas propias en dos rondas; p95 347 ms y 311 ms. Se conciliaron 100 historiales propios y se denegaron 100 accesos ajenos. Se informan cero cruces, duplicados, pérdidas, estados sin acuse y eventos de SQLite ocupado. La respuesta de estado informó Qwen no disponible, y la telemetría registró cero recepciones o intervalos de entrevista/evaluación. La carga completó sin generación.

Node fue `v22.23.4` y emitió aviso experimental de SQLite. El control acredita el límite funcional de lectura de 1 s. Los p95 son descriptivos de este host y esta ejecución. No se comparan con la serie `7774fc8` como mejora ni como resultado físico.

## Errores de preparación y corrección

La primera invocación del guion terminó con `ENOENT` porque `--log` apuntaba a un archivo que el servidor no había creado. La repetición usó el log real del backend y el control terminó. El empaquetado posterior encontró una ruta de saneamiento que solo existía en el checkout coordinador. Se corrigió la ruta absoluta del saneador y se produjo el JSON saneado. Esos errores ocurrieron antes y después de la medición, sin invalidar la ejecución que guardó 200/200.

Los identificadores de sesión y generaciones se omitieron del log saneado. El resultado bruto se conserva temporalmente bajo `/tmp/m02-t128-ca18f78e-r2`; el expediente versionado contiene lectura saneada, log reducido y comandos.

## Alcance

T128 queda vigente para su alcance funcional de lectura autenticada y autorización, con 200/200, cero inferencias y p95 bajo 1 s. Las ráfagas físicas, medición R, evaluación con Qwen y SC-15 continúan pendientes.
