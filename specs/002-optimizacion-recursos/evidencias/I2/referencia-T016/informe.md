# Referencia funcional de I2

Las regresiones previas al cambio de sesiones ejecutaron 17 pruebas con éxito. Una prueba de LR requiere motor real y quedó omitida. Las pruebas con SQLite temporal y doble incluyen reenvío durante ejecución, intento de acceso ajeno, pérdida del cliente, rollback de entrega, respuesta tardía, mediciones y recorrido de LR. El manifiesto identifica la revisión, las suites y los intercalados controlados. Las métricas reflejan el caso instrumental con doble. Se registran como ausentes las esperas homologadas que no se midieron en este contraste.

Reproducir con `cargo test --offline --manifest-path backend/Cargo.toml --test turnos_reenvio --test entregas --test valoracion --test autorizacion --test agente_lr --test observabilidad -- --nocapture`. Los contratos nuevos de revisión explícita, conciliación GET y migración se verifican en T017–T020.

El control de T018 reprodujo un defecto del código de referencia. Una clave distinta con la revisión ya consumida provocó otra llamada al doble y recibió 503. El contrato M02 exige 409 con una sola llamada total. La prueba queda en rojo intencional hasta implementar la exclusión. La regresión existente verificó por separado un solo acuse ante reenvíos de la misma clave.
