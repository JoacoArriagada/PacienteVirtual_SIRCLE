# T139 · Preparación de diagnóstico sanitizada

## Evidencia reutilizada

La revisión ciega T068 está custodiada y validada (17 registros; SHA-256 `a61cf8d9b5aa6eb1e96c0d57ca8eb1da74d569f5c8ba717248779efcf79fa188`). T069 verificó procedencia, selección y reversión del subconjunto de ensayo vigente. Se conservaron los 17 registros como referencias opacas V01–V17 y se extrajeron solo dimensión, decisión, familia, huella de fuente y código de motivo en [diagnosticos.csv](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261219-T139-preparacion/datos/diagnosticos.csv). No se copiaron preguntas, respuestas ni pasajes; el corpus C sigue sellado.

Las categorías preliminares distinguen selección, referente, cobertura y validación. Las decisiones de aceptación coinciden con las cinco familias autorizadas en `backend/src/modules/entrevista/catalogo/revisiones.json`; los rechazos quedan fuera de las reglas. T137 mantiene separadas la activación y reversión de las altas nuevas.

## Límite de cierre

Esta hoja no atribuye V01–V17 a operaciones persistidas de `trazas_turno` o `trazas_evaluacion`: el expediente ciego no contiene IDs de operación correlacionables con esas trazas en el candidato actual. La traza de entrevista expone origen, hecho, sugerencia e intención; la de evaluación expone invocación, criterios aplicables, acuses y procedencia. Antes de activar una versión nueva se requiere reconstruir el diagnóstico sobre referencias opacas de esas rutas, incluir fuente y familia, y revisar cada aceptación o descarte en copia aislada.

T139 permanece abierta. T138 tiene controles dirigidos nuevos, pero su dependencia funcional T102 sigue abierta; T140 y T141 también esperan este cotejo. No se activa ni modifica catálogo alguno en este expediente.
