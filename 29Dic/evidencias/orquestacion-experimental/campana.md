# Preparación de la comparación física

La [comprobación estática](../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/compose-a0-a-b-estatico.json) corrió para A0, A y B desde árboles limpios, con el overlay externo de B. Los tres declararon 5.632 MiB de inferencia, 256 de backend y 128 por cada otro servicio, `mem_limit` igual a `memswap_limit`, frontend en loopback y volúmenes distintos. La verificación física exige `inspect`, cgroups y sensores con el brazo en servicio.

A0 y A comparten en sus Compose históricos el tag local del backend e inicializador. Antes del arranque se requiere distinguir las imágenes por revisión y cotejar el ID desde el contenedor efectivo, además de separar proyectos y volúmenes. Las [referencias Git, árboles y puertas](../../../specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/referencias-y-puertas.json) fijan el punto de partida de la preparación.

T005 exige completar A0 sin cambios de producto, con calendario clínico previo y observación externa mínima. T115 exige actividad equivalente con y sin el observador y retorno tras un fallo controlado. La [paridad focal A0/A](../I1/20261217T135500Z-I1-T014-T015/informe.md) produjo 5/5 desenlaces conciliados con doble. El [ensayo de recursos previo](../I9/20261224-integracion-6g-b87a49e2/T005-T115-recursos-qwen/informe.md) registró sondeos físicos preliminares con una oferta distinta. Estos ensayos acotan las puertas pendientes.

T121 debe fijar A0/A/B, el B que supere los controles reales, las fuentes, ejecutor, estado inicial, horizonte, régimen y exclusiones. El [ejecutor focal HTTP](../ejecucion-seis-problemas/arnes/ejecucion-servicio.md) mide una serie de un brazo. La comparación aún exige atestación de recursos, identidad, permisos, oferta y tiempos de cada brazo.

| Indicador SC-15 | Perfil | Unidad | Pares A/B acreditados |
|---|---|---|---|
| RAM media conjunta | P | Bytes simultáneos durante los mismos 900 s | 0/6 |
| p95 confirmado | P | Milisegundos desde la primera llegada | 0/6 |
| Turnos útiles en plazo | P | Turnos por minuto a igual oferta | 0/6 |
| Inferencias por turno útil | C | Llamadas por turno propio, pertinente y confirmado | 0/6 |

La banda de cada indicador se calcula primero con cinco pares A/A del perfil aplicable. Registrar por par A, B y diferencia, además de mediana, rango e intervalo intercuartílico en unidades originales. La mejora debe ser favorable en los seis pares y superar la banda en la mediana. P puede continuar cuando satisfaga sus puertas. C permanece sellado hasta la adjudicación de 50–100 intenciones comunes y las demás condiciones de apertura. El dictamen exige mantener la calidad clínica, persistencia, aislamiento, confirmación y estabilidad.
