# Checklist de calidad de la especificación · Módulo 02

**Propósito.** Revisar la calidad y la cobertura de los requisitos de Optimización de recursos y arquitectura de agentes antes de la planificación.

**Fecha** 2026-12-16 · **Especificación** [002-optimizacion-recursos](../spec.md) · **Referencia** [Constitución 2.3.0](../../../.specify/memory/constitution.md)

Cada marca acredita una revisión documental. Los resultados del producto y del piloto requieren evidencia posterior.

## Calidad del contenido

- [x] CHK001 Se describe el comportamiento sin introducir decisiones de implementación. Las restricciones técnicas heredadas y la identificación del entorno histórico están delimitadas.
- [x] CHK002 Cada historia explica el beneficio para estudiante, docente o responsable de la práctica.
- [x] CHK003 El recorrido y los resultados se entienden sin conocer el código. Los conceptos de espera, intención, permiso y turno útil tienen una explicación.
- [x] CHK004 Están presentes las historias priorizadas, pruebas independientes, escenarios, casos extremos, requisitos, entidades, resultados medibles y supuestos.

## Integridad de los requisitos

- [x] CHK005 El documento está libre de marcadores de aclaración y campos de plantilla pendientes.
- [x] CHK006 Cada requisito distingue un comportamiento verificable y una condición de aceptación inequívoca.
- [x] CHK007 Los criterios de éxito indican cantidades, límites, plazos, recuentos o comprobaciones de calidad observables.
- [x] CHK008 Los resultados medibles pueden juzgarse sin depender de un lenguaje, proveedor, herramienta o algoritmo concreto.
- [x] CHK009 Los escenarios de aceptación identifican situación inicial, acción y resultado esperado.
- [x] CHK010 Se contemplan carreras, sesiones caducadas, referencias ambiguas, contexto insuficiente, presión de recursos, fallos parciales y recuperación.
- [x] CHK011 Los límites distinguen lo heredado de M01, el alcance del piloto, la evidencia histórica y las exclusiones.
- [x] CHK012 Se declaran dependencias, supuestos de aceptación, condiciones de comparación y responsabilidades.

## Preparación de la funcionalidad

- [x] CHK013 Cada requisito funcional y no funcional tiene criterio de aceptación, problema P01–P06, principio constitucional y fuente rastreables.
- [x] CHK014 Las historias cubren la práctica de LR, las voces de los otros pacientes, ambas rutas, evaluación, recuperación, uso compartido y mejora supervisada.
- [x] CHK015 Los criterios permiten decidir si se alcanzan las metas de rendimiento, calidad, seguridad, resistencia y eficiencia para cada perfil.
- [x] CHK016 El documento se mantiene en el alcance funcional y sus restricciones, sin algoritmos definitivos, contratos nuevos, planificación ni implementación.

## Notas de revisión

- En la primera revisión quedaron abiertos CHK006 y CHK013. En A05, «se usa la ruta contextual» permitía confundir una prueba simulada con la aceptación real. En SC-05, «menos inferencias por turno útil» requería aclarar el caso sin turnos útiles.
- En la segunda revisión se comprobó que A05 y SC-04 exigen una inferencia real trazable y que «Si alguna versión carece de turnos útiles, la comparación no acredita ahorro» resuelve la ambigüedad de SC-05. También se verificaron los enlaces y las nueve tablas.
- **Tercera revisión · 2026-12-16.** Se contrastaron las [cinco aclaraciones](../spec.md#session-2026-12-16) sobre optimización frente a M01, memoria, contexto autorizado, enrutamiento por intención y capacidad compartida con la Constitución 2.1.1. La [escalabilidad horizontal futura](../spec.md#extensibilidad-y-escalabilidad-horizontal-futura) conserva las garantías de los principios IV, VI, IX y XII. Replicación, balanceo, múltiples motores y autoescalamiento quedan fuera de M02. Se reevaluaron en particular las siguientes casillas.
  - **CHK006.** FR-014–FR-019 y A08–A10, A14 permiten verificar admisión, orden, permiso previo al contexto y progreso del Evaluador mediante SC-06 y SC-10.
  - **CHK007.** El protocolo opcional de SC-05, SC-07, SC-12 y SC-15 compara M01 y M02 a 6 GiB de servicios en condiciones equivalentes. Deben disminuir la RAM, el p95 de entrevista y las inferencias por turno útil, y aumentar la capacidad funcional sin regresiones injustificadas.
  - **CHK012.** «Supuestos, dependencias y límites» y «Comparación reproducible» identifican al responsable técnico, las condiciones del anfitrión, el perfil de carga y los datos necesarios para acreditar una mejora.
  - **CHK015.** «Perfiles y alcance del dictamen» y SC-01–SC-16 distinguen la aceptación por perfil del piloto 2–2–1, el estrés y la exploración. La revisión confirma la cobertura documental. La mejora y el cupo de cinco siguen pendientes de evidencia.
- **Resultado documental** 16 de 16 criterios satisfechos. Las ocho historias y 23 escenarios se relacionan con 30 requisitos funcionales, ocho no funcionales y 16 criterios de éxito. Sin aclaraciones pendientes. El piloto de cinco estudiantes y la comparación de rendimiento quedan por validar.
