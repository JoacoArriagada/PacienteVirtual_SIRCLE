# I7 · Preparación de guardas y estado público

## Candidato y alcance

Los controles se ejecutaron con el código de `c0400289` y el candidato documental `1385bfc73fdeb1483b295fc400abfaa9adceff01`, en `feature/prototipo`, Constitución 2.2.0. Las pruebas usan dobles; el corpus C permanece sellado. El cambio comprueba el espacio de pesos antes de usar una caché local, escala el preflight de RAM con la cuota seleccionada y muestra acciones seguras según el bloqueo y disponibilidad de SQLite.

## Controles ejecutados

Pasaron 8 pruebas unitarias de guardas y presupuesto, una prueba focal de preparación con el modelo ya presente, tres pruebas del estado público, el build del frontend y el build del binario ordinario. Los comandos, oráculos y resultados están en [resultados](../../../../specs/002-optimizacion-recursos/evidencias/I7/20261219-guardas-c0400289/pruebas/resultados.json); los logs se verifican con `SHA256SUMS`.

## Límite de esta preparación

No se levantó Compose, no se restauró una copia limpia y no se midieron sensores del host ni rendimiento físico. Tampoco se completaron las entradas, cuotas, sensores y retornos requeridos por T107/T114. Por las dependencias abiertas T104/T088/T089 y por estos controles incompletos, T105–T116 permanecen abiertas. Reanudar el expediente de entrega cuando T104 y los recorridos T088/T089 estén acreditados; completar el arranque/restauración con dobles y, si el equipo cumple el margen, separar la medición física para T115.
