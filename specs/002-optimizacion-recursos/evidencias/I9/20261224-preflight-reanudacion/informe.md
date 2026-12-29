# Reanudación de preflight 8 GiB y modelo local

Fecha: 2026-12-24. Candidato limpio: `ab7e582f3186e4d8ca548102e5922d1f6e7d3b07`, árbol `0ee81176ccd8f5e30c3a1b31f9f2e3ca268b0680`.

## Muestras frescas

Se ejecutó el preflight con proyecto de nombres nuevos `sircle-m02-i9-20261224-red`, régimen `red`, extra 0 MiB y disco mínimo 1 GiB. La primera ejecución desde el checkout persistente dio `previa_apta`: 12.673.966.080 y 12.677.144.576 bytes disponibles; cgroups v2 y cuotas/swap anunciadas; 369.893.945.344 bytes libres; temperatura 46 y 42 °C; PSI full10 0; red conectada y batería 74 %. Está guardada en `preflight.json`.

La segunda ejecución se hizo inmediatamente desde un worktree limpio en el mismo Btrfs persistente, tras crear el candidato. RAM disponible: 12.714.229.760 y 12.740.005.888 bytes; presión 0,18; red conectada, batería 75 %. El disco pasó con 369.893.945.344 bytes disponibles. El preflight rechazó la preparación exclusivamente por temperatura previa, con muestras 68 y 87 °C frente al límite de 65 °C de `pruebas/capacidad/preflight-8g.ts`. Está guardada en `preflight-candidato.json`. Por tanto, no arranqué Compose, no descargué/cargué capas de modelo ni intenté despacho. La segunda muestra de host prevalece para cualquier arranque inmediatamente posterior.

Comando del preflight limpio:

```sh
node ../PacienteVirtual_M02_candidato_ab7e582/pruebas/capacidad/preflight-8g.ts \
  ../PacienteVirtual_M02_candidato_ab7e582 sircle-m02-i9-20261224-red red 0 1024
```

La configuración Compose combinada (`compose.yaml` y `pruebas/capacidad/compose-8g.yaml`) sí pasó `docker compose ... config --quiet`. Esto es estático: aún no hay lecturas de `memory.max`, `memory.swap.max`, `memory.events`, sensores o presión de los cuatro servicios en cgroups efectivos.

## Corrección del inventario histórico

No inicié ni modifiqué el volumen histórico `sircle_sircle-pesos`. Lo inspeccioné mediante un contenedor de solo lectura y sin red. Contiene un manifiesto `registry.ollama.ai/library/qwen3.5/4b`, capas de modelo/visor y metadatos. El SHA-256 calculado sobre el blob de manifiesto coincide con el digest contractual `d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04`. Los metadatos señalan arquitectura qwen35, nombre Qwen3.5 4B Base y formato GGUF. El contenedor histórico `sircle-inferencia-1` está detenido. La inspección del manifiesto local no sustituye `/api/tags`, `/api/version`, carga sin generación ni verificación de generación viva. Tampoco certifica por sí sola la cuantización efectiva ni permite usar el volumen antiguo como volumen del candidato.

El informe anterior de este día decía que el volumen carecía de archivos: ese dato no se confirma ahora y queda corregido por esta lectura. El candidato nuevo usa proyecto/volúmenes independientes; no copié ni reutilicé el volumen histórico. La descarga oficial de preparación sigue pendiente porque el preflight térmico cerró el arranque seguro.

## Estado y condición para continuar

| Área | Resultado |
|---|---|
| Revisión y árbol limpio | `ab7e582f`; worktree limpio y manifiesto reproducible en `20261224-candidato-ab7e582.json`. |
| RAM, disco y energía | Pasan en las muestras nuevas. |
| Temperatura | Falla en el preflight limpio: 68/87 °C, límite 65 °C. |
| Compose | Validación estática pasa; no hay cuota efectiva desplegada. |
| Modelo | El volumen histórico posee manifiesto/capas coherentes con digest contractual; no hay instancia viva autenticada. |
| Calibración | No se encontró expediente de calibración vigente para candidato, host, plantilla y régimen. |
| Despacho Qwen | `false`; entrevista y evaluación reales no ejecutadas. |

Para reanudar, esperar enfriamiento sin alterar guardas y volver a ejecutar preflight en el worktree persistente inmediatamente antes de iniciar Compose. Exigir que ambas muestras estén bajo el umbral, RAM mantenga 8 GiB más 2 GiB, presión y alimentación pasen, y que el volumen/proyecto sean nuevos. Una vez iniciado, registrar cuotas y sensores efectivos de frontend, sqlite-init, backend e inferencia; comprobar `memory.swap.max=0`, eventos OOM y digest/plantilla/configuración observados. Luego aplicar el procedimiento de descarga/preparación del candidato, cargar sin generación y obtener calibración ordinaria vigente que cubra entrevista corta, completa y evaluación. Si cualquier huella o guarda falla, mantener despacho cerrado.

