# Ejecución focal por HTTP contra un servicio preparado

`comparar.ts` acepta un manifiesto `modalidad: "servicio"` para una sola serie y un solo brazo. Reutiliza el calendario, los acuses y la conciliación del ejecutor focal. El servicio y sus sesiones deben existir antes de iniciar el comando; el ejecutor no prepara calibración, no crea permisos y no inicia motores.

La corrida guarda `servicio-focal.json`. Es una comprobación de integración HTTP, no una comparación A/B ni una aceptación física. Si `/api/estado` devuelve `x-sircle-doble: 1`, aborta. Si no hay esa marca, informa el motor como `desconocido`; quitar la marca no demuestra Qwen ni la vigencia del descriptor, sensores o cgroups.

Manifiesto mínimo (reemplazar los marcadores por una sesión e intento de ensayo ya preparados):

```json
{
  "modalidad": "servicio",
  "calendario": {
    "serie": "L",
    "corteMs": 1000,
    "ofertas": [{
      "referencia": "control-01",
      "desdeMs": 0,
      "hastaMs": 1000,
      "identidad": "actor-01",
      "intento": "<intento-preparado>",
      "agente": "lr",
      "sesion": "estudiante-01",
      "revision": 1,
      "accion": "entrevista",
      "texto": "<pregunta-de-control>",
      "clave": "control-01"
    }]
  },
  "brazo": {
    "id": "B",
    "revision": "<sha-git-de-40-hex>",
    "puerto": 8081,
    "sesiones": { "estudiante-01": "sircle_sesion=<cookie>" }
  }
}
```

Quitar el espacio final del marcador SHA y usar la revisión efectiva del checkout. Correr desde la raíz del repositorio:

```sh
node --experimental-strip-types pruebas/capacidad/comparar.ts \
  --manifiesto /ruta/privada/servicio.json --salida /ruta/nueva/evidencia
```

No guardar cookies ni datos de sesión en evidencias compartidas. Para medir visibilidad docente, agregar `docente` y una política `observaciones` compatible con `observarVisibilidad`; la observación necesita el ID lógico de la entrega y su hora de commit para determinar la ventana. Un simple acuse HTTP o la ausencia de la marca del doble no los sustituye.

## E12 por HTTP con estado docente

El camino `modalidad: "e12_http"` acepta un intento ya preparado por la API normal y envía exactamente un POST de entrega. Antes del POST exige `/api/estado.despacho.disponible` y una marca de preparación válida en `preparacion` que coincida con modelo, digest y generación fijados. No crea un vector, permiso ni entrega de prueba. Desde t0 anterior al POST observa la lista docente y, al primer ID de evaluación, el detalle íntegro. Después lee la traza con la sesión docente y coteja juicios, citas y traza con el fixture de oráculo.

El fixture y el manifiesto deben quedar bajo acceso privado. Ejemplo de forma:

```json
{
  "modalidad": "e12_http",
  "modo": "ordinario",
  "api": "http://127.0.0.1:8081",
  "preparacion": "http://127.0.0.1:11434/sircle/motor/preparado",
  "intento": "<intento-preparado>",
  "actividad": "<actividad-asignada-al-docente>",
  "revision": 7,
  "clave": "e12-http-01",
  "estudiante": "sircle_sesion=<cookie-estudiante>",
  "docente": "sircle_sesion=<cookie-docente>",
  "modelo": "qwen3.5:4b",
  "digest": "<sha256-del-modelo>",
  "referencias": { "inicio": "<turno-id>", "presion": "<medicion-id>", "ecg": "<informe-id>" },
  "oraculo": "backend/tests/fixtures/evaluacion/uno_de_cuatro.json"
}
```

La fase preparatoria debe crear el intento y sus evidencias (turno, medición, informe ECG y borrador clínico), asignar el docente y registrar sus cookies y los IDs opacos de las tres fuentes. El ejecutor no reconstruye esa fase, no sustituye los IDs y no corrige el estado de calibración. Si cambia la preparación, se fija otro manifiesto y se conservan esas referencias nuevas. El oráculo B coteja también la rúbrica y la prioridad `hipotesis-2` con su cita ECG.

`modo: "ordinario"` exige que el backend reporte despacho disponible. `modo: "ensayo"` permite continuar sólo si la API reporta `ensayo_restringido`; el despacho de la entrega y la comprobación exacta del vector siguen en el servicio. Antes de usar ese modo, la preparación externa tiene que fijar el mismo actor, intento, evidencia, revisión, rúbrica, plantilla y vector que se enviarán. El proceso del ejecutor no genera ni instala ese vector. Si el actor o sus IDs no coinciden con el descriptor, la entrega puede quedar pendiente y la observación no cumplirá; conserva ese resultado como límite de preparación.

```sh
node --experimental-strip-types pruebas/capacidad/comparar.ts \
  --manifiesto /ruta/privada/e12-http.json --salida /ruta/nueva/e12-http
```

`e12-http.json` separa el acuse de entrega, visibilidad docente (lista/detalle y tiempo), cotejo del oráculo y señales de preparación/traza. Aunque la marca inicial/final, disponibilidad del dispatcher y modelo/digest de la traza concuerden, `motorRealAcreditado` permanece falso: esos datos no prueban independencia física, cgroups ni sensores. La visibilidad tiene su propio dictamen. Si el POST falla después de salir, no reintenta; registra el envío incierto sin atribuir una entrega confirmada. `pruebas/capacidad/e12-http.test.ts` comprueba el flujo contra HTTP loopback, el ensayo restringido explícito, sondeos omitidos tras un acuse lento y el rechazo previo al POST cuando la marca identifica un doble.
