# T090 · sondeos internos del escritor

SQLite empaquetado por `libsqlite3-sys 0.35.0` configura el manejador nativo con `busy_timeout` de cinco segundos. El código nativo `sqliteDefaultBusyCallback` recibe un contador interno y llama `sqlite3OsSleep` para aplicar su espera. La API pública de SQLite permite instalar un único manejador, por lo que sustituirlo por otro para contarlo cambia el manejador original. La función de sueño también es usada por otras rutas como WAL, por lo que contar sus llamadas globales no permite identificar inequívocamente el callback ocupado.

Comando ejecutado desde el árbol de trabajo con producto base `7774fc8`:

```sh
cargo test --offline --locked --manifest-path backend/Cargo.toml --test contexto referencia_de_espera_y_commit_sqlite -- --nocapture
```

Resultado 1/1 aprobado. Dos conexiones independientes compitieron por una transacción `IMMEDIATE`: con espera cero el segundo escritor devolvió `SQLITE_BUSY`; con espera de cinco segundos esperó la liberación, confirmó y quedaron dos filas. El bloqueo planificado fue 40 ms, la espera observada 54.301.226 ns y el commit 242.272 ns. El ensayo conserva el manejador nativo en la segunda adquisición y verifica funcionalmente esa muestra. No expone el número de invocaciones del callback ni lo correlaciona por operación M.

Para completar el contador se necesita instrumentación de la biblioteca SQLite exacta que registre la entrada de ese callback y relacione cada invocación con la conexión y la operación activa, con controles de ausencia de contención, liberación y agotamiento del plazo. Deben compararse los resultados con el binario nativo y medir la intrusión. Sustituir el dato ausente por el número de `BEGIN`, sleeps globales o un cero no cumpliría ese control. T090 conserva el valor ausente y permanece abierta.

## Prototipo experimental posterior

`tools/preparar_sqlite_sondeos.py` copia la fuente de `libsqlite3-sys 0.35.0` tras comprobar la huella original `c9a0b6829b81d5f1b78392181f09744c818117a725667411d517b98149fcd3be`. Inserta un contador local al hilo en la entrada del callback nativo y una función para leerlo y ponerlo a cero. La amalgamación modificada tiene SHA-256 `c0a93af27f3827242416e500ac0681e34b16f023e4e34de5d23ec851e76055ab`. La opción `sondeos-sqlite-experimental` incorpora esa señal al evento `sqlite` del observador que posee la operación, al comienzo y fin de cada clausura síncrona. Requiere compilar explícitamente contra la copia parcheada mediante `patch.crates-io`; una compilación ordinaria no contiene ni usa el contador.

En una copia aislada del backend se ejecutó `cargo test --offline --manifest-path <copia>/Cargo.toml --config "patch.crates-io.libsqlite3-sys.path='<copia-parcheada>'" --features sondeos-sqlite-experimental --test sondeos_sqlite -- --nocapture`, con `CCACHE_DISABLE=1` y `TMPDIR` en el workspace. Pasó 1/1. El control comprueba cero sin contención, contador positivo con liberación y con timeout, código `SQLITE_BUSY` en el agotamiento y aislamiento entre hilos. Una prueba independiente de la amalgamación en una biblioteca dinámica observó seis callbacks durante liberación tras 40 ms y nueve durante timeout de 100 ms. Son pruebas focales; no acreditan cobertura de cada operación M ni equivalencia integral del rendimiento.

El procesador correlaciona con la referencia de operación los eventos `sqlite` y suma `sondeos_busy_callback` cuando todos los eventos de esa operación lo contienen. Expone este subtotal como `sondeosSqliteObservados`, sin atribuirle cobertura exhaustiva. La instrumentación de copias de integridad de entrega se suma por separado como `copiasIntegridadEntregaBytes`. Los campos totales `sondeosEscritor` y `copiasBytes` siguen nulos. `node --experimental-strip-types --test pruebas/capacidad/observacion-m.test.ts` pasó; el control sintético comprueba seis sondeos y 27 bytes parciales ligados a la entrega, manteniendo ambos totales nulos.

La feature por sí sola, incluido `--all-features`, usa SQLite ordinario y publica la señal de callbacks como ausente. Para activar el contador experimental deben concurrir la feature, la copia parcheada mediante `patch.crates-io` y `SIRCLE_SQLITE_SONDEOS=1` durante la compilación. El ajuste evita una dependencia de enlace con el símbolo experimental en compilaciones ordinarias. La opción explícita debe usarse únicamente con la biblioteca parcheada.

Los intentos iniciales de compilación de la copia fallaron por caché de compilación de solo lectura y después por falta de cuota en `/tmp`; se reanudaron con `CCACHE_DISABLE=1` y `TMPDIR` en el workspace. La reanudación del contador exige comprobar cobertura de todas las rutas y conexiones relevantes, calibrar el coste del parche, y repetir la campaña solo después de verificar la correlación real y el contador de copias.
