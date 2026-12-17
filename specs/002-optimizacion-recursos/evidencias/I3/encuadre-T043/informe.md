# T043 · Frontera de transporte IPC

El ensayo de encuadre prueba sobres de solicitudes y respuestas de entrevista y evaluación a 1.048.575, 1.048.576 y 1.048.577 bytes, incluido LF. Los dos tamaños válidos pasaron en ambas direcciones. Los mensajes truncados y los excesivos se rechazaron. El escritor devuelve error sin emitir un mensaje parcial. Se aplicó la cota durante la serialización JSON para evitar materializar primero un sobre arbitrariamente grande.

La comprobación usa buffers en memoria. La prueba de permisos y el presupuesto de tokens corresponden a otros controles. Reproducir con `cargo test --offline --manifest-path backend/Cargo.toml --test mensajes el_encuadre`.
