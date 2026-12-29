# T090 · preflight del harness saneado para T103

Después de la M completa con commit limpio se actualizó el test para escribir una oferta visible que solo contiene categorías, cantidades y hashes canónicos. El manifiesto privado con el detalle del calendario sigue en la carpeta temporal del banco para ejecutar las solicitudes; `oferta-fijada.json` no lo copia ni lo publica. El test pasó en 47,55 s con factor temporal 0,05: 75/75 confirmadas, 72 entrevistas útiles y tres entregas visibles.

El digest lógico de la oferta coincide con el de la M completa: `d48855427e47ec88f5b770ab21954bdfef16973e27b46fc6faa1cdeec897e1be`. Para la entrada concreta de este preflight, el digest canónico completo es `4a9d8aeeb3721a1d734f9335e4c37a84f605636b52cb8335b899108718c42bde`. El test comprueba que el JSON público no contenga campos `texto`, `respuesta`, `identidad`, `intento`, `sesion` ni `cookie`.

SQLite volvió a reportar `user_version=29` y 78 objetos con el mismo hash canónico de esquema. La CPU de hilo SQLite se correlacionó en las 75 filas, sumando 1.081.847 µs (rango 6.124–48.942 µs). `copias_bytes` y `sondeos_internos_sqlite` permanecen `null`; este test corto valida la salida saneada y la correlación, no sustituye la serie completa ni demuestra coste de servicio.

La serie íntegra anterior se conserva en [20261221-T090-revalidacion-clean-2fd](../20261221-T090-revalidacion-clean-2fd/informe.md), medida desde `2fd35868ec2e1490220b9ce17950930320db37b9`. Este preflight usa el mismo SHA como base declarada, pero ejercita un árbol modificado después de esa campaña; su huella de test está en el manifiesto. El nuevo formato evita que futuras repeticiones para T103 requieran reemplazar a mano la oferta.

## Archivos

- [Manifiesto](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-preflight-harness/manifiesto.json)
- [Oferta saneada](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-preflight-harness/oferta-fijada.json)
- [CSV](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-preflight-harness/metricas.csv)
- [Medición JSON](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-preflight-harness/medicion.json)
- [Esquema SQLite](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-preflight-harness/esquema.json)
- [Entregas saneadas](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-preflight-harness/entregas.json)
- [Observaciones](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-preflight-harness/observador.txt)
- [Huellas SHA-256](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261221-T090-preflight-harness/SHA256SUMS)
