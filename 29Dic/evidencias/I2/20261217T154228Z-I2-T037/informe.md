# I2 · Recorrido clínico de LR con doble

## Problema y expectativa

EV03, EV06 y EV14. T037 compara el recorrido reanudado, la valoración, el acceso al ECG y los vínculos propios, y debe conservar las cuatro etapas del brazalete por teclado.

## Referencia

A0 `ee733de7a03083c3c1492aba041c21ed16ab37de`, compilado en un árbol limpio extraído por Git. La revisión anterior de I2 es `6db90c1fcf19595747cd3a701cf464ce028abc45`. La [diferencia histórica](../20261217T153058Z-I2-T031-T033/informe.md) era de altura de chat.

## Cambio

El historial del chat respeta la altura de referencia sin crecer por el espacio sobrante del panel. Se reutilizaron el guion histórico y los controles de ECG, presión, audio y otros instrumentos con una base por guion. El doble responde solo en loopback y conserva separados los contratos de entrevista y evaluación.

## Reproducción

Compilar A0 y la revisión de I2 por separado. En cada ejecución, preparar una base de ensayo con `--rubrica-ensayo`, arrancar el doble con `node pruebas/capacidad/fixtures/doble-recorrido-i2.mjs 11435` y encaminar el backend a `OLLAMA_URL=http://127.0.0.1:11435`. Compilar el frontend público y ejecutar `node scripts/verificar-recorrido-modulo01.mjs <destino>`. Para I2 ejecutar además `tests/paridad_semana5.test.ts`, los guiones de sensores y peso, respiración, exploraciones y auscultación. El entorno se mantuvo sin red externa.

## Observaciones

Ambos árboles recorrieron entrevista, triaje, ECG, hipótesis, entrega, revisión docente y post. La revisión 2 publicada llegó al intento correcto. I2 pasó nueve pares de estados a 1280 × 900 y escala uno, con ocho hitos de teclado por interfaz. El ECG y las fuentes de las hipótesis conservaron la titularidad.

## Comparación

La altura de chat volvió a 180 px a la resolución de comparación. Las escenas del brazalete y el control de audio pasaron. Se conservan las diferencias clínicas documentadas entre Semana 5 y el triaje de LR, que registra 148/85 mmHg y 102/min.

## Soporte

[Manifiesto](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T154228Z-I2-T037/manifiesto.json) · [Resultados](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T154228Z-I2-T037/pruebas/resultados.json) · [Huellas](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T154228Z-I2-T037/SHA256SUMS)

## Limitaciones y regresiones

El guion de A0 se conservó sin editar y se ejecutó con el mismo doble controlado. La prueba no sustituye el recorrido histórico con modelo real ni mide calidad, capacidad, RAM o latencia de un despliegue real.

## Dictamen

2026-12-17 UTC. Verificado T037 con doble. La comparación de efectos y la puerta de I2 continúan en T038 y T039.
