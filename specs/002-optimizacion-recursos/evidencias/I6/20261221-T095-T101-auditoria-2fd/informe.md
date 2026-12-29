# I6 · auditoría funcional T095–T101

## Alcance y revisión

Se audita el candidato `2fd35868ec2e1490220b9ce17950930320db37b9` en un clon limpio y aislado. La copia compartida de evidencia no modifica `tasks.md` ni `evidencias/matriz.csv`. Los controles usan dobles y fixtures; no se ejecutaron pruebas marcadas para Qwen real. `agente_evaluador` dejó sus dos pruebas de Qwen ignoradas.

Las tareas quedan abiertas en este expediente: T095 depende de T094, y T096–T101 forman una cadena posterior. Los resultados indican qué comportamiento observó cada control; no sustituyen la puerta de dependencias, la revisión integral ni el cierre de cada fila.

## Controles ejecutados

En el candidato 2fd pasaron:

```sh
cargo test --offline --locked --manifest-path backend/Cargo.toml --features dobles-m02 --test recuperacion_e22 --test agente_evaluador --test version_rubrica --test visibilidad
```

Resultados: `recuperacion_e22` 22/22; `agente_evaluador` 18 aprobadas, 2 ignoradas (requieren Qwen); `version_rubrica` 1/1; `visibilidad` 1/1.

```sh
cargo test --offline --locked --manifest-path backend/Cargo.toml --features dobles-m02 --test entregas --test router --test turnos_reenvio --test observabilidad
```

Resultados: `entregas` 2/2; `router` 3/3; `turnos_reenvio` 5/5; `observabilidad` 1/1.

El 2026-12-22 se repitió el bloque conjunto en el árbol compartido actualizado, con HEAD 2fd pero fuentes/tests modificados: 54 aprobadas, 2 ignoradas (Qwen real), 0 fallidas. La suite de biblioteca completa pasó 47/47. Estos resultados consolidan la regresión tras los suplementos de T098–T100 y el cambio de `revisiones::ultima`; no convierten esos cambios locales en parte del checkout limpio candidato.

```sh
cargo test --offline --locked --manifest-path backend/Cargo.toml --features dobles-m02 --lib
```

Primer intento dentro del sandbox: 41 aprobadas y 2 fallidas al enlazar loopback (`PermissionDenied`, código 1), antes de aserciones, en `app::planificacion::pruebas::revalidacion_fallida_cancela_el_reto_antes_de_autorizar` y `modules::entrevista::ollama::tests::limita_cuerpos_http_con_y_sin_longitud_antes_de_deserializar`. Causa: restricción ambiental de sockets. Reanudación: repetir con autorización local para loopback. La repetición autorizada del mismo comando pasó 43/43. En ambas salidas pasaron los unitarios de recuperación de evaluación `las_esperas_consumen_solo_dos_reintentos_y_no_reabren_incertidumbre` y `los_plazos_conservan_la_barrera_y_no_reinician_la_llegada`.

## Hallazgos por tarea

