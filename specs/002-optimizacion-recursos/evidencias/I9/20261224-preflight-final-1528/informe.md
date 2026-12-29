# Preflight tras T114 y T128

Fecha: 2026-12-24, 15:40 UTC. Candidato consultado `ca18f78e45f8ab6e4256d07d182e7520daa06110` / árbol `b841abcd1a396daed2a2ac5fb438af322e576009`.

Comando:

```sh
node pruebas/capacidad/preflight-8g.ts /home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_M02_candidato_2903c13f sircle-m02-i9-20261224-post-t114 red 0 1024
```

El preflight rechazó preparación solo por margen de RAM. Las muestras dieron 8,631,578,624 y 8,630,804,480 bytes disponibles, frente a los 10 GiB exigidos. La temperatura fue 44 y 45 °C, PSI full10 0, red conectada, Docker 29.10.2, cgroups v2/cuotas/swap disponibles y 361,863,712,768 bytes libres. No se inició Compose, no se cargó el modelo y el despacho sigue cerrado. La condición inmediata para ensayar 8 GiB es recuperar al menos 10 GiB disponibles y repetir el preflight antes de iniciar.
