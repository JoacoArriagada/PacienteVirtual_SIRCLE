# T070 · Competencia de canales con reloj y doble

1. **Problema y expectativa.** EV09–EV11 requieren comprobar que las llegadas compiten por un único despacho, conservan su secuencia, respetan el cupo conjunto y se recuperan de un canal caído. El control cubre T070 y la brecha del límite total de T076; no afirma mejora de rendimiento físico, SC-15 ni calidad clínica.

2. **Referencia.** Se parte de `d5d6658242b77bca2b4c464447e7cfd2be177339`; el candidato controlado es `8ee7c6adc15a1a92b382bb03c5789b96b0331b75`. La revisión M01 `ee733de7a03083c3c1492aba041c21ed16ab37de` queda separada y sin métricas nuevas; su contraste real se reanuda en T121. C permanece sellado y no se leyó.

3. **Cambio.** `backend/src/app/planificacion.rs` ahora cuenta las tres colas de entrevista más la cola durable del Evaluador antes de admitir. El evento de observación informa `pendientes_totales`. Se añadió una serie sintética de planificación de reloj controlado con llegada, coste, plazo y fallo fijados.

4. **Reproducción.** En una copia aislada, con Rust `1.100-bookworm`, se ejecutó el comando contenido en `pruebas/resultados.json`. El doble usó seis llegadas, cuatro finales acreditados, una indisponibilidad inducida y una saturación. El oráculo exige orden `LR → Dan → Evaluador`, máximo dos pendientes totales, rechazo del canal indisponible y recuperación de Nannu. No se invocó Qwen.

5. **Observaciones.** La prueba aprobó (1/1). Las cinco llegadas iniciales compartieron instante; los costes declarados fueron 400, 600, 500 y 900 ms por operación. Nannu, indisponible, no obtuvo plaza; la quinta operación se rechazó al estar ocupadas las dos plazas; Nannu volvió después de que la ejecución drenó. Los tiempos de la tabla son marcas de reloj del doble, no mediciones de hardware.

6. **Comparación.** El doble acredita decisiones de planificación con entradas iguales y fallo reproducible. No hay brazo M01 ejecutado en esta prueba ni inferencia sobre latencia, RAM, capacidad o mejoras comparativas.

7. **Soporte.** `manifiesto.json`, `datos/metricas.csv` y `pruebas/resultados.json` conservan entradas, oráculo y salida. Las huellas de código están en el JSON y las huellas de los artefactos se listan en `SHA256SUMS`.

8. **Limitaciones y regresiones.** Las bandas son datos sintéticos de control, no costes calibrados para un anfitrión. La serie con modelo real y el cotejo M01 permanecen pendientes de T121. El control no abre C ni cambia la autorización IPC, las guardas o las barreras de ejecución incierta.

9. **Dictamen.** 2026-12-19. El control funcional de T070 con reloj/doble queda sustentado para esta revisión; la referencia física M01, Qwen, SC-15 y cualquier conclusión de capacidad no se demuestran aquí. T069 y la custodia del sello son sus dependencias previas.
