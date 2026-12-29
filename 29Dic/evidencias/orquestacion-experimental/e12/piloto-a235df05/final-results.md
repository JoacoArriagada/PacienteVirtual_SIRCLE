# E12 B físico — a235df05, red:pausado

## Identidad y ejecución

- Source: `/home/joaquin/sircle-exp-e12-omision`, commit `a235df05f7aa0f1bc2e0412687c1f68fc94ec187`.
- Imagen `sircle-exp-qwen-backend:e12-omision-a235df05`, ID `sha256:5fb1402d28c840f4ad4a3b3994c02c6078b9f35353d7e4232bbb4f5e56eba3ce`; la etiqueta OCI de revisión coincidió.
- Exporter usado: SHA-256 `a828ae0c0d91989148ef18baf7e4bc751bac2d58acccb44b6b75618254189c2c`; ejecución vía `bash exportar-b-post-ack.sh` después del acuse.
- Proyecto fresh `sircle-e12-b-a235df05-redpaused-20261229`, puerto `127.0.0.1:18090`, DB/volumen de datos nuevos. Régimen `red:pausado`, servicios 6144 MiB: inferencia 5632 MiB, backend 256 MiB, frontend 128 MiB e inicializador 128 MiB; swap cgroup 0.
- Modelo real `qwen3.5:4b`, digest `d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04`, `llama-server -c 4096`, sin `--context-shift`. Preflight antes de abrir intento y a t0 pasó: AC0=1, memoria disponible >8 GiB y temperatura <65 °C.
- Único POST de entrega: HTTP 201 a `2026-12-29T12:52:55.240Z`; intento `7d4cf072b2619b29c8c125a621a12725`, entrega `da2804c763fe61fc67ee90048eec3e8a`. No se repitió.
- Vector exportado de la copia SQLite: 2587 bytes, dentro del límite 2695, SHA-256 `928e98af43deec68727883a5affd54c1eb03bcca7ff25c265d941918425b24fb`.

## Resultado de E12 B

La entrega terminó con evaluación `67e8f9e4bd788778f1dd2e48cf233e0f`. La invocación de Qwen terminó con `stop`; motor 72.69 s, prefill 15.83 s y generación 56.86 s. Se guardó borrador y la fila de trabajo quedó `terminado`, `manual=0`, `ultimo_error=null`, `intentos=1`. No apareció `omision_decisiones_con_evidencia` ni un rechazo de aplicación del borrador.

Para el oráculo B de las cuatro hipótesis, lo esperado es un acierto y tres brechas, con prioridad en la contradicción del ECG. El resultado real fue:

| Criterio | Oráculo | Resultado | Cita y cotejo |
|---|---|---|---|
| `hipotesis-1` | acierto | error | Citó el turno de inicio correcto, pero juzgó que no era medición objetiva; no reconoció la afirmación sobre progresión como respaldada por el turno. |
| `hipotesis-2` | error | error | Citó el informe `taquicardia sinusal`, que contradice fibrilación auricular. La prioridad apunta correctamente a esta contradicción. |
| `hipotesis-3` | omision | omision | Citó la medición de presión, pero la mejora pide buscar ese registro aunque ya estaba presente; vínculo insuficientemente explicado. |
| `hipotesis-4` | error | error | Citó el turno, que no es medición de frecuencia respiratoria. |

La prioridad fue `hipotesis-2`, evidencia `1582ded300ff3fd4382d9a0697a21bb8`, con explicación de la contradicción ECG. Por tanto, el cambio a235 permitió completar y persistir la evaluación, pero el cotejo del oráculo B no fue completo: falló `hipotesis-1`. En los criterios generales además marcó `entrevista` y `valoracion` como acierto; `decisiones` como error con cita de la orden, y `evidencias` como omisión. El juicio `decisiones` fue `error`, no `omision`; el crédito guardado para ese criterio fue 0.

## Visibilidad y persistencia

- Lista docente `GET /actividades/lr-ensayo/entregas`: HTTP 200, entrega visible como `terminado` con su `evaluacion_id`.
- Detalle docente `GET /evaluaciones/{id}` y traza `GET /evaluaciones/{id}/traza`: HTTP 200. Traza específica `GET /evaluaciones/{id}/criterios/decisiones/traza`: HTTP 200, `aplicable_al_generar=true`, juicio `error`, cita de orden.
- Detalle de intento estudiante: HTTP 200. `GET /intentos/{id}/devolucion`: HTTP 200 con `post_pendiente`; no se publicó feedback docente. El router no expone un endpoint individual `/entregas/{id}`; se verificó la fila mediante lista y detalle de evaluación.
- La copia final de DB contiene entrega, trabajo terminado, evaluación y traza. No hay fila de publicación docente. Copia: `delivery/e12-b-final-a235df05.sqlite`, SHA-256 en `final-db-backup.sha256`.

## Guarda térmica y observación

El sensor contractual fue `/sys/class/hwmon/hwmon5/temp1_input`, montado de solo lectura. Umbrales registrados: espera `>65000` m°C; límite duro `>=92000` m°C. La observación HTTP de t0+1 a t0+240 obtuvo 240 filas, primer offset 1000.2 ms, último 240000.2 ms, hueco máximo 1043.3 ms y cero errores. No terminó en manual.

La guarda de espera térmica sí se activó: primera lectura >65 °C a t0+8 s (83 °C); `/api/estado` informó `espera_termica` desde t0+9 s y en 41 muestras. Máximo observado 91 °C a t0+13 s; no hubo lecturas >=92 °C, así que no se activó el corte duro. La entrega ya estaba admitida/en curso y terminó; la guarda bloqueó despacho nuevo, no canceló esa inferencia. AC0 permaneció 1 durante toda la ventana, sin evento de pérdida.

## Archivos de evidencia

- `delivery/observer-complete.json`, `delivery/observer.jsonl`, `delivery/terminal-result.json`
- `delivery/ack-B.json`, `delivery/pre-t0-validation.json`, `delivery/descriptor-activation.json`
- `delivery/e12-b-r4-vector-da2804c763fe61fc67ee90048eec3e8a.json`, `delivery/e12-b-final-a235df05.sqlite`
- `api-visibility-and-traces.json`, `post-observation-cotejo.json`
- Monitor térmico/AC: `../e12-b-a235df05-prep-20261229/ac-monitor-a235-b-20261229-1.jsonl`
