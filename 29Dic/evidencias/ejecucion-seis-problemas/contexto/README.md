# Validación focal de proyección

- Base: commit `e1a233bddfdba77163c3f9fc501b329845bdeb68` (B).
- Alcance: cambio de prueba solamente en `src/shared/contexto.rs`; compara el legado de tres turnos recientes con el selector de proyección B dentro del mismo estado ficticio y la misma versión B. No cambia producción.
- Ejecución: `./evidencia/repro.sh` desde `backend/`.
- Log capturado: `evidencia/cargo-test-contexto.log`.
- La prueba cubre 30, 50 y 100 turnos para LR/LR, Nannu/Nannu, Nannu/Acompañante y Dan Sparks/Dan Sparks. Compara la consulta histórica de tres turnos con la proyección B; afirma selección exacta de referencias y exclusión de filas de otra persona/fase.
- Los tiempos son muestras puntuales descriptivas de estas dos rutas con SQLite en el host; no son evidencia de latencia clínica ni comparación de rendimiento entre commits.
- Herramientas del host: Cargo 1.100.1 y Node v22.23.4. Node se registra porque el repositorio también usa pruebas y herramientas JS; esta ejecución fue solo Rust `--lib`.

La copia del script en este archivo de evidencias documenta la corrida del worktree del agente. Para reproducir desde la revisión integrada en un checkout limpio, ejecutar desde su raíz:

```sh
cargo test --offline --locked --manifest-path backend/Cargo.toml --lib \
  shared::contexto::tests::proyecta_referencias_lejanas_tras_concesion_y_alcance_vigentes -- --nocapture
```
