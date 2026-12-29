# Candidato del ejecutor funcional T119

Se fija el SHA `fd41f4e6696ed06884312d950cb4e247775e704f` para el ejecutor funcional y la posterior regresión T120. El clon estuvo limpio antes y después de ejecutar las 38 pruebas dirigidas con Node 24.18.0. Se conservaron la ruta y la regresión histórica de M01. Las pruebas del ejecutor incluyen conciliación por ID opaco, recuperación controlada de espera y reintento, calendarios, restauración y dos rondas de B de solo lectura sin llamadas de inferencia en el doble.

El manifiesto focal acepta `contextoL` por brazo en la serie L, con los campos `esperados`, `observados` y `recortes`. El resultado `oraculoL` explica ausencias, duplicados y material innecesario. El campo opcional `reservaC` se evalúa con el inventario y las metahuellas declaradas. El resultado conserva una serie independiente cuando el inventario sintético no es apto. La prueba de integración comprueba un brazo incompleto y otro que conserva el antecedente, con C insuficiente.

Los pares se ejecutaron con fixtures. El candidato queda disponible para T120 cuando cierre T089. Las pruebas usan metadatos sintéticos de C y conservan su reserva sellada. [Resultados, SHA y huella](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261219-ejecutor-oraculos/resultados.json)
