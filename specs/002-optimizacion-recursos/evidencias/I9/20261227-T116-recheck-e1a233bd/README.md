# Revalidación focal de T116 en candidato 6+2 — 2026-12-27

## Identificación

- Candidato de producto: `e1a233bddfdba77163c3f9fc501b329845bdeb68`.
- Árbol del producto: `8778f6dcf9154daac7a7cb7ab1e0b46a083d582c`.
- HEAD del checkout de evidencia: `9c01359340428d5ef00047271e5ed8b06cc019e8`.
- Reparto verificado por configuración: inferencia 5632 MiB, backend 256 MiB, frontend 128 MiB, sqlite-init 128 MiB; 6144 MiB servicios + 2048 MiB margen = 8192 MiB.

## Controles repetidos

En el checkout candidato se ejecutaron:

```sh
cargo test --offline --locked --manifest-path backend/Cargo.toml \
  --lib --test preparacion --test recuperacion_e22 --test router --test restauracion
cargo test --offline --locked --manifest-path backend/Cargo.toml \
  --features dobles-m02 --test t114_retorno
node --test pruebas/capacidad/preflight-6g.test.ts pruebas/capacidad/recursos.test.ts
docker compose --env-file perfiles/6g.env \
  -f compose.yaml -f pruebas/capacidad/compose-6g.yaml config
```

Resultados observados:

- Rust: 67/67 aprobadas (47 unitarias, 3 preparación, 9 recuperación E22, 5 restauración, 3 router) y T114 retorno 1/1 con `dobles-m02`.
- Node: 12/12 aprobadas; incluye suma 6+2, cuotas y swap iguales, fuentes, sensores, temperatura, presión, disco, cgroups y separación de telemetría.
- Compose: código de salida 0; configuración resuelta sin arrancar servicios.

Las salidas completas están en `cargo-focused.log`, `cargo-t114-retorno.log`, `node-focused.log` y `compose-config.yaml`. Este control no requirió inferencia Qwen ni cambió tareas.

## Correlación física

La reanudación de r4 en [`../20261227-r4-qwen-reanudacion-e1a233bd/README.md`](../20261227-r4-qwen-reanudacion-e1a233bd/README.md) ejecutó la pila con el mismo SHA de producto y reparto 6+2, observó cuotas efectivas/cgroups, swap cero, protección de despacho, reinicialización SQLite con igualdad de las 53 tablas y ruta rápida determinista. No acredita entrevista contextual con Qwen. Sus medidas de memoria no se presentan como mejora de rendimiento.

## Alcance y límite

Esta es una revalidación focal de los componentes de T116 afectados por el cambio de perfil y de la cuota configurable del inicializador. La suite aporta pruebas de restauración y recuperación con fixtures, y la ejecución física aporta el arranque protegido y la restauración de marcador de cuota. No se volvió a ejecutar en esta revisión la secuencia física completa de respaldo, servicio de la base restaurada y retorno de todo el servicio descrita por T114. Por eso este expediente complementa, pero no sustituye, la evidencia funcional anterior de T114/T116 ni autoriza por sí solo a trasladar su marca a una revisión distinta.

No se modificaron `tasks.md`, `T090` ni el producto. No se atribuye ningún resultado a SC-15; su campaña comparativa sigue pendiente.
