# Utilización de Spec Kit en Paciente Virtual SIRCLE

**Fecha del inventario:** 16 de diciembre de 2026.  
**Raíz del proyecto:** `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE`  
**Rama observada:** `feature/prototipo`.  
**Alcance:** inventario del estado de los archivos locales de Spec Kit y de su documentación asociada. Las marcas son las registradas en los documentos; no se ejecutaron de nuevo las pruebas ni se verificó cada evidencia.

## Respuesta directa: módulo y estado

El módulo documentado es **módulo 01: simulación clínica**, identificado en Spec Kit como **`001-simulacion-clinica`**. El README, la especificación, el plan y las tareas lo identifican así. Se encontró un único directorio de funcionalidad dentro de `specs/`: `001-simulacion-clinica`. El `001` identifica la funcionalidad y aquí coincide con el módulo 01; no es por sí mismo una etapa del flujo de Spec Kit. La implementación ya tiene tareas y evidencias, y según el registro de tareas está en la **aceptación del hito 4**, con estudios de capacidad posteriores todavía pendientes. Esto no equivale a afirmar que el módulo haya sido aceptado formalmente.

La constitución, la especificación aclarada, el plan, la lista de comprobación, el modelo de datos, la investigación, los contratos, la guía de aceptación y las tareas **ya existen**. No encontré un informe persistido llamado `analyze.md` en la estructura de Spec Kit; el documento de prompts contiene una instrucción para ejecutar el análisis y el proyecto también cuenta con un acta de auditoría técnica. Esos documentos no prueban que exista un informe completo y vigente de `$speckit-analyze`.

## Rutas exactas de los artefactos

