# Preflight del perfil 6 GiB tras liberar el anfitrión

Fecha: 2026-12-24. Checkout: `feature/prototipo`; HEAD `2903c13fe2b00e09bac37c3e9711b9ca56cc2597`. El checkout tiene cambios locales. Esta evidencia acredita el preflight del perfil y el estado del anfitrión; no identifica un candidato de producto limpio.

## Resultado

El perfil estático distribuye 6144 MiB: frontend 256, inicializador SQLite 256, backend 512 e inferencia 5120. Los cuatro servicios tienen `mem_limit` y `memswap_limit` iguales. Las variables efectivas del Compose contrastan con el ensayo: `SIRCLE_ALIMENTACION=bateria` y `SIRCLE_REGIMEN=pausado`.

El preflight se ejecutó con el proyecto aislado `m02-6g-post-stop-2903`, régimen batería, cero RAM adicional y reserva de disco de 1024 MiB. Las dos muestras registraron 9686671360 y 9686167552 bytes disponibles, equivalentes a 9,02 GiB aproximadamente; superan el mínimo de 8 GiB. La batería estaba al 94 %, la CPU entre 43 y 46 °C y `memory PSI full avg10` en 0. Docker local informó cgroup v2, cuotas de memoria y swap disponibles; el almacenamiento libre mínimo entre el checkout y Docker fue 361140658176 bytes. El JSON conserva las observaciones completas.

El resultado fue `previa_apta`, con `causas=[]`. `instancia_verificada=false` y `despacho_autorizado=false`: no se inició Compose ni se autorizó inferencia. Este resultado no es T005, aceptación Qwen, T115 ni una medición SC-15.

## Ventana exclusiva

Antes de tomar la muestra, Compose informó el proyecto `sircle-m02-i9-20261224-67c5e244` con tres servicios activos y frontend publicado en `127.0.0.1:8080`, usando el perfil anterior de 8 GiB. Se ejecutó `docker compose ... stop frontend backend inferencia` con los tres archivos Compose registrados por Docker. No se usó `down` ni `-v`. Después, `docker compose ls` no mostró proyectos activos, el puerto 8080 quedó libre y los volúmenes `sircle-m02-i9-20261224-67c5e244_sircle-datos` y `..._sircle-pesos` siguieron presentes. La lista se conserva en `volumenes-preservados.txt`.

## Comandos

```sh
SIRCLE_ALIMENTACION=bateria SIRCLE_REGIMEN=pausado \
  node pruebas/capacidad/preflight-6g.ts "$PWD" m02-6g-post-stop-2903 bateria 0 1024
SIRCLE_ALIMENTACION=bateria SIRCLE_REGIMEN=pausado \
  docker compose --env-file perfiles/6g.env -p m02-6g-post-stop-2903 \
  -f compose.yaml -f pruebas/capacidad/compose-6g.yaml config --format json
```

El script de preflight no crea contenedores, redes ni volúmenes. El ajuste verifica la coincidencia del régimen energético y pausado entre la orden del preflight y los servicios backend e inferencia.

## Condición para reanudar

Repetir este preflight desde el clon limpio del SHA integrado final inmediatamente antes de arrancar. Mantener batería sobre 15 % o conectar la alimentación y repetir en régimen `red`. Verificar después las cuotas efectivas y `memory.swap.max=0` de los cuatro cgroups, eventos OOM, sensores y digest del modelo. El perfil nuevo requiere una calibración real, vigente y ligada a `6144` MiB, batería, pausa, digest `d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04` y plantilla `a4aee8afcf2e0711942cf848899be66016f8d14a889ff9ede07bca099c28f715`. Hasta completar esa puerta, el despacho permanece cerrado.
