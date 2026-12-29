# Ejecutor comparativo y decisión de SC-15

## Problema y expectativa

T117–T119 requieren conservar la oferta, conciliar errores sin repetir solicitudes y no acreditar mejoras con muestras incompletas. Se revisaron la revisión por intento, el calendario M y la validación de réplicas.

## Referencia

Revisión inicial `573ffec0a36a3cf22b3ad406223baf0f1850b96e`; M01 original `ee733de7a03083c3c1492aba041c21ed16ab37de`. Las pruebas de este expediente usan entradas sintéticas y un árbol con cambios sin confirmar. [Resultados y huellas de fuentes](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261218-ejecutor-parcial/pruebas/resultados.json).

## Cambio

El ejecutor actualiza la revisión únicamente al observar una confirmación o lectura del titular; una oferta simultánea no espera a otra. Detecta lecturas ajenas, rechaza acuses con revisión incoherente, conserva el ID opaco al conciliar errores 5xx y limita la comprobación de recuperación. El generador de M prepara tres ventanas, dos entrevistas y tres entregas independientes. El de F prepara ráfaga y llegadas programadas; el control de reflexión espera desde cada lectura propia y conserva los cortes de ciclo. Para R y S se drenan las ráfagas y se conservan como omitidas las posteriores a una salida incierta. S identifica por secuencia el primer 429 aunque los HTTP respondan fuera de orden, registra los controles ofrecidos durante la espera y no sustituye al candidato si no se resuelve su causa. El dictamen de SC-15 contrasta cinco pares A/A y seis A/B, bandas, dirección, oferta, calidad y reserva sin convertir ausencia en cero.

## Reproducción

Ejecutar `node --test pruebas/capacidad/*.test.ts`. La comprobación TypeScript se realizó con TypeScript 5.9.3 y tipos de Node 24 instalados temporalmente bajo `backend/target/`. La interfaz del dictamen y sus limitaciones figuran en [quickstart](../../../../specs/002-optimizacion-recursos/quickstart.md#6-campaña-comparativa-posterior).

## Observaciones

Pasaron 41 pruebas de capacidad, sin omisiones. Los controles sintéticos incluyeron reserva insuficiente o contaminada, diferencia de oferta, costes no controlados, rechazos adicionales, recuentos incompatibles, ausencia de valores, cero observado, interrupción, pérdida de calidad, pareja desfavorable y variación dentro de la banda A/A. También se comprobó la secuencia POST/GET ante errores 5xx y diez ráfagas S bajo respuestas desordenadas, protección y falta de recuperación. Una comprobación de servicio que falla no autoriza un reintento.

## Comparación

Antes, una serie de M podía reutilizar una revisión antigua y una cola sin muestra se presentaba como cero. Ahora se conserva la revisión confirmada y la ausencia queda explícita. Estos controles no son réplicas A/A o A/B de rendimiento.

## Soporte

[Resultados estructurados](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261218-ejecutor-parcial/pruebas/resultados.json) · [Huellas](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261218-ejecutor-parcial/SHA256SUMS).

## Limitaciones y regresiones

El ejecutor focal todavía no cubre todos los perfiles y protocolos de T119 ni dispone de una campaña real de F. La reserva clínica común disponible sigue por debajo de las 50 intenciones requeridas. El dictamen automático depende de que las réplicas y los controles suministrados sean auténticos y estén verificados; no sustituye su custodia. No se ejecutó ninguna campaña con el motor real.

## Dictamen

Los controles descritos pasan como ensayos sintéticos. T117–T119, las campañas y la puerta T146 siguen abiertas; SC-05 y SC-15 no están demostrados.
