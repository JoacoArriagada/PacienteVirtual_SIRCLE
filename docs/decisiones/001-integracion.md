# Decisiones de integración

| Decisión | Motivo y verificación |
|---|---|
| Extender el historial SQLite de develop | Las posiciones 27 y 28 tuvieron otro contenido en el prototipo. La prueba de migración abre ambos esquemas bajo números coincidentes y comprueba el tratamiento esperado. |
| Mantener el catálogo completo y copiar tres escenarios a la imagen | El repositorio conserva la procedencia y la imagen incorpora las fuentes necesarias. La preparación coteja sus huellas. |
| Resolver respuestas inequívocas por catálogo | La ruta rápida evita ocupar el motor y exige hechos autorizados. Los controles del catálogo comprueban equivalencia, aislamiento y cambio de versión. |
| Conceder permiso y autorizar envío por separado | La cola conserva una reserva cuando queda incierto el término físico. Las pruebas de concurrencia y retorno comprueban el estado y la ausencia de envíos repetidos. |
| Procesar la evaluación de forma diferida | La entrega puede confirmarse antes del borrador. Las pruebas de reversión comprueban la unidad de evaluación, revisión y traza. |
| Habilitar Qwen bajo condiciones verificadas | El despacho depende de memoria, sensores, identidad del modelo y calibración. La API informa su disponibilidad y la causa de protección. |
