# Pruebas y criterios de aceptación

Ejecuta las pruebas en un clon con datos ficticios. Rust usa el archivo de bloqueo y SQLite temporal. Node 24 ejecuta los controles del cliente y del arnés de recursos.

```sh
cargo test --locked --manifest-path backend/Cargo.toml
cargo test --locked --manifest-path backend/Cargo.toml --features dobles-m02
npm --prefix frontend ci
npm --prefix frontend test
npm --prefix frontend run build
node --test pruebas/capacidad/*.test.ts
```

Para el navegador, configura `SIRCLE_CHROMIUM` con la ruta de Chromium o Chrome. Los casos de paridad y reserva que consultan una base requieren una instalación desechable y los parámetros `SIRCLE_PARIDAD_DB` o `SIRCLE_RESERVA_DB`, respectivamente. Configura `SIRCLE_PUERTO_FRONTEND` si la instalación de prueba usa otro puerto. El recorrido de extremo a extremo con Rust levanta un backend y un doble de inferencia.

```sh
cargo test --locked --manifest-path backend/Cargo.toml --features dobles-m02 --test navegador_m02 -- --ignored
```

| Nivel | Casos |
|---|---|
| Unidad y contrato | Límites de contexto, enrutamiento, estado HTTP y mensajes a trabajadores |
| Integración | Fuentes y permisos, migración, reservas, acuses, evaluación durable y restauración |
| Navegador | Entrevista, instrumentos, ficha, razonamiento, entrega, espera y devolución |
| Operación | Compose desde clon limpio, base anterior, reapertura del intento, límites y protección |

Las pruebas marcadas como ignoradas indican en su atributo si requieren el navegador, un servidor aislado, un doble HTTP o Qwen real. Registra pases, fallos y omisiones por revisión. La aceptación del modelo requiere sensores y calibración, una generación contextual persistida y una evaluación contrastada con la rúbrica. Las cifras de rendimiento requieren una campaña física comparable.
