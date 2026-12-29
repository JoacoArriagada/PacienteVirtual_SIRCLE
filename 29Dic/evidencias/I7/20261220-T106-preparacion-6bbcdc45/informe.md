# T106 · Preparación de lecturas y guardas de recursos

## Candidato y cambios

Código fijado en `6bbcdc456982a1196c627e5c5fe0426ef65acea4`, sobre la rama `feature/prototipo`. El preflight calcula la edad con `checked_duration_since` y deniega marcas futuras y lecturas mayores que dos segundos; una lectura no habilita despacho. Se añadieron regresiones deterministas para lecturas futuras/vencidas y para energía, swap y OOM, además del control TypeScript de telemetría sin decisión de despacho.

SHA-256 de código y controles:

| Archivo | SHA-256 |
|---|---|
| `backend/src/app/recursos.rs` | `d579c79762ebfba482cbaa7595839429c7cf4381b6e00ea5785517d6d3aea2c4` |
| `pruebas/capacidad/recursos.test.ts` | `a79588e1dc01b3e80229d9524e9246238668e66fbe6d97674b5acc7f1ce0fa85` |

## Controles dirigidos

| Control | Oráculo | Resultado |
|---|---|---:|
| `node --test pruebas/capacidad/preflight-8g.test.ts pruebas/capacidad/recursos.test.ts` | Perfiles, cuotas, margen, presión, energía, lecturas inválidas y telemetría; ninguna muestra crea `despacho_autorizado`. | 10/10 |
| `cargo test --offline --locked --manifest-path backend/Cargo.toml --features dobles-m02 --lib app::recursos::pruebas` en `rust:1.100-bookworm` | Futuro y vencido denegados; dos muestras nuevas para reabrir; guardas de energía, swap/OOM, margen, sensores y temperatura. | 10/10 |

Los resultados reproducibles están en [resultados.json](../../../../specs/002-optimizacion-recursos/evidencias/I7/20261220-T106-preparacion-6bbcdc45/pruebas/resultados.json). `cargo fmt --check` no se pudo ejecutar porque la imagen Rust no tiene `cargo-fmt`; el fragmento se revisó y formateó manualmente. No se inició Compose ni se cargó Qwen. La medición física y el perfil efectivo quedan para T115.

## Dependencia

T106 permanece abierta porque depende de T105. Esta evidencia prepara la batería y corrige el falso positivo de una adquisición futura; no sustituye fijar la revisión y el protocolo de T105. Al cerrar T104, ejecutar T105 y volver a asociar esta batería a la revisión fijada antes de marcar T106.
