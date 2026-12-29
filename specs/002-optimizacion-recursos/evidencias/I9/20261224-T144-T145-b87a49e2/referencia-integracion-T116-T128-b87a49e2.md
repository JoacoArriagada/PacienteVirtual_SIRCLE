# Integración 6 GiB + 2 GiB y revalidación funcional

Fecha: 2026-12-24. SHA de producto: `b87a49e278c0a10577399dcbfc98f487ed6cc5f2`; árbol `bba53bc9fa67215d083e2ce855b8afa8a4345fef`. Base funcional: `3579dbc59ef5e989c942e7eafa405d7a1b3970e6`, descendiente técnico de `ca18f78e`. T090 no se modificó.

## Perfil

El perfil fija frontend 256 MiB, inicializador 256 MiB, backend 512 MiB e inferencia 5120 MiB: 6144 MiB en total. Cada servicio tiene `mem_limit == memswap_limit`. Backend e inferencia reciben explícitamente `SIRCLE_ALIMENTACION` y `SIRCLE_REGIMEN=pausado`. El preflight valida que el régimen del Compose coincida con el parámetro declarado.

Controles sobre el SHA de producto:

- `cargo test --locked --manifest-path backend/Cargo.toml --lib --test preparacion`: 47/47 unitarias y 3/3 de preparación.
- `cargo test --locked --manifest-path backend/Cargo.toml --features dobles-m02 --test router --test t114_retorno`: 4/4 de router y 1/1 de retorno T114.
- `node --test pruebas/capacidad/preflight-6g.test.ts`: 6/6.
- `docker compose --env-file perfiles/6g.env -p m02-integrado-6g-3579 -f compose.yaml -f pruebas/capacidad/compose-6g.yaml config --format json`: salida 0, suma 6144 MiB, batería y pausa declaradas.

## Revalidación T128

Se construyó el binario de este candidato, se preparó una SQLite temporal y se sirvió solo en loopback en el puerto 18127. El cliente ejecutó dos rondas de 100 lecturas con `--modulo m02 --lectura-pura --usuarios 100`. Resultado: 200/200 lecturas; 100 historiales propios, 100 accesos ajenos denegados, cero cruces, duplicados, pérdidas, recuperaciones, persistencias sin acuse o eventos de SQLite ocupado. p95 descriptivos por ronda: 626 ms y 422 ms, ambos bajo 1 s.

El primer intento del cliente recibió HTTP 0 porque el proceso servidor se cerró al terminar el comando que lo había iniciado. Se conservó su error de harness. La repetición mantuvo servidor y cliente dentro de una sola sesión y terminó con salida 0. El estado previo de API mostró `base.disponible=true`, modelo no disponible y despacho cerrado por `sensores_sin_verificar`; la ruta de lectura no necesita el motor. No hubo inferencias ni se probó Qwen.

## Alcance y continuación

T116 y T128 se revalidaron en el producto integrado. La suite de doble y la configuración no acreditan cuotas efectivas de un despliegue. El preflight 6+2 pasó antes de fijar este candidato, en el checkout raíz `2903c13f` con cambios locales. Repetirlo inmediatamente antes de iniciar en este árbol limpio. T005/A0, T115 y aceptación Qwen siguen abiertos. Qwen requiere pesos del digest contractual, plantilla correcta y una calibración real vigente de 6144 MiB en el régimen batería/pausado. Hasta esa calibración, el despacho ordinario permanece cerrado.

SC-15 no se acredita: faltan T005, T115, T087/T088/T120 reales y las series A/A, A/B. C permanece sellado; hay 43 objetivos preliminares, insuficientes para 50–100 intenciones comunes independientes. No se atribuye mejora de RAM, latencia, inferencias ni capacidad.