## Compatibilidad del runtime NJS y candidato corregido

El build inicial de `inferencia` sobre `ab7e582` falló en `nginx -t`: la versión NJS instalada por el Dockerfile no parseó optional chaining en `inferencia/recursos.mjs:23`. Esto impedía exponer el endpoint de contadores y preparar el modelo. Se reemplazó la expresión por una comprobación equivalente de `undefined` y lectura explícita de opciones. El cambio quedó aislado en el commit `efd300311313aea5d15dc8545da31e7efe2f5c85`. `nginx -t` y el build de inferencia pasaron. No cambia la política: exige que `/sys/fs/cgroup` esté montado `ro` y sea cgroup2.

Se creó el worktree limpio `../PacienteVirtual_M02_candidato_efd30031` y un proyecto distinto (`sircle-m02-i9-20261224-efd30031`). Su preflight fresco volvió a rechazar por temperatura 66/79 °C. No se inició Compose ni se descargó/cargó el modelo. La validación funcional posterior se repite bajo ese commit para no atribuir al candidato nuevo los datos M anteriores.

## Addendum · candidato final `67c5e244` (24 dic.)

La línea histórica de arriba describe intentos anteriores y no el estado final. El candidato final limpio está en `../PacienteVirtual_M02_candidato_2903c13f`, commit `67c5e2446b6560e57df0f4cdebc34bf095e75488`, árbol `0d236e5b69fe101d16907ebbe0dc827b337e61c2`. Se corrigió en el backend la resolución del montaje cgroup2 con raíz `/`, que bloqueaba la validación real de cuota al iniciar el servicio; se conserva una regresión que permite cgroup2 `/` solo de lectura. Las otras correcciones de esta cadena resuelven el nombre real del sensor y compatibilidad de awk/NJS.

El preflight inmediatamente anterior a Compose pasó en dos muestras: 12.96 y 12.98 GB disponibles, mínimo contractual 10 GiB (perfil 8 GiB + margen 2 GiB), fuente de energía conectada, PSI full10=0, temperaturas CPU 49 y 40 °C. Docker 29.10.2 reportó cgroup v2, cuotas y swap disponibles; disco libre 367,998,324,736 bytes. Evidencia: `preflight-antes-de-compose-67c5e244.json`.

Se arrancó el proyecto nuevo `sircle-m02-i9-20261224-67c5e244` con volúmenes `..._sircle-datos` y `..._sircle-pesos`. Backend e inferencia healthy y frontend activo. El modelo público `qwen3.5:4b` se descargó en el volumen nuevo, digest contractual `d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04`, Q4_K_M, GGUF, 4.2B. `/api/ps` informó 3,077,528,615 bytes residentes, `size_vram=0`, contexto cargado 2048. El verificador de tokenizador confirmó la plantilla GGUF SHA-256 `a4aee8afcf2e0711942cf848899be66016f8d14a889ff9ede07bca099c28f715` y el contrato de tokenizer; el contexto efectivo de evaluación (4096) no se considera probado por esa verificación. La solicitud de arranque fue vacía (`done_reason=load`, cero tokens evaluados); no fue entrevista ni evaluación clínica.

Límites efectivos observados: inferencia `memory.max=7516192768`, `memory.swap.max=0`; backend `memory.max=536870912`, frontend `268435456`, SQLite init `268435456`. Los eventos OOM/max/high fueron cero en muestras vivas; `memory.current` de inferencia fluctuó aproximadamente entre 4.19 y 4.32 GB. CPU `cpu.max` quedó sin cuota finita. SQLite init ya había terminado en el stack principal, por lo que sus lecturas de eventos se capturaron en una ejecución auxiliar aislada del mismo servicio/configuración y volumen nuevo (`sqlite-init-cgroup-aislado-67c5e244.txt`), no se atribuyen al contenedor terminado del stack principal. `sock_throttled=12` no es evento OOM y se conserva como observación.

El modelo está disponible, pero el estado API devuelve `despacho.disponible=false` y `motivo=calibracion_pendiente`. No corrí entrevista contextual, evaluación con Qwen, T087/T088/T120 reales, las dos pruebas Qwen omitidas ni T122. No alteré las guardas ni construí una calibración artificial. Se requiere generar una calibración contractual vigente para este host, digest, plantilla, ventana, presupuesto y régimen; incluir las clases entrevista corta, completa y evaluación y cumplir muestras frías/residentes y cotas de servicio. Solo entonces se podrá solicitar aceptación real. La serie funcional T103 con dobles y su dictamen T104 actualizados están en `20261224-T103-67c5e244.md` y `20261224-T104-67c5e244.md`. C permanece sellado; el déficit del catálogo y SC-15 no quedan acreditados por esta preparación.
