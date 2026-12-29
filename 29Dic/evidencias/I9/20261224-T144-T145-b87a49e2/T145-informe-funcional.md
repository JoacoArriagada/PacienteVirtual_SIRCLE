# T145 · Informe funcional para Andrés Santos

**Revisión de producto:** `b87a49e278c0a10577399dcbfc98f487ed6cc5f2`  
**Árbol:** `bba53bc9fa67215d083e2ce855b8afa8a4345fef`  
**Perfil declarado:** 6 GiB de servicios + 2 GiB de margen; servicios: frontend 256 MiB, inicializador 256 MiB, backend 512 MiB, inferencia 5120 MiB. Los límites declarados de memoria e intercambio son iguales. Backend e inferencia usan el régimen pausado con alimentación explícita.

## Recorrido, fidelidad e integridad

En b87, el recorrido de navegador con Chromium y doble pasó 1/1 con dos bases ficticias independientes. El flujo cubre chat, revisión, evaluación y publicación en la prueba integrada. E22 pasó 23/23; las suites de entregas, reenvíos, restauración y autorización pasaron 17/17. La suite frontend informó 9 aprobadas, 0 fallidas y 16 omitidas por la ejecución genérica sin navegador; los builds de ejemplo e integrado terminaron con salida 0. La prueba de teclado pasó 4/4, mantuvo foco visible de 3 px, viewport 1280×900 y escala 1, generó una sola entrada de historial y cero solicitudes API.

CHK090 pasó 1/1 con ocho marcadores sintéticos y cero filtraciones no autorizadas. El escaneo público de `frontend/dist` encontró cero marcadores y cero archivos de datos prohibidos en 96 archivos. Los JSON/logs del navegador que contienen IDs o texto de fixture se conservan fuera de Git; el expediente comparte resúmenes y hashes saneados.

El informe T144 y su delta de 94 filas registran los resultados por control. Las 23 A y 24 E no se califican como completas por la suite agregada: el expediente distingue cada oráculo y mantiene ausencias individuales. Las 32 responsabilidades mantienen pendientes A/B donde no hay replay por responsabilidad. R4 T01–T15 quedó cotejada con la fuente verificada y sus resultados actuales se distinguen de `7774fc8`.

## Recursos, lectura y alcance de T116/T128

T116 fue revalidada en b87 mediante configuración Compose estática y suites de preparación/router/retorno funcional con dobles. La suma declarada es 6144 MiB, con `mem_limit == memswap_limit`. Estas pruebas cubren la guarda/configuración y el retorno funcional; no constituyen aceptación de Qwen ni estabilidad sostenida con carga clínica.

T128 ejecutó dos rondas de 100 lecturas: 200/200 completadas, 100 historiales propios, 100 accesos ajenos denegados y cero cruces, duplicados, pérdidas, recuperaciones, escrituras sin acuse o eventos de SQLite ocupada. Los p95 descriptivos fueron 626 ms y 422 ms, sin inferencias. No existe aquí una comparación pareada A0/A/B que permita atribuir una reducción de latencia o aumento de capacidad.

## Observaciones físicas parciales de T005 y T115

La ejecución posterior de recursos registró en A0 **un probe frío y 10 sondas residentes por condición**. El probe fue no clínico (`OK`), y las condiciones fueron sin sampler y con sampler. No hubo oferta contextual clínica congelada, calendario A/A o comparación clínica pareada. Por ello T005 permanece abierta y estas sondas son preliminares; los promedios observados no se usan para atribuir ahorro ni coste causal.

En B, T115 desplegó el perfil 6+2 y verificó cuotas efectivas de inferencia/backend/frontend (5120/512/256 MiB), `memory.swap.max=0`, cero OOM, sensores activos y digest contractual. La carga `load-only` terminó sin generación ni tokens y el despacho quedó cerrado por calibración ausente. Durante 12 s de reposo, CPU agregada de servicios fue ~0.507 s sin sampler y ~0.505 s con sampler; el sampler consumió 0.103 s CPU y alcanzó 94.6 MB RSS. Esto es una medición parcial del observador en reposo/load-only, **sin actividad inferencial**. T115 sigue parcial y no demuestra equivalencia con A0 bajo carga, rendimiento clínico ni mejora SC-15.

## Faltantes y reanudación

T005/A0 permanece abierta por falta de oferta clínica/calendario y controles comparables. T115 tiene evidencia física parcial de perfil, cuotas y sampler en reposo/load-only; falta la actividad equivalente e inyección/recuperación del oráculo. La validación de Qwen real requiere repetir el preflight inmediatamente antes de carga, confirmar digest/configuración, sensores, régimen, ventanas y calibración vigente de 6144 MiB. Hasta entonces no se acredita entrevista/evaluación con Qwen ni aceptación clínica de motor real. La suite con doble no sustituye esa puerta.

SC-15 sigue sin demostrar: faltan controles reales y series A/A–A/B con igualdad de oferta, perfiles aptos y corpus válido. C permanece sellado; 43 candidatos preliminares no cumplen el mínimo de 50–100 intenciones comunes independientes. No se atribuye mejora de RAM, latencia, inferencias por turno útil o capacidad.

Este informe prepara la revisión funcional para Andrés Santos. No marca T144/T145, no solicita el dictamen T146 y no presenta T136 como ejecutado. El siguiente expediente debe conservar el SHA exacto, sus evidencias con manifiesto y las condiciones de reanudación.
