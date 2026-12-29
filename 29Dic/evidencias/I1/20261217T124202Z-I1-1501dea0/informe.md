# Inicio de I1 · Referencia de M01 y verificación previa de recursos

## 1. Problema y referencia

La campaña prepara EV01. A0 es M01 en `ee733de7a03083c3c1492aba041c21ed16ab37de`. El [manifiesto de referencia](../../../../specs/002-optimizacion-recursos/evidencias/linea-base/20261217T124202Z-I1-1501dea0/manifiesto.json) fija su árbol, 14 fuentes y las copias aisladas de A0, A y B. A tiene el árbol original hasta incorporar observación pasiva en T009. B parte del cierre documental `1501dea0b0cf008cb81906aa93eae2dc9f6ca1e8`. La campaña de Semana 17 queda como antecedente histórico.

## 2. Configuración de referencia

El perfil externo `pruebas/capacidad/compose-8g.yaml` declara 7.168 MiB para inferencia, 512 MiB para backend e hijos, y 256 MiB para cada uno de frontend e inicializador. Compose resolvió el mismo reparto para los tres brazos y seis nombres de volumen distintos. La igualdad entre las cuotas declaradas de memoria y memoria más swap se comprobó en el Compose resuelto. Las cuotas efectivas de contenedores y el digest observado del modelo quedan pendientes.

Docker del sistema estaba inactivo y `sudo -n` requería contraseña. Se comprobó un Docker rootless temporal de versión 29.10.2 con cgroups v2 y controlador systemd. Se usaron almacenamiento y socket exclusivos del laboratorio. Su aviso de falta de soporte de afinidad por cpuset queda registrado para la validación efectiva de CPU e hilos.

## 3. Cambio y justificación

Se fijó la línea base y se separó la instrumentación futura de la lógica de M01. El catálogo histórico aporta cinco hechos con cuatro objetivos semánticos al unificar el inicio de disnea de LR y Dan. El inventario preliminar incorpora 61 candidatos por caso correspondientes a 43 objetivos distintos. Requieren curación antes de usarse como reglas o como evidencia de intersección A/B. Se fijaron oráculos iniciales para 15 diálogos L y controles parciales de C. La reserva, sus textos y el inventario de pasajes quedan en la custodia privada. El mínimo de 50 intenciones comunes y los controles adicionales por voz siguen pendientes.

## 4. Reproducción

