# T128 · Lectura autenticada en candidato e1a233bd

## Revisión y aislamiento

- Producto: `e1a233bddfdba77163c3f9fc501b329845bdeb68`; árbol `8778f6dcf9154daac7a7cb7ab1e0b46a083d582c`.
- Checkout de evidencia en HEAD `9c01359340428d5ef00047271e5ed8b06cc019e8` (evidencia no altera el producto).
- El servicio se construyó desde ese checkout y corrió en loopback `127.0.0.1:18127` sobre la copia local `database.sqlite`.
- `OLLAMA_URL=http://127.0.0.1:9` hizo inaccesible el motor. `/api/estado` registró base disponible, modelo no disponible y despacho cerrado (`sensores_sin_verificar`). No se puede atribuir generación Qwen.
- La base es una copia de la fixture sintética r4; `sesiones_abiertas.ts` añadió identidades/asignaciones ficticias y los intentos de lectura al archivo de copia, no a un volumen Docker.

## Comandos

```sh
cargo build --offline --locked --manifest-path backend/Cargo.toml --bin sircle
OLLAMA_URL=http://127.0.0.1:9 SIRCLE_CATALOGO_ENSAYO=1 \
  backend/target/debug/sircle servir --direccion 127.0.0.1:18127 \
  --db specs/002-optimizacion-recursos/evidencias/I9/20261227-T128-e1a233bd/database.sqlite
node pruebas/capacidad/sesiones_abiertas.ts --modulo m02 --lectura-pura --usuarios 100 \
  --base specs/002-optimizacion-recursos/evidencias/I9/20261227-T128-e1a233bd/database.sqlite \
  --salida specs/002-optimizacion-recursos/evidencias/I9/20261227-T128-e1a233bd/resultados.json \
  --url http://127.0.0.1:18127 \
  --log specs/002-optimizacion-recursos/evidencias/I9/20261227-T128-e1a233bd/server.log
```

## Resultado

- 100 sesiones ficticias y dos rondas: 200/200 lecturas confirmadas, cero errores.
- 100/100 historiales propios accesibles; 100/100 accesos ajenos denegados; cero cruces, duplicados, pérdidas, recuperaciones, escrituras ausentes o eventos SQLite ocupada.
- p95 descriptivos por ronda: 344 ms y 316 ms. Son observaciones locales de esta ejecución; no comparan A0/A/B y no prueban mejora de latencia o capacidad.
- Cero turnos e inferencias observadas. La prueba es de lectura/autorización, no aceptación Qwen.

El detalle completo está en `resultados.json`, la salida del servidor en `server.log` y el resumen de ejecución en `run.log`. No se alteró ningún volumen Docker, marca de tarea ni el expediente T090.
