# I6 · auditoría dirigida de T091–T104

## Identificación y método

- Fecha de revisión: 2026-12-21.
- `HEAD`: `de5436e193d1d2aaf1ce0f07b023db7e3408afac`.
- El árbol estaba modificado por instrumentación paralela de T090 y el ensayo de correlación T139. La huella del diff rastreado al momento de cerrar esta auditoría fue `5e5edb2b0ca3696abd0af19fe138aa54430108d88478efbf058cdd9cd88eeba3`.
- Hashes de los cuatro archivos de prueba y del guion docente se guardan en `pruebas/resultados.json`.
- No se modificó `tasks.md` ni se abrieron datos clínicos sellados.
- Prueba dirigida: `CCACHE_DISABLE=1 cargo test --offline --locked --manifest-path backend/Cargo.toml --features dobles-m02 --test recuperacion_e22 --test agente_evaluador --test version_rubrica --test visibilidad -- --quiet`.
- Resultado: código 0; recuperación E22 22/22, evaluador 18 aprobadas y 2 ignoradas, versión de rúbrica 1/1 y visibilidad backend 1/1. Los casos ignorados necesitan Ollama/Qwen real.
- Control sintáctico: `node --check frontend/scripts/verificar-revision-docente.mjs`; código 0. Esto no ejecuta navegador ni prueba el flujo.

## Estado por tarea

| Tarea | Resultado auditado | Falta para cierre |
|---|---|---|
| T091 | Cobertura dirigida fuerte: migración desde copia v28, empates de `creado_en`, llegadas nuevas, FIFO por llegada y secuencia, reenvío/reinicio, resultado tardío, fallo permanente y reintento seguro. | Depende de T090 y de enlazar esta evidencia con la oferta M fijada. Los casos Qwen no sustituyen las ramas de recuperación con motor real donde el plan las exige. |
| T092 | El doble valida traza correlacionada, rúbrica congelada, crédito/citas propios, error, omisión y acuse sin evento; `version_rubrica` prueba versiones distintas. `coteja_e12_a_y_b_con_doble_sin_activar_qwen` compara cuatro criterios para A y B, mantiene primero la contradicción del ECG y comprueba una invocación autorizada. | T090 pendiente. Los dos controles Qwen están ignorados. Explicitar en la evidencia que B queda como 1 acierto, 2 errores y 1 omisión (tres brechas) en vez de inferir tres errores. |
| T093 | Pasa la proyección backend de visibilidad, fase y propietario. El script de revisión docente pasa sintaxis. Prueba backend complementaria cubre rectificación, publicación, post pendiente y acceso asignado. | Falta repetir `verificar-revision-docente.mjs` contra este candidato en una pila y una base aisladas. El recorrido histórico sobre `c68fa...` no acredita el árbol actual. |
| T094 | La prueba parte de una copia v28, migra a v29, repite migración, compara estados heredados, secuencias, índice, FK e integridad; la copia original permanece en v28 y sin columnas nuevas. | La prueba conserva la copia v28 como reversión segura, pero no ensaya arrancar una versión anterior contra datos nuevos ni una reversión lógica sobre copia. Añadir el ensayo reversible exigido por el modelo. |
| T095 | Llegada UTC y secuencia persisten al reenvío/reinicio; se conserva la primera llegada/ciclo. FIFO usa llegada y secuencia aun cuando `creado_en` favorece otro orden; reactivación y recepción posterior mantienen la cola. | Cierre condicionado a T094/T090. Adjuntar estos oráculos a la oferta y preservar el resultado original si hay incumplimiento de plazo. |
| T096 | La suite cubre liberación y toma nueva tras fallo transitorio probado, falla permanente a manual, y en unidad dos reintentos a 15/30 s más bloqueo de incertidumbre. | Cierre condicionado a T095. No confundir sondeos con intentos de inferencia; las pruebas los distinguen. |
| T097 | Hay control unitario a 240 s, aviso sin paso a manual con ejecución activa, retención de resultado tardío y cierre manual de salida inválida. | Falta oráculo explícito de los límites de 480 s inicial y 240 s reactivado (incluidos los bordes), más el resultado tardío válido conciliado una sola vez en el escenario exigido. |
| T098 | Pruebas distinguen omisión, error, no evaluable, incidencia sin descuento y el caso sin criterios aplicables que termina sin invocar IA. | Cierre condicionado a T097; la traza ya contiene estas diferencias. |
| T099 | Hay trazas cerradas con IDs y citas propias y validación de salida. | No se acredita por prueba ni por medición que la entrada se compacte sin clonar la entrega, ni el comportamiento de exceso indispensable de presupuesto. Falta evidencia dirigida; copias/bytes ausentes en T090 tampoco lo resuelven. |
| T100 | E12 de doble enlaza una inferencia con una evaluación, revisión inicial, traza y finalización; pruebas de rectificación conservan la versión anterior y el motivo. | Cierre condicionado a T099 y a mantener atomicidad en el candidato final. |
| T101 | Recuperación verifica docente asignado, motor, motivo/ciclo, reenvío idempotente, 200/409, un solo ciclo y ausencia de duplicado. | Cierre condicionado a T100 y al recorrido UI de T093/T102. |
| T102 | La ruta funcional backend de revisión/publicación prueba versiones, rectificación motivada y ocultación hasta decidir post. | Falta el recorrido docente actual en navegador y la comprobación de recuperación mostrada solo en estado manual. |
| T103 | El E12 de doble cubre cuatro criterios A/B; en B son 1 acierto, 2 errores y 1 omisión, prioriza contradicción ECG. El E22 dirigido pasa. | No hay par integrado M/E12/E22 posterior a T102. La M de 75/75 y tres entregas visibles se conserva como serie anterior; el ensayo comprimido solo valida instrumentación. Distinguir doble y motor real; la falta de Qwen no se rellena por inferencia. |
| T104 | Se localizaron expedientes y huellas para indexarlos. | Puerta bloqueada por T103 y por el cierre de los criterios funcionales pendientes. Enlazar el dictamen por entrega, índice y matriz solo después del recheck completo. |

## Fallos y reanudación

No hubo fallo funcional en la ejecución dirigida ampliada. La ejecución necesita permiso de loopback local porque estos tests crean listeners; sin ese permiso el sandbox puede terminar en `PermissionDenied` antes de los casos. La repetición autorizada terminó con código 0. Los dos casos Qwen se omitieron de forma declarada, no por fallo.

No se lanzó el guion de navegador porque requiere una aplicación en `http://127.0.0.1:8080`, una base preparada para rectificación/publicación y un Chromium definido por `SIRCLE_CHROMIUM`. Para reanudar T093/T102, iniciar la pila desechable con base aislada, fijar esa variable al ejecutable disponible, ejecutar el guion con un directorio nuevo y registrar capturas, respuestas, SHA de guion/backend y checksums. No usar el expediente `c68fa...` como verificación del candidato actual.

La suite se ejecutó sobre `HEAD` más árbol de trabajo modificado. Los hashes de los archivos de prueba se guardan junto al resultado; repetirla después de congelar el candidato que cierre T090/T102 antes de editar las marcas de tareas.