| Elemento | Directorio absoluto | Archivo absoluto | Estado y función |
| --- | --- | --- | --- |
| Constitución | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/.specify/memory` | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/.specify/memory/constitution.md` | Existe. Versión 1.0.0, ratificada y con última enmienda indicadas el 25-11-2026; contiene seis principios. |
| Especificación | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/specs/001-simulacion-clinica` | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/specs/001-simulacion-clinica/spec.md` | Existe; ocho historias, FR-001–FR-013, SC-001–SC-007 y escenarios E01–E24. |
| Aclaraciones | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/specs/001-simulacion-clinica` | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/specs/001-simulacion-clinica/spec.md` | Están integradas en la sección «Aclaraciones» de la especificación, no en un archivo separado. |
| Plan técnico | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/specs/001-simulacion-clinica` | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/specs/001-simulacion-clinica/plan.md` | Existe; organiza el trabajo en cuatro hitos. |
| Tareas | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/specs/001-simulacion-clinica` | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/specs/001-simulacion-clinica/tasks.md` | Existe; 84 tareas T001–T084, con dependencias, criterios de cierre e índices de evidencia. |
| Lista de requisitos | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/specs/001-simulacion-clinica/checklists` | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/specs/001-simulacion-clinica/checklists/requirements.md` | Existe; 16 de 16 casillas marcadas. Evalúa la calidad de la especificación, no es un acta de aceptación del producto. |
| Modelo de datos | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/specs/001-simulacion-clinica` | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/specs/001-simulacion-clinica/data-model.md` | Existe; entidades y reglas de integridad. |
| Investigación | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/specs/001-simulacion-clinica` | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/specs/001-simulacion-clinica/research.md` | Existe; decisiones técnicas y revisión constitucional de diseño. |
| Guía de inicio y aceptación | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/specs/001-simulacion-clinica` | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/specs/001-simulacion-clinica/quickstart.md` | Existe; pasos de verificación y aceptación en el equipo del profesor. |
| Contrato HTTP | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/specs/001-simulacion-clinica/contracts` | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/specs/001-simulacion-clinica/contracts/api.md` | Existe; contrato previsto de la API. |
| Contrato de agentes | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/specs/001-simulacion-clinica/contracts` | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/specs/001-simulacion-clinica/contracts/agentes.md` | Existe; agentes y responsabilidades. |
| Auditoría técnica | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/specs/001-simulacion-clinica/evidencias/auditoria-modulo01` | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/specs/001-simulacion-clinica/evidencias/auditoria-modulo01/acta.md` | Existe; registra pruebas y pendientes de una auditoría anterior, con su revisión y entorno indicados. |
| Prompts del proyecto | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/docs/modulo-01` | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/docs/modulo-01/prompts-spec-kit.md` | Existe; instrucciones para constitución, especificación, aclaración, plan, tareas y análisis. |
| Diseño del módulo | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/docs/modulo-01` | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/docs/modulo-01/diseno.md` | Existe; contexto funcional y arquitectónico. |
| Instrumento educativo | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/docs/modulo-01` | `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/docs/modulo-01/instrumento-pre-post.md` | Existe; material asociado a los cuestionarios. |

## Avance registrado de las tareas

Recuento directo de las casillas de `tasks.md`: **74 completadas y 10 pendientes, de 84**. Una tarea marcada refleja el estado registrado, no una nueva certificación de su evidencia.

| Tramo | Tareas | Según las marcas | Propósito |
| --- | --- | --- | --- |
| Hito 1 | T001–T020 | 20/20 | Estructura mínima, conversación real con LR, medición y persistencia. |
| Hito 2 | T021–T038 | 18/18 | Extracción de la interfaz y comparación con la referencia. |
| Hito 3 | T039–T065 | 27/27 | Agentes, aislamiento, evaluación y recuperación local. |
| Hito 4 | T066–T080 | 9/15 | Recorrido completo, Compose y aceptación en el equipo docente. |
| Capacidad posterior | T081–T084 | 0/4 | Medición de perfiles y ratificación de umbrales. |

Las pendientes son **T075–T084**. T075–T077 corresponden a arranque, persistencia y recuperación en el equipo docente; T078–T080 a aprobaciones de material, recorrido con la versión aprobada y acta de aceptación; T081–T084 a los estudios de capacidad. Los ensayos técnicos de desarrollo descritos en la auditoría no reemplazan los criterios de aceptación docente. La propia acta de auditoría es histórica: su descripción de T073–T077 como pendientes para ciertas verificaciones debe leerse junto con las marcas actuales de T073 y T074, que figuran completadas en `tasks.md`; no se comprobó aquí si sus evidencias satisfacen todos sus criterios.

El directorio general de evidencias es `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/specs/001-simulacion-clinica/evidencias`. Existen los directorios de hitos `h1`, `h2`, `h3` y `h4` bajo esa ruta, además de `auditoria-modulo01` y `revision-pull-08a90308`. Los índices y enlaces concretos por tarea se encuentran en `tasks.md`.

## Instalación y componentes de Spec Kit

- **Configuración general:** `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/.specify`. El archivo `init-options.json` registra Spec Kit **1.4.2**, integración **Codex**, scripts `sh` y numeración secuencial. `integration.json` registra también la integración Codex.
- **Constitución y memoria:** `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/.specify/memory`.
- **Plantillas:** `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/.specify/templates`. Contiene plantillas de constitución, especificación, plan, tareas y checklist; son modelos, distintos de los documentos específicos ya completados en `specs/`.
- **Scripts:** `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/.specify/scripts/bash` y `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/.specify/scripts/powershell`. Incluyen comprobación de prerequisitos, creación de funcionalidad y preparación de plan y tareas.
- **Integraciones:** `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/.specify/integrations`, con manifiestos de Codex y Spec Kit.
- **Flujo instalado:** `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/.specify/workflows/speckit/workflow.yml`, registrado en `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/.specify/workflows/workflow-registry.json`. Define `specify → revisión → plan → revisión → tasks → implement`; las revisiones son puertas de ese flujo, no pruebas de que se hayan ejecutado en esta sesión.
- **Habilidades instaladas:** `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/.agents/skills`. Hay nueve carpetas, cada una con su `SKILL.md`: `speckit-constitution`, `speckit-specify`, `speckit-clarify`, `speckit-plan`, `speckit-checklist`, `speckit-tasks`, `speckit-analyze`, `speckit-implement` y `speckit-converge`. Sirven respectivamente para principios, especificación, aclaraciones, planificación, listas, tareas, análisis, implementación y cotejo de resultados.
- **Extensiones:** no existe `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/.specify/extensions.yml` en esta revisión; por tanto no se encontraron hooks configurados en ese archivo.

## Resultado de la comprobación de `$speckit-analyze`

Se ejecutó desde la raíz, una vez, el verificador indicado por la habilidad:

```text
.specify/scripts/bash/check-prerequisites.sh --json --require-spec --require-tasks --include-tasks
```

Terminó con código **1**, antes de resolver la funcionalidad activa:

```text
ERROR: Feature directory not found. Set SPECIFY_FEATURE_DIRECTORY or run the specify command to create .specify/feature.json.
ERROR: Failed to resolve feature paths
```

El problema es la **selección de la funcionalidad**, no la ausencia de los documentos: existen `spec.md`, `plan.md` y `tasks.md` en el directorio `specs/001-simulacion-clinica`, pero no se encontró `.specify/feature.json` y no había una selección explícita disponible al ejecutar la comprobación. Conforme a la habilidad, el análisis formal de consistencia se detuvo en este punto. Por ello no se presenta una tabla de cobertura FR/SC, una revisión completa de campos restringidos, ni métricas de hallazgos: no se han calculado y no debe interpretarse este inventario como un análisis formal aprobado.

Para realizar posteriormente el análisis formal sobre el directorio existente, se puede indicar la funcionalidad explícitamente a la sesión o al verificador. El script admite `SPECIFY_FEATURE_NO_PERSIST=1` para evitar que esta selección cree o modifique `.specify/feature.json`. Por ejemplo, desde la raíz:

```bash
SPECIFY_FEATURE_DIRECTORY=specs/001-simulacion-clinica SPECIFY_FEATURE_NO_PERSIST=1 .specify/scripts/bash/check-prerequisites.sh --json --require-spec --require-tasks --include-tasks
```

Si la comprobación resulta satisfactoria, ejecutar `$speckit-analyze` con ese contexto y revisar sus hallazgos antes de nuevas tareas de implementación. No es necesario generar otra especificación, plan o conjunto de tareas únicamente por el error de selección, pues los archivos ya están presentes.

## Lectura recomendada

1. `README.md` y `docs/modulo-01/diseno.md`: alcance general y diseño.
2. `.specify/memory/constitution.md`: principios y gobierno.
3. `specs/001-simulacion-clinica/spec.md`: requisitos, aclaraciones y aceptación.
4. `specs/001-simulacion-clinica/plan.md`, `research.md`, `data-model.md` y `contracts/`: decisiones técnicas.
5. `specs/001-simulacion-clinica/checklists/requirements.md` y `tasks.md`: calidad documental y estado registrado.
6. `specs/001-simulacion-clinica/quickstart.md` y `evidencias/`: cómo comprobar y qué evidencia ya se registró.
