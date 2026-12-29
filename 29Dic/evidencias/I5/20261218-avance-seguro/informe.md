# Admisión y recorridos integrados con doble

## Problema y expectativa

T067, T071 y T088 permanecían abiertos. El planificador debía conservar el plazo de una entrevista ya admitida aun cuando una llegada anterior terminara después su consulta SQL. Los recorridos debían distinguir una pregunta rápida, una contextual y la evaluación posterior, sin presentar un doble como motor real.

## Referencia

M01 original: `ee733de7a03083c3c1492aba041c21ed16ab37de`. La revisión inicial de este trabajo es `573ffec0a36a3cf22b3ad406223baf0f1850b96e`, árbol `e7998038d8c8bb950362eb6ff2f0edd741e45810`. Los cambios posteriores estaban sin confirmar al ejecutar los controles; sus huellas constan en [resultados](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261218-avance-seguro/pruebas/resultados.json). El recorrido usó bases SQLite temporales y datos ficticios.

## Cambio

La admisión comprueba ahora que una inserción por secuencia no vuelva inviables los plazos de otras entrevistas ya admitidas. Se añadieron controles de fase, voz, revisión, permisos, repetición de acuses y continuidad sin motor en las pruebas HTTP y de indisponibilidad.

## Reproducción

Ejecutar `cargo test --offline --locked --features dobles-m02 --no-fail-fast -j 2` con Rust 1.100 y `jq` disponibles. Para el recorrido positivo, compilar con la característica `dobles-m02`, preparar el frontend y ejecutar la prueba ignorada `navegador_rapida_contextual_y_evaluacion_con_permisos_de_un_solo_uso` de `backend/tests/navegador_m02.rs` con Node y Chromium. Se utilizó la imagen Playwright `sha256:2f05f8a734509a7b3f26a912639488ee08f58a7b292d14d62271bcff9038768f`, sin red externa. Los dos guiones crearon bases independientes.

Para paridad y reserva pública, preparar el frontend integrado y una base temporal nueva por prueba con `sircle preparar --rubrica-ensayo`; arrancar backend y frontend en loopback y ejecutar `frontend/tests/paridad_semana5.test.ts` y `frontend/tests/reserva_publica.test.ts` con sus respectivas variables de base. Se utilizó la misma imagen y se descartaron las bases al terminar el contenedor.

## Observaciones

La prueba negativa del orden inverso falló antes de la corrección y pasó después. La suite Rust aprobó 143 pruebas y omitió nueve. La prueba de navegador ejecutada por separado aprobó: chat con una llamada contextual autorizada al doble y recorrido completo con una contextual y una evaluación autorizadas. En ambos, la pregunta rápida no invocó al doble. La sesión estudiantil no pudo leer la traza docente.

En una prueba protegida independiente, el chat confirmó la rápida con 201, devolvió 503 a la contextual y recuperó el turno tras recargar. El recorrido confirmó entrega con 201, permitió omitir el post y dejó la evaluación pendiente. No se cargó Qwen en estas pruebas.

La paridad integrada aprobó nueve pares de estados visuales y ocho hitos de teclado por interfaz. El control de reserva aprobó el examen de 84 archivos públicos y 117 respuestas de tres fases, sin coincidencias con los testigos reservados del ensayo.

## Comparación

La comprobación anterior aceptaba una llegada que desplazaba la finalización de otra entrevista más allá de su plazo. La nueva la rechaza con `Plazo` y conserva el orden de la ya admitida. No se midieron latencias ni capacidad real en este expediente.

## Soporte

[Resultados estructurados](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261218-avance-seguro/pruebas/resultados.json) · [Huellas del expediente](../../../../specs/002-optimizacion-recursos/evidencias/I5/20261218-avance-seguro/SHA256SUMS). Las capturas y el registro local de las ejecuciones se generaron bajo `backend/target/codex-navegador-final/`, que está excluido de Git. No contienen datos de estudiantes reales.

## Limitaciones y regresiones

El navegador con doble no sustituye la calibración ni las llamadas reales de T087, T088 y T120. No se cerró la matriz completa de saturación, recuperación, control de costes y veintena de repeticiones por intercalado. Las nueve pruebas omitidas de la suite incluyen controles de motor y entornos específicos.

## Dictamen

Los controles focales descritos pasan. T067, T071 y T088 siguen abiertos hasta completar sus demás condiciones y dependencias; SC-06 y la aceptación con motor real siguen sin demostrar.