| Tarea | Evidencia y criterio observado | Límite y conclusión de auditoría |
| --- | --- | --- |
| T095 | `la_entrega_conserva_primera_llegada_y_secuencia_verificadas_al_reenviar_y_reiniciar` conserva llegada, secuencia e inicio de ciclo con reenvío idempotente y copia/reapertura. `ordena_la_cola_por_llegada_y_secuencia_tras_reactivacion_y_reinicio` hace prevalecer llegada y desempate por secuencia frente a `creado_en`, persiste orden tras reinicio/reactivación y asigna una secuencia nueva sin colisión. Un legado mantiene `llegada_verificada=false`. | El grupo confirma el comportamiento dirigido de llegada/orden y persistencia en dobles. No sustituye el cierre previo de T094 ni ensaya todas las fallas de escritura/acuse. **Observado, no cerrable aún.** |
| T096 | `reintento_seguro_libera_permiso_y_usa_toma_nueva` reconcilia un canal ausente sin despacho, espera ~15 s, usa otra toma y confirma una sola evaluación. El unitario `las_esperas_consumen_solo_dos_reintentos_y_no_reabren_incertidumbre` comprueba espera 15/30, límite de dos reintentos y conservación de ejecución incierta. Cuatro casos E22 cubren renovación de toma en llamadas >30 s y pérdida de renovación sin repetir el despacho. | La espera de 30 s se verifica en lógica/unidad, no con una segunda pausa E2E de 30 s. **Subconjunto cubierto; falta revisión integral de presupuesto/permisos y dependencias.** |
| T097 | `los_plazos_conservan_la_barrera_y_no_reinician_la_llegada` comprueba el borde de 240 s, aviso tardío, retención de ejecución incierta/en curso y derivación a manual cuando la espera queda sin ejecución. `conserva_una_evaluacion_tardia_mientras_el_motor_sigue_ocupado` persiste un único resultado tardío válido tras liberar el doble. `salida_tardia_invalida_se_concilia_a_manual_sin_borrador_ni_reenvio` impide repetir una respuesta inválida. | El candidato 2fd no incluye aserción exacta del umbral inicial de 480 s. Como complemento separado, en el árbol compartido actual se ejecutó `cargo test --offline --locked --manifest-path backend/Cargo.toml --features dobles-m02 --lib el_ciclo_`: 2/2, con pruebas de 480 s inicial y 240 s reactivado. Ese archivo estaba modificado y su SHA se registra en el manifiesto; este complemento no se atribuye al candidato limpio 2fd. No se cronometró una espera real de ocho minutos. **Parcial; requiere reconocer ambos alcances y cerrar dependencias.** |
| T098 | `reconstruye_desde_una_entrega_y_su_rubrica_congeladas`, `escenario_sin_examen_no_evaluable`, `resuelve_sin_inferencia_si_no_hay_criterios_aplicables` y `distingue_error_omision_y_acuse_sin_evento` ejercitan entrega/rúbrica versionadas, criterio no evaluable, salida sin llamada cuando no hay criterios y distinción entre error, omisión e incidencia sin descuento automático. En el árbol compartido actual el mismo control inserta un post real después de congelar y compara la entrada antes/después: 1/1; también muta una medición viva y exige que la entrada reconstruida permanezca idéntica. | Pruebas dirigidas de exclusión de post y dato vivo pasan; la modificación del control está fuera del checkout limpio 2fd. **Parcial por dependencias; este criterio concreto ya tiene señal positiva.** |
| T099 | `rastrear_criterio_a_evidencia_y_regresion`, `cita_la_entrega_y_su_version` y `coteja_e12_a_y_b_con_doble_sin_activar_qwen` verifican citas de evidencia propia, rúbrica/versión, esquema de salida y cotejo A/B E12. `compacta_citas_y_verifica_su_criterio_antes_de_recuperar_ids` pasó en biblioteca. En el árbol actual `exceso_evaluador_se_detecta_bajo_permiso_y_no_produce_control_de_envio` pasó 1/1: bajo permiso, cota excesiva da `EntradaExcesiva`, mapea a `RevisarEvaluacion` y no entrega un control de despacho. | Es una prueba del planificador tras permiso, no un recorrido E2E que observe borrador o llamada HTTP; la modificación queda fuera del checkout limpio. **Parcial; el exceso/cota ya tiene señal positiva.** |
| T100 | `rastrear_criterio_a_evidencia_y_regresion` enlaza evaluación, revisión inicial, traza y trabajo terminado. `despachos_concurrentes_guardan_un_solo_borrador_revision_y_traza` verifica unicidad concurrente. `fallo_de_traza_revierte_evaluacion_revision_y_finalizacion_t100` (árbol actual) inyecta `RAISE(ABORT)` en la inserción de traza después de crear evaluación/revisión dentro de la transacción; pasa 1/1 y verifica cero filas finales, trabajo en revisión técnica y ejecución no confirmada. En `revisiones.rs`, `ultima()` ahora lee la fila completa en una sola consulta `ORDER BY revision DESC LIMIT 1`; la suite `agente_evaluador` y el bloque conjunto pasaron después del cambio, incluido el recorrido de rectificación/publicación. | Rollback y consulta de última revisión tienen control/revisión en el árbol compartido modificado, fuera del checkout limpio 2fd. El bloque completo del árbol actual pasa; no se inspecciona el plan de consulta. **Camino exitoso, concurrencia, rollback y consulta simple observados; cierre integral pendiente.** |
| T101 | `reintentar_entrega_exige_docente_asignado_y_motor_y_no_duplica_trabajo` verifica acceso asignado, respuesta de conflicto si falta servicio y exposición de estado, causa, llegada y edad sin crear ejecución/evaluación. `dos_reactivaciones_docentes_preservan_un_unico_ciclo_y_su_acuse` comprueba concurrencia 200/409, un ciclo/acuse, persistencia de llegada/aviso e idempotencia tras reiniciar. El doble solo ofrece estado del motor; no hay llamada de chat en este control. | Cubre la ruta dirigida con doble, no la recuperación real con motor. **Comportamiento de autorización/ciclo observado; cierre dependiente pendiente.** |

## Dictamen

Los controles positivos de cola durable, retry/reconciliación, toma renovada, barrera tardía, evaluación versionada, correlación de citas y reactivación docente pasan con dobles en el candidato 2fd. Los controles nuevos de post, exceso de presupuesto, rollback y consulta de última revisión se ejecutaron en el árbol compartido con `HEAD` igual a 2fd pero archivos modificados, por lo que se publican como suplementos y no como resultados del checkout limpio. La falta de evidencia exacta para 480 s en ese candidato también se complementa con dos unitarios del árbol compartido modificado. Quedan por completar los límites señalados por tarea y las dependencias previas; no se marcan filas con este informe.

## Huellas

`manifiesto.json` identifica las fuentes y el suplemento de 480/240 s. `pruebas/resultados.json` conserva comandos, expectativas, conteos, incidente de sandbox, límites y dictámenes por tarea. `SHA256SUMS` fija estos artefactos publicados.
