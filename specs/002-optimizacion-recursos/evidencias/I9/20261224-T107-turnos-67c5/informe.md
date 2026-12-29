# Conversión HTTP de protección y saturación para T107

Fecha: 2026-12-24. SHA de producto y pruebas: `67c5e2446b6560e57df0f4cdebc34bf095e75488`. Árbol del producto: `0d236e5b69fe101d16907ebbe0dc827b337e61c2`. El worktree conserva cambios documentales I9; no hay diferencias de producto con respecto a `67c5e244`.

## Prueba ejecutada

El módulo real de la prueba es `modules::entrevista::turnos::pruebas`. El filtro solicitado como `app::turnos::pruebas` no coincide con la ruta del módulo en este checkout. Se ejecutó el filtro correcto:

```sh
CARGO_BUILD_JOBS=1 cargo test --offline --locked --features dobles-m02 --lib modules::entrevista::turnos::pruebas
```

Resultado esperado: una prueba aprobada. Observado: 1 aprobada, 0 fallidas, código de salida 0. `proteccion_precede_a_la_respuesta_de_saturacion` verifica que `Rechazo::Proteccion` se convierte en HTTP 503 con `proteccion_activa` y que `Rechazo::Saturacion` se convierte en HTTP 429 con `cola_saturada`. La salida completa se conserva en `pruebas/turnos.log`.

## Evaluación de integración con cola llena

La prueba de router existente configura el arranque sin observador, observa el 503 contextual y verifica que una operación rápida continúa. No mantiene una cola llena a la vez que activa la protección.

La ruta de integración no ofrece un seam público para inyectar muestras de recursos: `Estado::planificador`, `Planificador::observar_recursos` y `Muestra` son `pub(crate)`. `Estado::vigilar_recursos` adquiere lecturas del host y requiere identificación de instancias de frontend e inferencia. Sin cambiar producción, una prueba externa no puede poner el planificador en estado operativo y luego inyectar protección de forma determinista. Hacer esa secuencia con el host real exigiría el ensayo físico y no corresponde a esta prueba focal.

La combinación ejecutada cubre la precedencia en `Colas` con dos pendientes, la traducción independiente de protección a 503 y saturación a 429, y el 503 más continuidad segura en router. Queda sin demostrar en una sola solicitud HTTP integrada el caso de cola llena y protección simultánea. No añadí hook ni alteré producto. Para cubrir literalmente esa interacción hace falta un seam de prueba ya autorizado por arquitectura o aceptar la evidencia por capas existente.

No se marca T107. El informe de cobertura previa permanece en `20261224-T107-guardas-67c5`.

## Huellas

`SHA256SUMS` contiene las huellas del informe, log, resultados JSON y código de conversión.
