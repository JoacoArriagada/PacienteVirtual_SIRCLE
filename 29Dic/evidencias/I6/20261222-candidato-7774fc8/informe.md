# I6 · candidato funcional `7774fc8`

## Revisión y suite limpia

La revisión es `7774fc8fe3e386bf955eb730e66d44507e214cba`. Se ejecutó desde `/tmp/m02-candidate-7774fc8`, con `git status --porcelain` vacío antes y después. La suite completa offline terminó con código 0: 39 suites, 214 aprobadas, 0 fallidas y 11 ignoradas. Las ignoradas dependen de Qwen real/Ollama, fixtures históricas o pasos experimentales; no se cuentan como aprobadas. El detalle, los comandos, las huellas de fuente y la reanudación de cuota están en [resultados](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261222-candidato-7774fc8/pruebas/resultados.json).

La primera compilación con target duplicado en `/tmp` agotó la cuota antes de iniciar pruebas. Un segundo intento con el target existente y el `TMPDIR` predeterminado dejó ocho unitarias fallando por `Disk quota exceeded` al crear bases temporales. Se reanudó con `TMPDIR` dentro del workspace; la suite final pasó. Se retiró solo el target incompleto del worktree temporal.

## T090 · preflight corto del candidato

Antes de la repetición completa se ejecutó el test M con escala temporal 0,05: pasó en 47,63 s. El esquema fue `user_version=29`, 78 objetos y SHA canónico `07ebecde79bd9493fc39a9386f61277dd26501ccfa1e998dd8c7977fe6593b84`. La oferta lógica conservó `d48855427e47ec88f5b770ab21954bdfef16973e27b46fc6faa1cdeec897e1be`.

Se confirmaron 75/75 operaciones, 72 entrevistas útiles y 3/3 entregas visibles. El observador registró 810 eventos, 81 solicitudes HTTP correlacionadas, cero registros inválidos y 75 filas CSV con CPU SQLite atribuible (1.143.318 µs acumulados). `copias_bytes` y `sondeos_internos_sqlite` quedan vacíos en las 75 filas, según contrato. Los tokens de 32 caracteres de `medicion.json` y `observador.txt` se transformaron de forma estable en referencias `ref-<digest>`; el guion de saneamiento conserva la correlación y verifica los 75 valores de CPU y ambas ausencias.

El preflight comprimido valida correlación, contadores y saneamiento. No equivale a las tres ventanas de cinco minutos ni acredita capacidad, Qwen real o SC-15. Véase [expediente del preflight](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261222-candidato-7774fc8/T090-preflight/sanear.py) y sus archivos `metricas.csv`, `medicion.json`, `oferta-fijada.json`, `esquema.json` y `entregas.json`.

## T095–T102 · evaluación, recuperación y publicación

| Tarea | Evidencia del criterio funcional |
|---|---|
| T095 | E22 verifica primera llegada, secuencia durable, reenvío, orden invertido y reapertura/reinicio. La llegada legada sigue explícitamente no verificada. |
| T096 | E22 cubre los dos reintentos, espera 15/30 s, toma y permiso nuevos y evita repetir una ejecución incierta. |
| T097 | E22 y unitarias cubren aviso a 240 s, barrera, salida tardía y cortes exactos de 480 s inicial/240 s reactivado con reloj controlado. No se esperó 240/480 s de pared. |
| T098 | `agente_evaluador` conserva una entrada basada en la entrega/rúbrica congelada; el post real insertado después y la mutación de medición viva no alteran la proyección. No aplicable no llama al doble; incidencia no descuenta automáticamente. |
| T099 | El `Arc` de la entrada se comparte sin clonación profunda. El exceso del Evaluador se detecta bajo permiso y devuelve `RevisarEvaluacion` sin `ControlDespacho`; no se ejecutó Qwen real. |
| T100 | E22 cubre evaluación/revisión/traza únicas bajo concurrencia. Un trigger de fallo de traza revierte la transacción, conserva el trabajo para revisión técnica y no confirma la ejecución. `ultima()` consulta por orden descendente y límite 1. |
| T101 | E22 verifica docente asignado, conflicto, ciclo único, idempotencia del acuse y ausencia de una segunda llamada. El estado de salud se prueba con doble local. |
| T102 | [Recorrido docente Playwright](../20261221-T102-replay/informe.md) está cotejado con sus huellas del SHA `2fd35868ec2e1490220b9ce17950930320db37b9`: rectificación motivada, publicación tras post, visibilidad al titular y 403 al docente ajeno. El control positivo del handler real está en E22. |

Las pruebas funcionales quedaron incluidas en la suite limpia del candidato `7774fc8`; los nombres, hashes y recuentos están en [resultados](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261222-candidato-7774fc8/pruebas/resultados.json). Las pruebas de navegador reutilizadas se identifican con su SHA `2fd`, no se atribuyen a `7774fc8`.

## T103 · repetición comparada posterior a T102

La serie M completa del 22 dic aprobó en este candidato: 75/75 confirmadas, 72 entrevistas útiles y tres entregas visibles; la oferta lógica y el esquema 29/78 coinciden con la serie preservada del 21 dic. E12 A obtuvo 3 aciertos y 1 omisión; E12 B, 1 acierto, 2 errores y 1 omisión, con la contradicción del ECG como primera prioridad. La lectura de las revisiones iniciales observó 9.000/10.000 y 7.000/10.000, respectivamente, y cita de registros del propio intento en 8/8 criterios por clase. E22 pasó 23/23. El detalle y los pares están en [informe T103](../20261222-T103-candidato-7774fc8/informe.md).

## T104 · puerta I6

La evidencia M fija `user_version=29`, conserva 75/75 confirmaciones sin pérdida y registra tres entregas durables. En cada entrega, los eventos saneados muestran exactamente una selección, una toma y un commit de evaluación; las tres entregas aparecen visibles. La visibilidad desde el acuse fue 1.021,433 ms, 1.017,774 ms y 1.021,844 ms, inferior a 240 s en los tres casos; se conserva cada observación en el [CSV M](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261222-candidato-7774fc8/T090-completa/metricas.csv). E12 aporta ambas clases con créditos calculados y citas propias 8/8. No se observan pérdidas, duplicados ni acceso de docente ajeno en los controles enlazados. Con dobles locales queda cerrada la puerta funcional EV06/EV11/EV12; Qwen real, la medición física y SC-15 siguen sin demostrarse.

## Alcance

No se usó Qwen real, no se arrancó Compose ni se verificó capacidad física. No se infieren mejoras de capacidad ni SC-15. Las ausencias de copias y sondeos siguen como tales. C sellado y los originales permanecen bajo custodia.
