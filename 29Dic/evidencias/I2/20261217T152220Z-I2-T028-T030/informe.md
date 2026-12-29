# I2 · Reanudación del cliente y controles de US1

## Problema y expectativa

EV02, EV03 y EV14. FR-001–FR-005, NFR-001–NFR-002 y SC-01–SC-02. El alumno solo puede recuperar el trabajo propio. El cliente debe conservar la revisión entre acciones y una petición perdida debe conciliarse antes de repetir el efecto.

## Referencia

Base `465bedc218ae23ad31dbf3bcb0c4e1eb472abe40`, A0 `ee733de7a03083c3c1492aba041c21ed16ab37de`. Se reprodujeron dos diferencias mediante pruebas Chrome. Medir y registrar una lectura omitían la revisión. Reabrir una operación recuperable no ofrecía recuperación expresa.

## Cambio

La atención conserva localmente la última revisión confirmada y la envía en las acciones del intento. El chat conserva únicamente clave y ámbito del pendiente en la sesión de pestaña. Al retomar muestra el permiso solo tras consultar por clave, requiere el contenido original y hace un envío por acción expresa. La API conserva el estado y el intervalo de una respuesta pendiente.

## Reproducción

Ejecutar `node scripts/build.mjs --ejemplo` y `node --test` en `frontend/` con Chrome local. En Rust ejecutar las suites de autorización, reenvío, entregas, restauración y observabilidad con fuentes en solo lectura y `--locked --offline`. Repetir `turnos_reenvio` y `entregas` veinte veces en cuatro lotes de cinco. Para la prueba integrada compilar con `node scripts/build.mjs`, preparar una SQLite temporal en almacenamiento Linux local y arrancar `sircle servir` y `frontend/scripts/dev-integrado.mjs` en loopback dentro del contenedor Playwright, con Ollama indisponible. Ejecutar `node --test tests/reserva_publica.test.ts`. El manifiesto identifica ambos navegadores.

## Observaciones

Pasaron 16 pruebas de frontend y una prueba integrada adicional de reserva. La prueba integral examinó 84 archivos públicos, 117 respuestas y ocho testigos sin coincidencias. Cinco titulares produjeron cinco invocaciones al doble, cada una con su marcador. Se denegaron las 20 consultas cruzadas. Pasaron las 20 series de cuatro carreras con un solo cálculo para cada revisión competida. La restauración comprobó los acuses de una copia aislada.

## Comparación

Las cabeceras ausentes pasaron a las revisiones 1 y 2 esperadas para medir y registrar. Reabrir una pregunta recuperable dejó el formulario vacío, consultó primero por clave y permitió un solo POST deliberado con la revisión y el permiso correctos. La prueba integrada compara el paquete servido con el artefacto local por huella.

## Soporte

[Manifiesto](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T152220Z-I2-T028-T030/manifiesto.json) · [Resultados por tarea](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T152220Z-I2-T028-T030/pruebas/resultados.json) · [Huellas](../../../../specs/002-optimizacion-recursos/evidencias/I2/20261217T152220Z-I2-T028-T030/SHA256SUMS)

## Limitaciones y regresiones

La ejecución integrada requirió SQLite local de Linux porque el montaje Windows de la base dio un error de escritura. El conflicto se resolvió manteniendo tanto el navegador como la base en un contenedor sin red externa. Las pruebas ejercitan US1 con dobles y una instancia integrada sin Ollama. El recorrido completo de LR y las comparaciones físicas siguen pendientes.

## Dictamen

2026-12-17 UTC. T028–T030 verificadas. Puede comenzar US4. T039 conserva la puerta del incremento I2.
