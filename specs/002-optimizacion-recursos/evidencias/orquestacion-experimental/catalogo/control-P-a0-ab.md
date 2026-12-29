# Control de estado y conductor HTTP P (sin ejecución de servicio)

## Control reproducible ejecutado

`control_estado_P.py` compara cada fixture de importador con la respuesta del antecedente, verifica el SHA del fixture y el hash del `sp_actor` contra `source-lock.json`, y coteja las tres preguntas con `P-predicates.json`. También lee A0 en `ee733de7a03083c3c1492aba041c21ed16ab37de` y la implementación actual: ambos acotan el historial propio por caso, versión clínica, fase y hablante; solo la implementación actual requiere y proyecta `referencias_turno` para B.

Resultado: `PASS_FIXTURE_AND_SOURCE_SHAPE`, 3/3 actores. El control no crea DB ni modifica filas, no ejecuta binarios y no demuestra respuestas HTTP ni equivalencia funcional del modelo. El mapeo completo de A0/A/B, incluidos versión y source bytes, sigue siendo un prerrequisito del control de runtime. Para cada réplica el único turno sembrado debe tener exactamente el mismo ID lógico, caso, fase, hablante, prompt/respuesta y fuente; B agrega el vínculo de procedencia al mismo hecho.

Durante este control corregí en `estado-inicial-P.json` el SHA de origen Nannu al valor exacto de `source-lock.json`. El hash previo no correspondía al `sp_actor` P02. La respuesta seed ya coincidía con la fixture; `validate_p.py` vuelve a revisar el hash del estado.

`pruebas/capacidad/fixtures/equivalencia_focal.rs` queda solo como referencia: cubre HTTP mock/idempotencia y selección LR con una pregunta distinta, sin estado contextual presembrado ni los otros actores. No se ejecutó porque requiere compilar.

## Cotejo SQLite efectivo de seed y candidatos

`control_estado_candidaturas_sqlite.py` construye nueve bases temporales mínimas (tres actores × A0/A/B) desde fixtures autorizadas P, sin importar ni copiar una base que pudiera contener otra familia. Corre en SQLite los predicados de alcance de la consulta legacy de `contexto::entrevista`, el alcance de hechos de `hechos::candidatos_para` y el join de referencias de `contexto::proyectar`. El seed lógico queda idéntico por brazo en caso, versión de ensayo derivada del SHA P, source hash, hecho, fase, hablante, pregunta y respuesta.

Resultado `PASS_SQLITE_FIXTURE_SCOPE`: 3 actores, 9 estados. Las consultas legacy excluyen turnos de fase/agente incorrectos; B excluye referencias de fase/voz incorrectas. El hecho-oráculo está entre candidatos en los tres brazos. B reduce la lista al candidato pertinente; A0/A conserva el conjunto completo de hechos para voz propia (LR tiene otro candidato familiar; Nannu excluye el hecho contestado por Acompañante). Por tanto, lo equivalente aquí es el seed y la disponibilidad/identidad del hecho-oráculo; no afirmo igualdad de tamaño de candidatos internos. El script ejecuta SQL sobre DB sintética mínima, no invoca `Router` ni el código Rust en proceso.

## Conductor preparado, inerte por defecto

`conductor_http_P.py` es un sondeo de tres preguntas públicas, uno por actor y brazo, para intentos independientes ya presembrados. No inicia A0/A/B ni arranca/carga el motor. Antes de enviar verifica `/api/estado`, una sola fila previa exacta, caso/fase y hablante. Registra por separado readiness, preestado, latencia HTTP de la oferta y el acuse; el tiempo de arranque y carga del modelo debe proceder de medición externa y no se suma a la latencia de oferta.

El comando de ensayo local sin peticiones es:

```sh
python3 conductor_http_P.py conductor-http-P-ejemplo.json
```

Para enviar se necesita un archivo de configuración privado y real, snapshots frescos por cada brazo y autorización de ventana; el script requiere opt-in explícito `--send`. No guardes cookies en este paquete. Cada POST muta su intento y el script no reutiliza uno entre brazos.

Esto es un control focal de oráculo, no el calendario T005 completo ni el cierre SC-15. T005 requiere la oferta/protocolo fijados y campaña física apropiada; no debe saltarse T005/T115/T121 ni usarse este sondeo para aceptar rendimiento.
