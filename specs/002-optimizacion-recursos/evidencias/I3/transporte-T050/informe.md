# Límites independientes y datos de transporte

Los marcos IPC con 1.048.575 y 1.048.576 bytes incluidas sus terminaciones pasaron. Con 1.048.577 bytes el lector rechazó antes de deserializar y el escritor no emitió bytes. Se verificaron las solicitudes y respuestas de ambas clases. Un cuerpo HTTP de Ollama de hasta 1 MiB pasó con longitud informada y por fragmentos. Los mismos cuerpos con un byte adicional se rechazaron antes de deserializar. Cuando la respuesta truncada impide acreditar el fin, el intercambio se registra como incierto.

La prueba cruzada aceptó un presupuesto sintético compatible y rechazó su sobre IPC excesivo. También aceptó un marco pequeño y rechazó su cuenta sintética excesiva. La pregunta y las cabeceras de entrada pasan por propiedad, y el candidato comparte la condición con la validación mediante la misma asignación dentro del backend. Las pruebas conservaron la forma JSON y verificaron esa identidad. El búfer queda ligado a cada intercambio.

La comprobación aislada se reproduce con `cargo test --offline --manifest-path backend/Cargo.toml --lib --test mensajes`. El ensayo HTTP usa loopback. La acreditación de la plantilla y del contador del modelo continúa en T049, T051 y T087. Esta evidencia acredita límites del transporte e independencia entre controles, con dobles. [Resultados](pruebas/resultados.json)
