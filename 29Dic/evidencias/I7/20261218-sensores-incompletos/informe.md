# Lecturas ambiguas en la protección de recursos

## Problema y expectativa

Los contadores duplicados o incompletos no deben habilitar el despacho. Se revisaron lecturas de `MemTotal`, `MemAvailable`, PSI y eventos de OOM del control ordinario.

## Referencia

Revisión inicial `573ffec0a36a3cf22b3ad406223baf0f1850b96e`; M01 original `ee733de7a03083c3c1492aba041c21ed16ab37de`. Las huellas de las fuentes ensayadas figuran en [resultados](../../../../specs/002-optimizacion-recursos/evidencias/I7/20261218-sensores-incompletos/pruebas/resultados.json). El candidato aún no tiene commit propio.

## Cambio

El backend rechaza campos de memoria duplicados, ausentes o fuera de rango, líneas PSI duplicadas y campos repetidos dentro de una misma línea, así como contadores OOM inválidos, repetidos o incompletos. La protección conserva la falta de muestra como impedimento. El observador experimental distingue una lectura de cola ausente de una observada con valor cero y reconoce rutas de cgroup disjuntas en Windows.

## Reproducción

Ejecutar `cargo test --offline --locked --features dobles-m02 --lib app::recursos::pruebas` y `node --test pruebas/capacidad/*.test.ts`. No se necesita motor ni observador de campaña para la protección ordinaria.

## Observaciones

Pasaron los cuatro controles unitarios de recursos, incluidos duplicación, ausencia, fuera de rango, presión consecutiva, muestras repetidas o futuras y origen de montaje. La suite Rust completa pasó 143 pruebas y omitió nueve. El banco de capacidad pasó 41 pruebas. Docker declaró 4.152.561.664 bytes para su VM; una lectura de Windows registró 2.959.624 KiB de memoria física libre.

## Comparación

Antes, algunas lecturas aceptaban el primer campo coincidente aunque otro campo igual discrepara. Ahora se rechaza la lectura completa. Las cifras de memoria son una comprobación puntual del entorno, no una comparación de rendimiento.

## Soporte

[Resultados estructurados](../../../../specs/002-optimizacion-recursos/evidencias/I7/20261218-sensores-incompletos/pruebas/resultados.json) · [Huellas](../../../../specs/002-optimizacion-recursos/evidencias/I7/20261218-sensores-incompletos/SHA256SUMS).

## Limitaciones y regresiones

El presupuesto comparativo requiere 8 GiB para los servicios y al menos 2 GiB adicionales de margen. La VM y la memoria libre observadas no permiten esa campaña. No se verificaron sensores físicos de los contenedores ni carga real de Qwen.

## Dictamen

La validación funcional de estas lecturas pasa. T106, T107, T110–T116 y SC-12–SC-13 continúan pendientes en el alcance que requiere controles adicionales y condiciones físicas verificadas.
