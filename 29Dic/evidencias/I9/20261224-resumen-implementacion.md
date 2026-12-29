# Módulo 02 · resumen de implementación y puertas pendientes

Fecha: 2026-12-24  
Checkout de coordinación: rama/HEAD local `2903c13fe2b00e09bac37c3e9711b9ca56cc2597` (con cambios locales sin commit).  
Candidato limpio probado: `ca18f78e45f8ab6e4256d07d182e7520daa06110`, árbol `b841abcd1a396daed2a2ac5fb438af322e576009`, worktree `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_M02_candidato_2903c13f`.

## Estado consolidado

`python3 tools/flujo_m02.py estado` informa 122 de 129 tareas funcionales marcadas (94,6 %), una elegible (T140), ninguna marcada con dependencia abierta y ninguna marca con evidencia inválida. El SHA que imprime la herramienta es el HEAD del tablero de coordinación, no el SHA limpio en que se ejecutaron los controles integrados más recientes. No se deben mezclar esos identificadores al atribuir resultados. El expediente de T090 se conserva intacto como referencia.

| Tareas | Estado de cierre | Evidencia y límite |
|---|---|---|
| T105–T106 | Cerradas en alcance funcional | T105 fija referencia/protocolo en `67c5e244`; la medición física queda para T115. T106 pasa 10/10 en el tablero `2903c13f`. |
| T107 | Cerrada | Candidato `f05de19e`; cinco suites 36/36, incluida protección HTTP 503, ruta rápida, saturación 429 y retención hasta fin acreditado. No demuestra consumo físico ni despacho Qwen. |
| T108–T113 | Cerradas en alcance funcional | Validación estática/perfiles, guards y fallos controlados. Compose y servicio efectivo/Qwen no se revalidaron en el candidato actual por el preflight. |
| T114 | Cerrada | Candidato `ca18f78e`: prueba focal del vigilante aprobada y suite backend completa 216 aprobadas, 0 fallidas, 11 ignoradas. Las ignoradas exigen entorno externo/Chromium/campaña. |
| T116 | Cerrada como puerta funcional I7 | Despliegue protegido, retorno y restauración funcional cubiertos. El perfil y contraste físico permanecen en T115. |
| T128 | Cerrada como lectura funcional | En `ca18f78e`, 100 lecturas propias y 100 negativas ajenas; cero inferencias y eventos de turno. Es una lectura funcional, no medición comparativa ni acreditación Qwen. |
| T138 | Cerrada | Suite focal 5/5 y regresiones registradas para `2903c13f`. |
| T139 | Cerrada funcionalmente | Replay repetido en candidato limpio `ca18f78e`: 17 referencias opacas y 17 IDs nuevos únicos; 10 selecciones con fuente confirmada y 7 rechazos sin despacho. El cierre sigue el texto de la tarea y no reclama correlación histórica. |
| T140–T145 | Abiertas; T140 elegible | T139 ya habilita T140, sujeto a T069 (satisfecha). T141–T145 esperan los cierres en orden. Las pruebas focales previas no sustituyen evidencia de activación/reversión, regresión, fuente R4, 32 responsabilidades e informe integrado. |
| T146 | Abierta | Requiere T145, T128 y T116, además del dictamen de Joaquín para el candidato identificado. No transferir el dictamen histórico a otro SHA ni emitirlo por delegación. |

## Qwen, anfitrión y SC-15

El preflight fresco final detectó 8,63 GB disponibles, debajo de 10 GiB exigidos para 8 GiB más margen, aunque temperatura había descendido a 44–45 °C. Las muestras previas también registraron temperatura alta. No se autorizó nuevo Compose, carga de pesos, entrevista contextual ni evaluación. En un despliegue anterior de `67c5e244` sí se verificaron digest/configuración y cuotas efectivas, pero despacho ordinario seguía cerrado por falta de calibración compatible. Esa evidencia no autoriza despacho en `ca18f78e`.

Faltan muestras reales frías y residentes por clase/banda, calibración válida para host/revisión/digest/plantilla/presupuesto/régimen y los recorridos T087, T088 y T120 con Qwen real. El doble se usó solo para controles funcionales. No se atribuye reducción de RAM, p95, inferencias por turno útil ni aumento de capacidad.

T005/A0 y T115 no se ejecutaron físicamente. T121 tampoco puede congelar una comparación válida hasta completar esas puertas y fijar A0/A/B. T122–T136 siguen sujetos al orden A/A antes de A/B, réplicas y corpus comparable. C permanece sellado: su déficit impide acreditar C, SC-05 y SC-15 completo, pero no impide avanzar perfiles P independientes que satisfagan sus propias puertas.

## Reanudación recomendada

1. Ejecutar T140 en copia y mantener C fuera de cualquier ajuste; después completar T141–T145 en orden, con las regresiones y CHK090 sobre el candidato integrado. Registrar Chromium en los recorridos que lo exijan y completar el informe de T145.
2. Obtener una ventana exclusiva de laboratorio. Pasar preflight justo antes de cargar (RAM libre ≥10 GiB y demás guardas satisfechas), completar T005/A0 y T115, y no paralelizar brazos sobre el anfitrión.
3. En el SHA final limpio, verificar perfil real, obtener calibración ordinaria vigente y ejecutar T087/T088/T120 con Qwen. Si falla cualquier guarda, dejar despacho cerrado.
4. Preparar T146 para el dictamen humano de Joaquín. Después ejecutar T121–T136 solo conforme a sus dependencias, conservar C sellado mientras falten 50–100 intenciones comunes independientes y declarar SC-15 únicamente si las cuatro medidas exigidas pasan en las réplicas pareadas.

## Evidencia de esta revisión

- Estado/dependencias: salida de `python3 tools/flujo_m02.py estado` con HEAD `2903c13f`.
- Auditoría de T139 y suma de verificación: [`20261224-T139-auditoria-2903c13f/`](../../../specs/002-optimizacion-recursos/evidencias/I9/20261224-T139-auditoria-2903c13f).
- Cierre funcional de T139 en `ca18f78e`: [informe](20261224-T139-cierre-ca18f78e/informe.md), [huellas](../../../specs/002-optimizacion-recursos/evidencias/I9/20261224-T139-cierre-ca18f78e/SHA256SUMS).
- T114: [`20261224-T114-f05de19e/`](../../../specs/002-optimizacion-recursos/evidencias/I9/20261224-T114-f05de19e).
- T116: [`20261224-T116-ca18f78e/`](../../../specs/002-optimizacion-recursos/evidencias/I9/20261224-T116-ca18f78e).
- T128: [`20261224-T128-ca18f78e/`](../../../specs/002-optimizacion-recursos/evidencias/I9/20261224-T128-ca18f78e).
- Preflight final: [`20261224-preflight-final-1528/`](../../../specs/002-optimizacion-recursos/evidencias/I9/20261224-preflight-final-1528).
- Preparación de Qwen, T005 y SC-15: [`20261224-T005-Qwen-campana-preparacion/`](../../../specs/002-optimizacion-recursos/evidencias/I9/20261224-T005-Qwen-campana-preparacion).
