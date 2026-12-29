# T103 · repetición M, E12 y E22 en el candidato funcional

## Candidato y referencia reproducible

Los tres controles se cotejaron contra `7774fc8fe3e386bf955eb730e66d44507e214cba`. El worktree de ejecución estaba limpio antes y después. Para T103 quedan fijados el mismo esquema SQLite 29 de 78 objetos y SHA canónico `07ebecde79bd9493fc39a9386f61277dd26501ccfa1e998dd8c7977fe6593b84`, y el mismo digest lógico de oferta M `d48855427e47ec88f5b770ab21954bdfef16973e27b46fc6faa1cdeec897e1be` que en la revalidación íntegra del 21 dic.

La revisión de referencia se identifica por SHA; el SHA canónico de la oferta completa contiene referencias operativas nuevas en cada ejecución y por eso no se usa como identidad lógica entre series. No se alteraron la serie M original ni sus fuentes bajo custodia.

## Resultados comparados

| Control | Resultado observado | Lectura funcional |
|---|---|---|
| M del 21 dic, doble local | 940,76 s; 75/75 confirmadas; 72 entrevistas útiles; 3/3 entregas visibles; 81 HTTP correlacionadas; 810 observaciones; visibilidad desde acuse 1.028,038 / 1.019,338 / 1.023,849 ms | Serie preservada y referencia anterior. |
| M del 22 dic, doble local | 940,54 s; 75/75 confirmadas; 72 entrevistas útiles; 3/3 entregas visibles; 81 HTTP correlacionadas; 810 observaciones; visibilidad desde acuse 1.021,433 / 1.017,774 / 1.021,844 ms | Repetición completa posterior a T102; misma oferta lógica y esquema. Las tres observaciones quedan muy por debajo de 240 s, sin reemplazar la regla de juzgar cada caso junto con SC-07. |
| E12 A, doble local | 4 criterios; 3 aciertos y 1 brecha; juicios y citas coinciden con el oráculo | Progreso funcional de clase A con evidencia propia. |
| E12 B, doble local | 4 criterios; 1 acierto, 2 errores y 1 omisión (3 brechas); juicios y citas coinciden con el oráculo | La primera prioridad conserva la contradicción del ECG y cita el informe propio. |
| E22, reloj y servicios controlados | 23/23 pruebas aprobadas | Migración, orden y llegada durable, recuperación, reintentos, barreras, resultado tardío, reversión y ausencia de duplicados. |

En E12 cada cotejo clave conserva juicio y cita propios (4/4 por clase); además, una sonda de lectura a la revisión inicial contó ocho criterios con cita de un registro propio en cada clase (8/8). El puntaje observado en esa revisión fue 9.000/10.000 para A y 7.000/10.000 para B; A asignó 100 a los cuatro criterios base y a tres hipótesis, y 0 a la cuarta; B asignó 100 a los cuatro base y a la primera hipótesis, y 0 a las otras tres. La sonda solo leyó la revisión después del test; el añadido temporal de salida al harness se restauró y no quedó en el candidato. La omisión de B no se recodifica como error. La serie M registra el progreso de las 72 entrevistas útiles y la entrega de las tres clases finales observadas. Las mediciones M y E12/E22 usan dobles; no son resultados de Qwen real.

## Controles dirigidos y reanudación

El primer intento de los controles dirigidos corrió dentro del sandbox. **Comando:** `cargo test --offline --locked --manifest-path /tmp/m02-candidate-7774fc8/backend/Cargo.toml --features dobles-m02 --test agente_evaluador coteja_e12_a_y_b_con_doble_sin_activar_qwen -- --exact --nocapture` y `cargo test --offline --locked --manifest-path /tmp/m02-candidate-7774fc8/backend/Cargo.toml --features dobles-m02 --test recuperacion_e22 -- --quiet`. **Esperado:** E12 1/1 y E22 23/23. **Observado:** E12 abortó al abrir loopback con `Operation not permitted`; E22 pasó 6 y falló 17 por el mismo rechazo del entorno. **Causa:** el sandbox restringe puertos loopback que necesitan los servidores locales de prueba. **Reanudación:** repetir los mismos controles con loopback permitido.

La repetición autorizada fuera de ese límite pasó: E12 1/1 y E22 23/23. E12 terminó en 0,52 s y E22 en 32,75 s. Además, ambos forman parte de la suite completa limpia del candidato (39 suites, 214 aprobadas, 0 fallidas, 11 ignoradas).

## Motor real y alcance

No se inició Qwen real ni Compose: este anfitrión no cuenta con una calibración vigente de motor real y el control se ejecutó deliberadamente con dobles. La ruta funcional queda verificada; cualquier serie M con motor real debe conservarse en T129 conforme al plan. No se imputan créditos ni calidad de un motor real, capacidad física ni SC-15.

## Evidencia

- [CSV de pares](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261222-T103-candidato-7774fc8/datos/pares.csv)
- [Resultados, comandos, fallos y reanudación](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261222-T103-candidato-7774fc8/pruebas/resultados.json)
- [Manifiesto y huellas de fuentes](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261222-T103-candidato-7774fc8/manifiesto.json)
- [Serie M completa del 22 dic](../20261222-candidato-7774fc8/T090-completa/informe.md)
- [M preservada del 21 dic](../20261221-T090-revalidacion-clean-2fd/informe.md)
- [Huellas SHA-256](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261222-T103-candidato-7774fc8/SHA256SUMS)
