# I8 - Preparación aislada de T120 y T128

Candidato c63dc50c3d1c85be58eb83abc21c08ba322b5597, rama feature/prototipo. Los controles se ejecutaron en la copia D bajo el directorio de visualizaciones. El clon principal no se modificó. Esta carpeta documenta preparación y mantiene abiertas ambas filas.

## T120 - Recorridos con doble

npm --prefix frontend run build pasó con Node 24.18.0. Los controles dirigidos de perfiles/comparación pasaron 28/28. Rust 1.100.1 compiló navegador_m02; el binario de prueba se ejecutó en la imagen Playwright fijada con Chromium 156.0.8078.80 y Node 24.24.0.

Oráculo de navegador_rapida_contextual_y_evaluacion_con_permisos_de_un_solo_uso: ambos guiones usaron bases SQLite separadas; verificar-chat-integrado.mjs permitió la ruta rápida sin despacho y exactamente un despacho contextual Lr al doble. verificar-recorrido-modulo01.mjs permitió un despacho contextual Lr y uno Evaluador. La prueba pasó. El chat conservó foco, recuperó su turno y denegó al estudiante la lectura de traza (403); el docente leyó la traza autorizada. El recorrido confirmó entrega, evaluación y publicación de revisión 2. Los scripts usaron localizadores por rol/nombre accesible y generaron cuatro capturas visuales. No se ejecutó un escáner independiente de accesibilidad.

El control histórico A0 de T037 se reutiliza porque el manifiesto identifica el SHA exacto ee733de7a03083c3c1492aba041c21ed16ab37de, el mismo guion histórico y el doble. Los tres SHA-256 del SHA256SUMS coinciden con los blobs Git de su informe, manifiesto y resultados. No se mezcló la ejecución histórica con la del candidato.

## T128 - Lectura B en preparación

Se ejecutó sesiones_abiertas.ts --modulo m02 --lectura-pura --usuarios 100 contra el backend del candidato. La base se guardó en el volumen aislado m02-d-data; API y cliente compartieron un contenedor de ensayo con el puerto 18088 limitado a loopback.

| Ráfaga | Ofrecidas | Lecturas propias | p95 | Referencia histórica | Diferencia descriptiva |
|---|---:|---:|---:|---:|---:|
| 1 | 100 | 100 | 472 ms | 438 ms | +34 ms |
| 2 | 100 | 100 | 444 ms | 384 ms | +60 ms |

Hubo 100 accesos ajenos denegados, cero cruces, duplicados, errores SQLite ocupada, turnos, entregas, evaluaciones o ejecuciones. integrity_check devolvió ok y foreign_key_check cero filas. La telemetría registró cero inferencias de entrevista y evaluación. El modelo permaneció no disponible; la campaña no mide Qwen ni rendimiento físico, y las diferencias frente a la referencia son descriptivas.

El primer intento de preparación de SQLite sobre el bind mount Windows falló con Database cannot be modified because database file has moved. Se aisló a la ruta de datos del contenedor; al mover SQLite a un volumen propio se reintentó y completó el control.

## Reanudación y custodia

T120 sigue abierta hasta integrar/verificar T089 y repetir los recorridos sobre el SHA candidato fijado entonces. T128 sigue abierta hasta cerrar T120 y repetir las dos ráfagas sobre ese mismo SHA. Reanudar con esos SHA y volver a calcular métricas y huellas. La campaña física y las réplicas A/B quedan fuera de este control funcional.

pruebas/resultados.json, datos/metricas.csv y SHA256SUMS contienen el resumen y sus huellas. Los logs, JSON de respuesta y cuatro capturas corresponden a fixtures; se incluyen como artefactos locales y están listados en archivos.csv. A0/T037 se identifica por su SHA exacto y permanece en el expediente I2, separado del candidato c63dc50.

El expediente D se creó sobre el árbol aislado con SHA c63dc50 y se conserva como preparación. SHA256SUMS valida los artefactos presentes en esta carpeta. T120 y T128 se repetirán sobre el candidato integrado después de T089.
