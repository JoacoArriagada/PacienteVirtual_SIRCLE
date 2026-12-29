# Evaluación B con esquema de citas sin duplicados

La revisión experimental `490c242fd6c79e8f89f1eca6b7999f62a22c4afa` enumeró las secuencias permitidas de citas para criterios con hasta tres identificadores, conservando la validación posterior. El piloto usó la imagen `sha256:d4f004900bc923c52c7697288d7abcf98b72208a539898fff2281cc7ad923e19`, Qwen 3.5 4B Q4_K_M en CPU y ventana 4.096, perfil de servicios 6 GiB y régimen de batería pausado.

Un solo POST confirmó la entrega. La primera activación del descriptor falló porque variables heredadas eclipsaron el archivo de configuración. Se corrigió la configuración para la misma entrega y reloj, sin otro POST. El trabajador completó la generación con 690 tokens de entrada y 498 de salida, 78,840 s de runner, HTTP 200 y sin recorte. La trama de respuesta de 11.589 B llegó íntegra. La telemetría de inferencia posterior acredita que se superaron la resolución de citas, el cotejo del presupuesto y la interpretación de la respuesta. El siguiente resultado de la cola fue `trabajador_o_validacion`; el trabajo terminó en revisión técnica sin evaluación persistida.

El observador registró estado manual a t0 + 165,0005 s y ningún borrador hasta el horizonte de 240 s. Hubo un fallo transitorio del observador durante el reinicio, que debe considerarse al interpretar la serie. Quedan pendientes la causa específica en `criterios::aplicar` y un borrador clínico evaluable. La evaluación B y la optimización continúan sin acreditar.

[Acuse](ack-B.json) · [Eventos](eventos.txt) · [Runner](runner.txt) · [Resumen del observador](observador-resumen.json) · [Huellas de series privadas](series-privadas.sha256).
