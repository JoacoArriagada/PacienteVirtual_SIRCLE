# T108 · validación estática de Compose y perfiles

Producto: `67c5e2446b6560e57df0f4cdebc34bf095e75488`, árbol `0d236e5b69fe101d16907ebbe0dc827b337e61c2`. Se validó `compose.yaml` junto con `pruebas/capacidad/compose-8g.yaml` y cada uno de los siete archivos bajo `perfiles/`.

Comando ejecutado por perfil:

```sh
docker compose -p "sircle-m02-i9-20261224-t108-${perfil}" \
  --env-file "perfiles/${perfil}.env" \
  -f compose.yaml -f pruebas/capacidad/compose-8g.yaml config --quiet
```

Resultados: `8g`, `10g`, `12g`, `14g`, `16g`, `18g` y `20g` pasaron, código 0. La validación fue estática y no inició contenedores. No acredita cuotas efectivas, memoria disponible, sensores, intercambio, OOM, modelo real ni seguridad del anfitrión.

Los hashes de Compose y perfiles quedan en `SHA256SUMS`. T108 queda con evidencia técnica preparada. Su marca depende del cierre de T107 según `tasks.md`.
