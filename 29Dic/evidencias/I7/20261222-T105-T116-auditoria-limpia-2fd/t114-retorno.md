# T114 · retorno con doble · 22 dic 2026

## Alcance y resultado

El test nuevo [`backend/tests/t114_retorno.rs`](../../../../backend/tests/t114_retorno.rs) ejercita la ruta funcional completa con una SQLite temporal y un servidor HTTP sintético de loopback. En una exportación limpia de `2fd35868ec2e1490220b9ce17950930320db37b9`, más este test, compiló y pasó **1/1**. No depende de los cambios sin confirmar de `recuperacion_e22.rs`; la exportación de prueba incluyó solamente `backend`, `datos` y el archivo nuevo. No se extrajo `C`.

El recorrido verifica:

- Sin motor, el alumno conserva una pregunta rápida (`201`) y lectura segura (`200`); la entrega queda sin evaluación.
- La caída se representa controladamente poniendo la entrega en intervención docente (`manual=1`, `motor_indisponible`) dentro de la copia temporal.
- Con un doble local, la reactivación docente confirma el ciclo 1 (`200`). La cola procesa una vez y la siguiente consulta queda vacía.
- La base tiene una sola evaluación, revisión inicial, traza y ejecución confirmada. El doble recibió una invocación; lectura de evaluación y traza devuelven `200`, y el acuse de reactivación conserva la entrega.

La respuesta del doble contiene omisiones sintéticas para los criterios; no se usa Qwen real ni se descargan/cargan modelos. La prueba no espera el cambio automático a manual por plazo, no acredita una caída física y no levanta Compose. Por eso aporta el control integrado de retorno con doble para T114; sigue pendiente repetirlo en el candidato integrado después de T100–T102 y de sus dependencias.

## Comandos y resultados

Expectativa en cada invocación autorizada: ejecutar el doble solamente en `127.0.0.1`, terminar sin servicios externos y comprobar una evaluación única.

| Contexto | Comando | Resultado |
|---|---|---|
| Worktree, sandbox normal | `cargo test --offline --locked --manifest-path backend/Cargo.toml --features dobles-m02 --test t114_retorno -- --nocapture` | No llegó al flujo del doble: `TcpListener::bind("127.0.0.1:0")` devolvió `PermissionDenied: Operation not permitted`, código 101. Causa: el sandbox restringe sockets de loopback. |
| Worktree, loopback local autorizado | `cargo test --offline --locked --manifest-path backend/Cargo.toml --features dobles-m02 --test t114_retorno -- --nocapture` | **1/1**, código 0, 0,11 s. |
| Exportación limpia de 2fd, loopback local autorizado | `CARGO_TARGET_DIR=/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_SIRCLE/backend/target cargo test --offline --locked --manifest-path /tmp/m02-t114-clean-2fd-20261222/backend/Cargo.toml --features dobles-m02 --test t114_retorno -- --nocapture` | **1/1**, código 0, 0,12 s. |

La exportación limpia se creó con `git archive 2fd35868ec2e1490220b9ce17950930320db37b9 backend datos`; luego se copió únicamente el test nuevo. Ambos comandos autorizados usaron el doble sintético, no Qwen ni Compose.

## Huellas

- SHA-256 de `backend/tests/t114_retorno.rs`: `8ade1bdb4e150b3f6f4c1c1575d1cacda9e24ca677da2a3df02b60bd4676ef35`.
- SHA-256 de la exportación limpia `backend` + `datos`: `a503df0fca9cf3c2f3ef31884f77ffe99eeea5853fdd5fea2c8efde35b5b94ef`.
- Árbol Git del candidato: `7a1b33a14bd13f3b228299d0ca0040aaf005e4c0`.

Los resultados numéricos de la repetición no escalada del bloque amplio de pruebas se conservan separados en [`resultados.json`](../../../../specs/002-optimizacion-recursos/evidencias/I7/20261222-T105-T116-auditoria-limpia-2fd/resultados.json); esa limitación de loopback no cambia el pase aislado limpio de T114.
