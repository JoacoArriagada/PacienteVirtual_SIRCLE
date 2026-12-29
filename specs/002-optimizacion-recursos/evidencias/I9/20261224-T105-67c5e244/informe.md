# T105 · referencia técnica y protocolo de arranque

Fecha: 2026-12-24. El producto funcional de referencia queda fijado en el candidato limpio `67c5e2446b6560e57df0f4cdebc34bf095e75488`, árbol `0d236e5b69fe101d16907ebbe0dc827b337e61c2`. Su evidencia de T104 está en `../20261224-T104-67c5e244.md`; el manifiesto está en `../20261224-candidato-67c5e244.json`. T090 se conserva como expediente histórico y referencia de operación, sin reabrirlo.

## Protocolo fijado

Para cada ensayo de arranque a 8 GiB se usará un proyecto y volúmenes nuevos. Se conservarán SHA de producto y árbol, Compose base y overlay, perfil, régimen, hardware, Docker/cgroups, modelo y digest, plantilla, estado frío o repetido, caché, suministro de energía, oferta y volumen restaurado. Se registrarán el preflight previo, cuotas y `memory.swap.max` efectivos de cada servicio, `memory.events`, sensores, presión, RAM y CPU. La cronología distingue inicio de Compose, interfaz usable, verificación del motor, petición de carga, carga fría/residente y primera respuesta contextual. Se guardarán latencias, fuente/carga de red, construcción, carga, inferencia y respuesta por separado. Un arranque sin generación no contará como respuesta contextual.

El candidato, las fuentes, preguntas, calendario, estado inicial, medición y criterio quedan fijados antes de observar. La comparación de arranque con la revisión previa se difiere a T115 y usa mismo host/régimen y volúmenes independientes. El cierre funcional T105 solo fija esta referencia y protocolo.

## Preflight y decisión de ejecución

La revisión de 67c5 tuvo una preparación apta documentada antes del despliegue, con 12.96 y 12.98 GB disponibles, 8 GiB más 2 GiB de margen, alimentación en red, temperatura 49/40 °C y Docker/cgroups v2. El informe de preflight está en `../20261224-preflight-reanudacion/preflight-antes-de-compose-67c5e244.json`.

El control fresco del 24-12-2026 a las 14:55 UTC rechazó otro arranque con 8.35–8.41 GB disponibles y 92–93 °C. Evidencia completa en `../20261224-preflight-1454-current/`. Por ese rechazo no se hizo medición nueva de inicio a primera respuesta contextual, no se arrancó otro Compose y no se carga esa muestra como resultado del candidato de referencia. La corrida histórica apta permite describir el protocolo; la siguiente medición comparativa se difiere hasta que el preflight pase inmediatamente antes del ensayo.

## Comandos y condición de reanudación

```sh
node pruebas/capacidad/preflight-8g.ts <checkout-candidato> <proyecto-unico> red 0 1024

docker compose -p <proyecto-unico> -f compose.yaml -f pruebas/capacidad/compose-8g.yaml config --quiet
```

El segundo comando valida configuración estática. Solo después de un preflight aprobado se inicia el ensayo físico. Para continuar con la medición, el host debe tener al menos 10 GiB disponibles, temperatura inferior al umbral contractual, alimentación y presión admitidas, Docker/cgroups verificables y disco suficiente. Repetir el preflight inmediatamente antes de cargar.

## Resultado

T105 queda acreditada en su alcance funcional de fijar revisión y protocolo. No se acredita tiempo de arranque comparativo ni primera respuesta nueva. No se reporta mejora de RAM, latencia o capacidad. El candidato y sus evidencias se conservan por SHA-256 en `SHA256SUMS`.