1. Crear tres clones locales aislados. Fijar A0 y A al SHA original y B al punto de partida documental del manifiesto. Verificar `git rev-parse HEAD HEAD^{tree}` y `git status --porcelain` en cada clon. El nombre de proyecto debe ser exclusivo y no reutilizar volúmenes.
2. Preparar SQLite en una ruta nueva con `sircle preparar --db <base-privada> --fuentes <clon-a0>/datos --rubrica-ensayo`. Comprobar escenarios, fuentes, hechos, huellas, `PRAGMA integrity_check` y `PRAGMA foreign_key_check`. Como control negativo sustituir en memoria una huella esperada de las 14 y verificar que se rechaza.
3. Comparar el inventario privado con las huellas del manifiesto. Verificar disjunción entre sets de huellas de preguntas normalizadas y repetir con una huella copiada a otro set. Conservar C fuera de cualquier ajuste.
4. Ejecutar `CCACHE_DISABLE=1 cargo test --offline --locked --manifest-path <clon-a0>/backend/Cargo.toml` en un entorno que permita los sockets de loopback de los dobles HTTP. En el frontend del clon usar `npm ci` y `npm test`. Configurar el Chromium de Playwright para probar los casos de navegador.
5. En cada brazo resolver `docker compose -p <proyecto> -f <clon>/compose.yaml -f <repo>/pruebas/capacidad/compose-8g.yaml config --format=json`. Confirmar los cuatro presupuestos, igualdad con memoria más swap y aislamiento de los nombres de volumen. Verificar memoria disponible, alimentación, temperatura y PSI de memoria en el anfitrión antes de cualquier carga. Rige el [contrato de recursos](../../../../specs/002-optimizacion-recursos/contracts/recursos.md#protección-del-anfitrión).

## 5. Mediciones anteriores y posteriores

No se iniciaron contenedores de ensayo ni se enviaron inferencias. El [registro de disponibilidad del anfitrión](../../../../specs/002-optimizacion-recursos/evidencias/I1/20261217T124202Z-I1-1501dea0/pruebas/preflight-anfitrion.csv) pertenece a la comprobación de seguridad y queda fuera de las métricas de carga. Las tres lecturas entre 12:47:38 y 12:47:40 UTC quedaron entre 9.832.768 y 10.019.964 KiB disponibles. El presupuesto y el margen del SO requieren al menos 10.485.760 KiB, antes de contabilizar otras cargas aún no presentes. El equipo funcionaba con batería al 67 %.

## 6. Cambios observados

No hay diferencia antes/después ni estimación de ahorro. RAM por brazo, latencias, inferencias y trabajo útil quedan sin observar, al igual que la capacidad por agente y la capacidad global.

## 7. Datos y correspondencias

- [Resultados de pruebas y preparación](../../../../specs/002-optimizacion-recursos/evidencias/I1/20261217T124202Z-I1-1501dea0/pruebas/resultados.json).
- [Correspondencias de A01–A23, E01–E24 y R4 T01–T15](../../../../specs/002-optimizacion-recursos/evidencias/I1/20261217T124202Z-I1-1501dea0/pruebas/correspondencias.csv).
- [Mapa de las 32 responsabilidades](../../../../specs/002-optimizacion-recursos/evidencias/I1/20261217T124202Z-I1-1501dea0/pruebas/responsabilidades.csv). Las pruebas dirigidas de A0 se distinguen del control completo en todos los builds.
- [Inventario y huellas](../../../../specs/002-optimizacion-recursos/evidencias/I1/20261217T124202Z-I1-1501dea0/archivos.csv). La reserva C parcial y su inventario están en el depósito privado de la campaña. No se produjeron series de rendimiento para graficar.

## 8. Resultados, limitaciones y regresiones

La preparación de A0 produjo tres escenarios, 14 fuentes y cinco hechos. SQLite informó integridad correcta y ninguna infracción de FK. La primera ejecución Rust tropezó con un directorio de caché de C de solo lectura y con la restricción de loopback del sandbox. La repetición con caché desactivada y acceso de loopback aprobó 71 pruebas, sin fallos, con ocho omitidas. Treinta casos dirigidos del mapa de responsabilidades constan en la batería. Las comprobaciones con motor real y los recorridos históricos de carga no se sustituyeron con dobles.

En frontend pasaron ocho pruebas con Chromium. Se ejecutaron por separado los dos controles que requieren una base explícita. Reserva pública pasó con 84 archivos revisados, 117 respuestas y cero coincidencias reservadas. Paridad histórica falló en A0: el chat integrado mide 180 px y la referencia Semana 5 mide 294,172 px. Se conserva la discrepancia para T033, T037 y T120. El ejecutor histórico pasó su prueba aislada con doble.

La batería Rust y los casos de frontend de referencia forman parte de A0. La instrumentación de A y la lógica de B siguen pendientes y no hay regresiones comparativas que atribuir a M02. La custodia privada conserva una copia local verificada. Queda pendiente el respaldo independiente antes del cierre de campaña.

## 9. Dictamen y continuidad

T001–T003 satisfacen la fijación, el inventario parcial sellado y la trazabilidad. La inspección estática de T004 es reproducible. Su validación efectiva sigue abierta por falta de margen de memoria y porque todavía no se observaron cuotas, swap, modelo, carga y guardas con contenedores de ensayo. T005 requiere T004 y la primera observación focal A0 antes de instrumentar. Mantener abiertas T004–T146. Preparar y comparar una nueva revisión únicamente tras verificar el perfil en condiciones aptas. En I1, todo control de la lógica nueva de B que implique inferencia usa dobles. El contraste real de B requiere T087, bajo planificador, con renovación demostrada de la toma del Evaluador y prueba de pérdida de renovación antes de despachar.
