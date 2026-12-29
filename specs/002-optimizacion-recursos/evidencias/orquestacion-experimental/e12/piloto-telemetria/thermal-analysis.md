# Cotejo térmico y continuidad de observación

## Sensor y regla del candidato

Compose fijó `SIRCLE_REGIMEN=pausado`. El backend montó en solo lectura `/sys/class/hwmon/hwmon5/temp1_input` como `/run/sircle/recursos/temperatura`; Compose conserva el mismo sensor en el servicio de inferencia. La fuente exacta, destino y bandera RO aparecen en `compose-after-descriptor.json`.

En `backend/src/app/estado.rs:370-398`, la guardia consulta recursos en un intervalo de 1 s y descarta ticks atrasados. `backend/src/app/recursos.rs:8-9` fija lectura fresca por 2 s. La regla `Guardia::observar` de `recursos.rs:207-216` registra `temperatura` a partir de **92.000 m°C**; en pausado registra `espera_termica` cuando el valor es **mayor de 65.000 m°C** y menor que 92.000 m°C. El estado requiere dos muestras válidas consecutivas para recuperar permiso (`recursos.rs:220-224`). La lectura de temperatura se hace de la ruta sysfs montada (líneas 237-248).

## Lo que ocurrió en esta ventana

- El preflight inmediato previo al t0 registró 55.000 m°C y `calibracion_pendiente`.
- La selección y el permiso global de evaluación quedaron registrados a t0+5,841–5,842 s.
- La instantánea de activación del descriptor, a t0+6,818 s, registró `espera_termica`. Así que la guarda térmica **sí se activó**.
- El sampler de host leyó el mismo sensor una vez por segundo durante 74 muestras. El rango fue 45.000–93.000 m°C; 20 muestras superaron 65.000 y dos llegaron a 93.000 m°C (t0+11,951 s y t0+12,952 s).
- La inferencia ya admitida siguió ejecutándose mientras subió la temperatura. El evento de inferencia/controlado llegó a t0+70,615 s y registró Qwen con 690 tokens de entrada y 498 de salida. La evidencia muestra que la guardia bloqueó nuevas admisiones al estar en espera térmica, pero no canceló ese trabajo que ya tenía permiso.
- La categoría controlada del evaluador fue `omision_decisiones_con_evidencia`. No apareció `persistencia_borrador_evaluacion`; el docente observó estado manual/revisión técnica a t0+71,118 s.

El sampler externo registra dos lecturas >=92.000 m°C, pero la serie de `/api/estado` quedó dentro de `descriptor-activation.json`; el observador continuo posterior consultó entrega/evaluación, no `/estado`. Por eso `espera_termica` está confirmada directamente, mientras que no se atribuye un estado API `temperatura` a las dos lecturas de 93 °C. El código define ese motivo para una muestra interna >=92.000 m°C, pero no se tomó una instantánea de estado en esos instantes.

## Continuidad

El observador docente registró 71/71 sondeos HTTP 200 desde t0+1,000 s hasta t0+71,000 s; el hueco máximo fue 1,001 s. El sampler de host/cgroups guardó 74 muestras desde t0−1,051 s hasta t0+71,963 s; el hueco máximo fue 1,001 s. AC0 se mantuvo en 1 durante la serie. No se reenvió POST.

## Fuentes

- Código exacto en worktree `ac3bf20d7bb4a3bcfc9144c5177b1c80342c1ed7`: `backend/src/app/recursos.rs` y `backend/src/app/estado.rs`.
- Sensor y montajes: `compose-after-descriptor.json`.
- Instantánea de activación: `descriptor-activation.json`.
- Lecturas host/cgroup: `host-cgroup-samples.jsonl`.
- Cadencia docente: `observer.jsonl`.
- Correlación de selección, permiso, inferencia y categoría: `correlated-e12-telemetry.jsonl`.
