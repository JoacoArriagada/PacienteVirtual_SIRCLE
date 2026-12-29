# T139 · Replay aislado con referencias opacas

## Alcance

Se creó una copia temporal de ensayo desde `Servidor::nuevo()` y se vinculó cada rótulo V01–V17 con un `operacion_id` recién creado. La asociación quedó escrita en el control cuando se reservó cada operación. No se buscó ni se inventó una correspondencia entre esos IDs nuevos y las trazas históricas de T068.

La [tabla CSV](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261221-T139-replay/datos/correlacion-replay.csv) conserva por fila la referencia opaca, el ID nuevo, hecho candidato, familia, SHA de fuente, decisión y motivo de la revisión de origen. También separa el motivo observado en la traza nueva. No incluye preguntas, respuestas, pasajes, identidades del ensayo ni cookies.

## Resultado del control

Comando final:

```sh
cd backend
cargo test --features dobles-m02 --test diagnostico_trazas correlaciona_referencias_opacas_con_replay_aislado_sin_exportar_conversacion -- --nocapture
```

Resultado: código 0; 17 filas, 17 referencias opacas y 17 IDs de operación distintos. Diez casos registraron selección rápida en la traza docente; los diez hashes de fuente expuestos por la traza coincidieron con el SHA de la fila. Siete casos persistieron rechazo sin despacho; el control confirmó cero llamadas al endpoint de chat. El acceso a trazas rechazadas fue denegado al estudiante.

En los siete rechazos, `fuente_sha256_verificada_en_traza` queda vacía porque la ruta de rechazo no incluye hecho ni fuente. El sidecar conserva el candidato, familia y hash del CSV sanitizado, y el control coteja esos metadatos con `revisiones.json` y la revisión de fuente del hecho en la copia. Los motivos históricos y los motivos de la nueva traza se mantienen en columnas distintas; la prueba no afirma que sean equivalentes.

El control usa consultas sintéticas derivadas de la clasificación sanitizada y una fixture temporal. El motor HTTP es un doble local configurado para fallar si se invoca, y los trabajadores IPC se usan solo para comprobar las rutas de rechazo; el contador de llamadas termina en cero. No se exportó conversación y no se accedió al corpus C sellado.

## Límite histórico y dependencias

La revisión original de T068 conserva la huella `a61cf8d9b5aa6eb1e96c0d57ca8eb1da74d569f5c8ba717248779efcf79fa188`, pero la copia de revisión disponible en `.git/flujo-m02/revision-ciega` y `I4/revision-ciega.csv` es otra hoja, SHA `d46783e4a95e5b679a9c7331948107378ab62c1fdd4e8f1cd1b4a74ce4774766`; no contiene IDs de operación. `I4/datos/rutas.csv` conserva brazo, control, ruta y estado, tampoco IDs. Por tanto, el expediente nuevo acredita un crosswalk **V→operación nueva en copia**, no el crosswalk **V→traza histórica**.

T137 está cerrada. T102 y T138 siguen abiertas en la matriz consultada; T139 depende de T137 y T138. Este artefacto queda como preparación trazable y no cambia la marca de T139.

## Registro de ejecución y reanudación

| Control | Expectativa | Resultado | Causa | Reanudación |
|---|---|---|---|---|
| Primera ejecución del comando final en sandbox | Abrir el mock HTTP loopback y correr 17 filas | `PermissionDenied` al enlazar `127.0.0.1:0`, antes de iniciar filas | El sandbox restringe sockets locales | Ejecución ampliada aprobada, limitada al comando `cargo test`; el test avanzó |
| Ejecución ampliada 1 | Armar controles de rechazo para LR, Nannu y Dan | Falló al armar el segundo contraste | El planificador admite un contraste por instancia | Crear un estado aislado por rechazo; se mantuvo un solo contraste por instancia |
| Ejecución ampliada 2 | Crear un intento nuevo para cada V | La segunda alta de LR devolvió 200 y el control esperaba 201 | La fixture reutilizaba estudiante con intento activo | Usar una identidad sintética aislada por referencia V |
| Ejecución final ampliada | Completar las 17 filas, cero despachos y IDs únicos | 1 prueba pasada, 17/17 filas; 10 selecciones, 7 rechazos; cero llamadas al chat | — | Control completado; T139 continúa pendiente de dependencias y de cualquier aceptación del alcance de replay |

## Evidencias y huellas

- [CSV de correlación nueva](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261221-T139-replay/datos/correlacion-replay.csv)
- [JSONL de salida saneada](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261221-T139-replay/datos/correlacion-replay.jsonl)
- [Test reproducible](../../../../backend/tests/diagnostico_trazas.rs)
- Fuente de metadatos saneados: [diagnosticos.csv](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261219-T139-preparacion/datos/diagnosticos.csv).
- SHA de la revisión histórica mencionada en la preparación: `a61cf8d9b5aa6eb1e96c0d57ca8eb1da74d569f5c8ba717248779efcf79fa188`.

## Actualización de cierre · 22 dic 2026

T102 y T138 ya están cerradas en `tasks.md`. El replay de esta copia sirve como evidencia nueva trazable para T139: las referencias V01–V17 se enlazan con operaciones distintas creadas durante el ensayo, con fuente/familia y decisión verificables. El expediente no reconstruye IDs históricos ni afirma una equivalencia con trazas antiguas. El SHA256SUMS de este directorio se recalculó tras incorporar esta actualización.
