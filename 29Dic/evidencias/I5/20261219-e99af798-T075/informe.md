# I5 · Entrada y recuperación T075

## Alcance

Se revisó la ruta ordinaria de Axum: el middleware `recibir` llama a `Estado::recibir` e inserta la llegada antes de ejecutar el siguiente handler. `Estado` usa un semáforo `try_acquire_owned` de 128 entradas, asigna secuencia de época persistida y compara el reloj con la última llegada observada. En escritura, la reserva conserva la primera llegada; el trabajo durable retiene llegada y secuencia al reintentar y reiniciar.

## Resultado

Pasaron 1/1 pruebas dirigidas para límite, orden, reinicio de época y retroceso de reloj; pasó 1/1 prueba de primera llegada al reenviar y reiniciar. Los comandos, oráculos y salida están en [resultados](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261219-e99af798-T075/pruebas/resultados.json) y el log bruto. C permaneció sellado. No se usó un motor real.
