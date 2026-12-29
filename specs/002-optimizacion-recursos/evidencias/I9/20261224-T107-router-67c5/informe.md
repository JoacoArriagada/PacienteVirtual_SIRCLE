# Suite de router T107 en el candidato 67c5e244

Fecha: 2026-12-24. SHA de producto: `67c5e2446b6560e57df0f4cdebc34bf095e75488`. Árbol de producto: `0d236e5b69fe101d16907ebbe0dc827b337e61c2`. El checkout tiene después un commit documental de evidencia, sin cambios en `backend`, `frontend`, `inferencia`, Compose ni `pruebas`.

## Ejecución

Comando completo:

```sh
CARGO_BUILD_JOBS=1 cargo test --offline --locked --features dobles-m02 --test router
```

Esperado: 3 controles dirigidos aprobados. Observado: 3 aprobados, 0 fallidos, código de salida 0. Pasaron el router JSON sin frontend/inferencia, pérdida y recuperación de SQLite sin inferencia, y arranque sin observador con ruta segura durante protección. La salida completa está en `pruebas/router.log`.

No se inició Compose, descarga ni inferencia. La suite de router y la suite de preparación de T107 están documentadas por separado. Su combinación focal en este SHA suma 6/6. La tarea T107 todavía requiere revisar que el resto de sus casos declarados estén cubiertos por esta revisión y que la batería específica de sensores, cola y recuperación esté asociada a la revisión antes del cierre.

Las huellas del informe y log están en `SHA256SUMS`.
