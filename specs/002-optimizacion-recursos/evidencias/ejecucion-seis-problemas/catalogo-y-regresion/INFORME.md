# Curación focal del catálogo · e1a233bd

## Alcance y dictamen

Base examinada: `e1a233bd` (`/tmp/sircle-exp-catalogo`), sin cambios a código ni datos de producto. La entrada de 61 candidatos procede de T002/T060 y su criterio de aceptación de T125. C se mantuvo sellado: no se leyó, abrió ni utilizó para ajustar. Se cotejó cada ancla únicamente contra el archivo/linea/hash citados del guion original autorizado.

Las 61 anclas coinciden exactamente. La lista tiene 43 objetivos preliminares distintos y 61 etiquetas por caso. Cinco filas corresponden a las reglas ya declaradas en el catálogo de ensayo (inicio de disnea LR, antecedentes familiares LR, dolor pleurítico Nannu, tos productiva del acompañante e inicio de disnea Dan). Se conservan como fixtures del alcance actual, no como nuevos objetivos ni validación clínica. Las otras 56 filas quedan pendientes de revisión humana clínica. La presencia textual no demuestra por sí misma hablante, fase, polaridad, tiempo, relevancia ni equivalencia de intención.

Cinco objetivos preliminares aparecen en los tres casos disponibles. Esto no prueba que sean comunes a las cuatro voces ni que tengan correspondencias clínicas equivalentes. Aun suponiendo —sin concederlo— que los 43 objetivos preliminares sobrevivieran a la revisión, el umbral de T125 exige al menos 50 intenciones comunes: déficit mínimo de 7. No se agregaron objetivos, sinónimos, cambios de voz ni contrastes inventados para cubrir el faltante. El catálogo resultante sigue siendo inelegible para C y no acredita SC-05/SC-15.

## Decisiones pendientes

- Adjudicar independientemente cada fila retenida en revisión: proposición, evidencia fuente, versión, fase, voz autorizada, temporalidad, negación, significado de desconocido y exclusiones.
- Definir equivalencia entre casos/voz por referencia clínica revisada; etiquetas iguales no son evidencia suficiente de equivalencia.
- Si el dictamen humano deja menos de 50 objetivos comunes, obtener guiones autorizados adicionales por el proceso ordinario. No extender el alcance a fuentes nuevas en esta curación.
- Antes de T125, congelar A/B sobre mismos hechos y consultas. A debe conservar coincidencia literal; B debe resolver la referencia aprobada y sus paráfrasis fuera de ajuste. Aplicar cinco pares A/A antes de seis A/B, más dos contrastes por intención y 20 controles adicionales por voz. C sigue reservado para ese uso ciego.

## Equivalencia A/B observada

No se ejecutó campaña A/B ni se atribuyó ahorro de inferencia. Las pruebas existentes de `catalogo` son controles de fixture: comparan catálogo de ensayo con ruta legado de servicio no disponible, y verifican fronteras textuales puntuales. No constituyen A0/A/B emparejado, no prueban igualdad de hechos/estado/oportunidades ni la respuesta contextual natural de un motor real. T125 queda bloqueada por déficit y por falta de revisión y comparación completas. La evaluación más amplia requiere corpus común sin filtración, IDs opacos, control A/A, orden/semillas de contrato y revisión ciega posterior.

## V6: vínculo diagnóstico→decisión→variante→reversión

La evidencia disponible en e1a233bd tiene piezas aisladas, no un recorrido V6 completo enlazado: `catalogo` cubre reglas y controles inéditos; `catalogo_reversion` verifica que activar/revertir solo cambia altas nuevas; T141 previa verifica rectificación docente y preservación de desglose. No se encontró en esta base un crosswalk que una diagnóstico opaco a decisión motivada, variante inédita aprobada, reversión y estados V1/V2 coexistentes. La rectificación particular no justifica el cambio reutilizable. La parte de catálogo debe mantener fuente, familia, motivo y revisión clínica; la parte de rectificación debe mantener cita, actor, entrega y fundamento previo. Ninguna fixture reemplaza el par completo de T140/T141 ni prueba mejora con motor.

## Artefactos

- `inventario-curado-61.tsv`: ancla verificada, objetivo/casos, regla existente y razón de estado por fila.
- `inventario-objetivos-43.json`: agrupación sin promover equivalencias.
- `dictamen-curacion.json`: conteos y límites.
- `verificar_anclas.py`: herramienta focal, acotada a las líneas referenciadas. No recorre árboles clínicos ni abre C.

## Definición del umbral y revisión más allá de las 61 filas

“Comunes” en T125 significa que A y B reciben la misma intención bajo hechos, estado y oportunidades equivalentes. No exige que cada intención esté presente en todos los casos o voces. Las cinco intenciones que aparecen en los tres casos se informan solo como descripción del inventario; no prueban equivalencia entre voces ni forman un criterio adicional.

Se inspeccionaron los tres guiones autorizados referenciados por las 61 filas, sin ampliar el conjunto de fuentes y sin tocar la reserva C. Aparecen cuatro posibles unidades fuera de esas filas: vitales de triage (P01 línea 5), hallazgos observados de presentación inicial (P01 línea 18), IV/tratamiento por paramédicos en ruta (P03 línea 13) y progresión condicional/estado tardío (P01 líneas 20–22). Se conservan como candidatas para revisión, no como objetivos aprobados. Las primeras requieren confirmar elegibilidad y procedencia para respuestas de entrevista; la segunda es observación clínica, no voz de paciente; tratamiento de ambulancia no fija por sí solo hablante/fase; progresión es temporal y condicional y no se debe fusionar con historia inicial. No se redactaron hechos adicionales ni se incorporaron variantes de voz/negación/tiempo como objetivos. El déficit de siete es aritmético respecto de los 43 preliminares, no un conteo final luego de adjudicar estas cuatro candidatas.

## Ejecuciones focales

En el checkout 6 GiB indicado por el orquestador (HEAD `9c01359340428d5ef00047271e5ed8b06cc019e8`; los archivos focales de catálogo, revisiones y pruebas comparan iguales a e1a233bd), corrieron las suites sobre SQLite/fixtures y dobles, sin carga física ni Qwen real:

- `catalogo valida_fronteras_ineditas_por_voz_sin_abrir_la_reserva`: 1/1.
- `catalogo_reversion`: 1/1.
- `--lib shared::contexto::`: 1/1.
- Unitario de rectificación `modules::evaluacion::revisiones::pruebas::rectificacion_rechaza_citas_duplicadas_y_tipos_no_permitidos`: 1/1.
- `--features dobles-m02 --test recuperacion_e22 --test restauracion --test autorizacion --test turnos_reenvio`: autorizacion 5/5, recuperación 23/23, restauración 5/5, reenvío 5/5.

Los logs de la tanda adicional son `test-shared-contexto.log` y `test-v3-suites.log`. Son pruebas de mecanismo/aislamiento; no validan la cobertura clínica del catálogo, equivalencia A/B, ruta real de Qwen ni el vínculo V6 completo. V6 sigue necesitando un caso nuevo correlacionado diagnóstico→decisión motivada→variante inédita→activación/reversión, con rectificación de entrega aislada y fundamentos previos preservados.
