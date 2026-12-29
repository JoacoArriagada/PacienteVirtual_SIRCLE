# I1 · Verificación técnica del perfil comparativo · T004

Referencia original M01: `ee733de7a03083c3c1492aba041c21ed16ab37de`. Punto de partida del cambio: `a71a68b134a210d884820527bf141913ce93f99d`. El expediente previo conserva la [verificación del anfitrión y el rechazo](../20261217T130123Z-I1-a71a68b1/informe.md).

Se resolvió el Compose externo con Docker Compose v5.8.1 en tres clones aislados de A0, A y B. A y B aún representan árboles previos a la instrumentación. El control estático confirmó seis volúmenes distintos, tres redes distintas, la misma distribución de 8192 MiB en los tres brazos y límites de memoria e intercambio iguales por servicio. [Resultados y revisiones](../../../../specs/002-optimizacion-recursos/evidencias/I1/20261217T131908Z-I1-T004/pruebas/resultados.json)

Pasaron cinco casos de prueba con Node 22: reparto y aislamiento, montajes y nombres compartidos, margen y reserva adicional, condiciones de energía, temperatura, presión y límites, y fuentes incompletas o inválidas. Reproducción: `node --experimental-test-isolation=none --test pruebas/capacidad/preflight-8g.test.ts`.

La lectura separada del anfitrión registró 10 599 526 400 bytes disponibles, por debajo de los 10 737 418 240 bytes de presupuesto y margen, antes de otros consumos pendientes. La lectura es informativa y la inspección efectiva de contenedores, modelo y parámetros se conserva en T005. No hubo arranque de contenedores ni despacho de inferencias.

**Dictamen.** Cierre técnico de T004. Los controles T006–T008 pueden continuar. T005 queda pendiente de T014 y de guardas efectivas en equipo apto. Estos resultados no permiten atribuciones de rendimiento de M02.
