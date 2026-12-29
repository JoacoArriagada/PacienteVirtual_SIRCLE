# Revalidación aislada del frente de recursos T105–T116

Fecha: 2026-12-24. Revisión probada: `2903c13fe2b00e09bac37c3e9711b9ca56cc2597`. Árbol inicial: `97fb2b87b596b449fab12588abe9c89bf00fcbd2`.

## Alcance y procedencia

Este control se ejecutó en el worktree limpio `/tmp/m02-resource-2903`. No inició Compose, no montó ni modificó volúmenes del anfitrión y no despachó inferencias. Revalidó de forma segura la batería TypeScript de perfiles y observación, y probó el binario de test `preparacion` con dobles. El informe no marca tareas. En este checkout limpio las casillas históricas de T091–T104 tampoco estaban incorporadas, por lo que `flujo_m02.py estado` no presentó tareas elegibles. La habilitación del tablero principal debe calcularse sobre su revisión local integrada.

## Resultados

| Tarea / control | Comando | Resultado | Alcance |
|---|---|---|---|
| T106 | `node --test pruebas/capacidad/preflight-8g.test.ts pruebas/capacidad/recursos.test.ts` | 10/10 pasaron | Siete perfiles, cuotas/swap, margen, sensores y observación de cgroups. |
| T107/T109–T114 | `cargo test --offline --locked --features dobles-m02 --test preparacion` | 2/3 pasaron, 1 falló | Falló `preparar_motor_solo_publica_marca_si_la_carga_no_genero_texto`. El doble imprime error de parseo awk y termina en degradación por sensores/cuota no verificables. |
| T105 | revisión del candidato | Protocolo de arranque previo está documentado, pero requiere que el tablero integrado conserve T104 y ligue la referencia aprobada a un SHA limpio. | No se midió arranque físico. |
| T115 | no ejecutada | Pendiente de ventana segura del anfitrión | Sin Compose ni comparación física. |

El fallo exacto de preparación en `2903` fue `awk: cmd. line:3: && $6 ~ /(^|,)ro(,|$)/ && / - sysfs / {ok=1}` seguido por `inferencia qwen3.5:4b · no disponible. La cuota, el margen o los sensores del anfitrión no se pueden verificar.` El esperado era 3/3 y publicación de la marca solo tras carga sin generación. Se observaron 2/3 y degradación segura, sin marca de disponibilidad. El predicado de `sensor_local` en `inferencia/preparar.sh` divide esa expresión awk entre líneas. El cambio ya existe en el candidato posterior `67c5e2446b6560e57df0f4cdebc34bf095e75488`, por medio de `606a524f8d86213543ce91c17d753a9b8dca363b`, que deja el predicado en una línea. Esta revalidación probó `2903`, así que no atribuye el arreglo a sus resultados. Repetir la suite en el SHA integrado que incluya `606a524f` y ejecutar el `t114_retorno` actualizado antes de cerrar T114. La repetición quedó detenida por la reserva térmica comunicada por coordinación.

## Revisión de T114

El test versionado en `2903` inserta directamente `manual=1` y `ultimo_error=motor_indisponible`, por lo que solo acredita el estado de base de datos después de esa asignación. No acredita la transición del vigilante productivo por vencimiento del plazo. El cambio local revisado en el checkout principal inicia `trabajos::cola`, adelanta la hora de llegada en la fixture y espera la transición real a manual, además de verificar medición, ficha, apunte y cierre del post durante la caída. El código es una cobertura mejor para T114, pero sus resultados no se atribuyen al candidato `2903` porque la modificación no está en este árbol y aún necesita una corrida aislada en una ventana térmica admisible.

## Reanudación

1. Integrar el cambio portable de `inferencia/preparar.sh` que contiene `67c5e244` y fijar el SHA integrado del producto.
2. Antes de reejecutar, obtener preflight fresco con dos muestras de memoria disponible de al menos 10 GiB, ambas temperaturas por debajo del umbral contractual de 65 °C, alimentación conectada, presión dentro del umbral, Docker/cgroups v2 verificables y margen de disco suficiente. La coordinación también debe retirar la reserva térmica del host.
3. Repetir `cargo test --offline --locked --features dobles-m02 --test preparacion` y ejecutar la versión revisada de `backend/tests/t114_retorno.rs` en ese mismo SHA. Guardar stdout/stderr, código de salida y huellas.
4. Completar controles de regresión de configuración y guardas antes de considerar T114/T116. Ejecutar T115 únicamente con autorización de coordinación y preflight fresco.

## Huellas

El inventario de archivos y sus SHA-256 está en `SHA256SUMS`. Los comandos, salidas resumidas y códigos de retorno están en `pruebas/resultados.json`.
