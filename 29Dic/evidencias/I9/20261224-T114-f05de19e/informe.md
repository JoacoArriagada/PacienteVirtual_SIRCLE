# T114 · retorno automático tras caída y recuperación

Fecha: 2026-12-24. Producto y pruebas: `ca18f78e45f8ab6e4256d07d182e7520daa06110`. Árbol Git: `b841abcd1a396daed2a2ac5fb438af322e576009`. Worktree limpio después del commit de pruebas. T107 está integrado en su ancestro `f05de19e`.

## Control ejecutado

```sh
CARGO_BUILD_JOBS=1 cargo test --offline --locked --features dobles-m02 --manifest-path backend/Cargo.toml --test t114_retorno
```

Esperado: el retorno degradado completo pasa, el vencimiento hace que el vigilante productivo ponga el trabajo en manual, ninguna evaluación se persiste con motor caído y una sola evaluación queda conciliada al recuperar el servicio. Observado: 1/1 aprobada, 0 fallidas, código 0.

La versión revisada de `backend/tests/t114_retorno.rs` reemplaza el SQL manual que imponía `manual=1` por una fixture con reloj vencido y la cola productiva. El test espera la transición del vigilante, verifica causa `motor_indisponible`, conserva cero evaluaciones durante la caída, deja consultar, responder rápido, medir, incorporar a ficha, guardar un apunte, entregar y cerrar el post, y confirma una sola evaluación al recuperar motor, traza y acuse. El log íntegro se guarda junto al informe.

## Alcance

La prueba usa motor doble y SQLite temporal. No arranca Compose, no mide cuotas efectivas, no usa Qwen real y no acredita una serie física ni mejora de rendimiento. El control T115 permanece pendiente. T114 queda cerrada en su alcance funcional con dobles, clon/restauración y retorno protegido. La aceptación real y la campaña siguen separadas.

El test se repitió después de sellar el SHA indicado. Informe, resultados, log y fuente quedan ligados por los SHA-256 de `SHA256SUMS`.
