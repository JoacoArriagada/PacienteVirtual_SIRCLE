# Preflight actualizado del anfitrión para 8 GiB

Fecha: 2026-12-24, 14:55 UTC. Revisión de producto consultada: `67c5e2446b6560e57df0f4cdebc34bf095e75488` (worktree candidato limpio). El preflight solo inspeccionó el host, no arrancó Compose, no tocó volúmenes y no despachó solicitudes.

## Comando

```sh
node pruebas/capacidad/preflight-8g.ts /home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_M02_candidato_2903c13f sircle-m02-i9-20261224-r2preflight red 0 1024
```

Salida completa: `preflight.json`. SHA-256: `SHA256SUMS`.

## Resultado observado

El preflight rechazó la preparación (`preparacion=rechazada`) con causas `margen_de_ram` y `temperatura_previa`. Las dos muestras registraron 8,411,865,088 y 8,351,985,664 bytes disponibles, por debajo de 10 GiB requeridos para el perfil de 8 GiB y el margen contractual de 2 GiB. El sensor usado por el control registró 93 °C y 92 °C. Docker 29.10.2, cgroups v2, cuotas, swap, alimentación de red y almacenamiento mínimo sí pasaron la inspección. PSI full10 fue cero.

Una lectura posterior de `free -h` informó 7.9 GiB disponibles. `ps` mostró `ollama` y servicios SIRCLE activos. `docker ps` confirmó el proyecto `sircle-m02-i9-20261224-67c5e244` con frontend, backend e inferencia arriba desde hace 31 minutos. No lo detuve ni lo modifiqué. La condición de RAM y temperatura impide una nueva carga física y cualquier brazo de campaña en este corte.

## Reanudación

Esperar a que el anfitrión vuelva a tener al menos 10 GiB disponibles y las lecturas térmicas del preflight estén bajo el límite contractual. Repetir el preflight inmediatamente antes de cualquier arranque. Mantener un solo proyecto/brazo activo y revisar el estado del proyecto existente con el responsable del laboratorio antes de iniciar otro. El despacho actual no queda autorizado por este preflight.
