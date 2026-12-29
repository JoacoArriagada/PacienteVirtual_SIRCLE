# CHK090 · cobertura backend ampliada · 21 dic 2026

## Resultado

La prueba aislada `chk090_busca_los_ocho_testigos_en_entrada_salida_traza_y_registros` pasó con ocho testigos sintéticos cargados desde `frontend/tests/fixtures/reserva-publica.json`. En una base temporal, el conjunto se envió en el cuerpo de una petición de un estudiante sin autorización. La respuesta fue 403; los cinco cuerpos API observados, la traza denegada al estudiante y los 55 eventos de observabilidad tuvieron cero coincidencias.

El control conserva una traza positiva autorizada: el estudiante recibió 403 y el docente responsable 200. En esa traza solo apareció el testigo que identifica material clínico de traza; los otros siete estuvieron ausentes. El resultado registra conteos y estados, sin copiar valores de testigos a la salida de la prueba o a este informe.

## Ejecución

```text
cargo test --features dobles-m02 --test observabilidad chk090_busca_los_ocho_testigos_en_entrada_salida_traza_y_registros -- --nocapture
resultado: 1 passed; 0 failed

cargo test --features dobles-m02 --test observabilidad --test visibilidad
resultado: observabilidad 2/2; visibilidad 1/1; total 3/3
```

Los datos proceden de la fixture sintética y de una base de prueba temporal. La inferencia usa el servidor doble local del test; no se invocó Qwen real. No se accedió a C ni a originales sellados. El ensayo de los ocho valores viaja en la petición denegada, así que no se persiste ni se incorpora a la traza positiva. La comparación de la traza autorizada comprueba el permiso previsto además de la ausencia de los otros siete testigos.

## Alcance y estado

Este artefacto completa preparación backend para CHK090. No marca T143 ni cierra la verificación del candidato: T143 sigue dependiendo de T142 y del escaneo integral sobre candidato limpio, incluido el paquete público y la regresión transversal. El árbol de trabajo de la sesión estaba modificado; `HEAD` de referencia fue `2fd35868ec2e1490220b9ce17950930320db37b9`. No se cambió la matriz ni `tasks.md`.

Los resultados y hashes de fuentes se registran en [resultados.json](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261221-CHK090-completo-preparacion/resultados.json); las huellas de este informe y JSON están en [SHA256SUMS](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261221-CHK090-completo-preparacion/SHA256SUMS).
