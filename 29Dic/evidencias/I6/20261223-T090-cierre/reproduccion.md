# Reproducción de T090

## Identidad y aislamiento

La serie se ejecutó desde una copia derivada del checkout limpio del producto `b1ea50f686295b125718547f0e5f825601408bab`. Se cotejaron byte a byte los archivos compilados y los guiones con ese checkout, salvo el lockfile de la variante experimental de Cargo. El checkout mantuvo su estado limpio. El [manifiesto](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261223-T090-cierre/manifiesto.json) registra ambas huellas de compilación y la oferta fijada antes de ejecutar. La referencia histórica A0 de M01 es `ee733de7a03083c3c1492aba041c21ed16ab37de`. El punto de partida de M02 para esta instrumentación es `7774fc8fe3e386bf955eb730e66d44507e214cba`.

El banco arranca servicios de prueba en loopback, prepara una base SQLite temporal y usa trabajadores reales con un doble HTTP de latencia fija. No necesita Compose ni servicio de inferencia externo. Usar Node 24, dependencias Cargo locales y destinos nuevos. Los brutos quedan en el directorio de ensayo de acceso restringido. El exportador solo publica el CSV por referencia de guion, la oferta por huellas y el resultado agregado. [Plan de custodia](../../../../specs/002-optimizacion-recursos/evidence-plan.md#archivo-y-trazabilidad)

## Compilación y ejecución

Desde un checkout limpio de la revisión indicada, elegir `BASE_SQLITE` como la ruta al paquete local `libsqlite3-sys-0.35.0`, `NODE24` como la ruta absoluta a Node 24 y `LAB` como un directorio privado nuevo fuera del checkout. Las variables de esta receta corresponden a una copia de laboratorio.

```sh
umask 077
mkdir -p "$LAB/fuente/backend" "$LAB/brutos"
cp -a backend/src backend/tests backend/migrations backend/Cargo.toml backend/Cargo.lock backend/build.rs "$LAB/fuente/backend/"
cp -a datos pruebas "$LAB/fuente/"
python3 tools/preparar_sqlite_sondeos.py "$BASE_SQLITE" "$LAB/sqlite-m02"
cd "$LAB/fuente"

export CCACHE_DISABLE=1 CARGO_TARGET_DIR="$LAB/target" SIRCLE_SQLITE_SONDEOS=1
export SIRCLE_M02_HTTP_DOBLE=1
export SIRCLE_M02_SHA=b1ea50f686295b125718547f0e5f825601408bab
export SIRCLE_M02_SALIDA="$LAB/brutos" SIRCLE_NODE="$NODE24"

cargo test --offline --manifest-path backend/Cargo.toml \
  --config "patch.crates-io.libsqlite3-sys.path='$LAB/sqlite-m02'" \
  --features dobles-m02,sondeos-sqlite-experimental --test sondeos_sqlite

cargo test --offline --locked --manifest-path backend/Cargo.toml \
  --config "patch.crates-io.libsqlite3-sys.path='$LAB/sqlite-m02'" \
  --features dobles-m02,sondeos-sqlite-experimental --test m_observado \
  serie_m_observada_en_tres_ventanas -- --ignored --exact
```

El primer comando resuelve la dependencia local sobre el lockfile de la copia de compilación. Registrar la huella de ese lockfile e iniciar la segunda ejecución con ese resultado fijado. La escala por defecto es 1. La variable `SIRCLE_M02_ESCALA_TIEMPO_PRUEBA=0.05` solo se usa para verificar los contadores con 47 segundos de calendario. Para publicar, ejecutar `python3 publicar.py "$LAB/brutos" manifiesto.json "$LAB/publicado"` con un destino nuevo. El exportador verifica el esquema, la oferta, las 75 filas, la visibilidad, el número exacto de intercambios IPC por ruta y las sumas de copias y de CPU. El control negativo eliminó un dato de sondeos de una copia de preflight y fue rechazado antes de publicar.

## Fronteras de las métricas

- **Sondeos.** Se incrementa un acumulador local al hilo en la entrada del callback nativo de `busy_timeout`. Se lee y reinicia antes de abrir SQLite y después de cerrar la conexión en la misma clausura. Se cuentan los sondeos efectivos de las conexiones asociadas a la operación. Una consulta que adquiere su bloqueo inmediatamente puede tener cero sondeos. El recuento de `BEGIN IMMEDIATE` y el tiempo de espera se guardan en columnas distintas. El mantenimiento periódico y la búsqueda de una cabecera antes de conocer a qué entrega corresponde quedan como actividad de servicio.
- **Copias.** La columna `copias_bytes` suma las copias `SQLITE_TRANSIENT` realmente efectuadas por SQLite y las copias de aplicación instrumentadas en materialización de turnos, lectura de instantánea y rúbrica, texto/candidatos/criterios de inferencia, recepción en el búfer IPC y detección de acuses sin evento. Mover un valor o compartir un `Arc` no produce una copia profunda. Se guardan por separado los tamaños serializados de instantánea, HTTP e IPC. Quedan fuera de la métrica las operaciones de memoria del asignador, el kernel y otras fronteras de librerías.
- **CPU.** El backend suma CPU de hilo alrededor de cada `poll` de las tareas observadas y de las clausuras bloqueantes, incluida la apertura de SQLite. El trabajador se mide con el reloj de CPU del proceso durante cada intercambio IPC exclusivo. Las entregas incluyen la evaluación asíncrona y las consultas docentes correlacionadas. El resultado mide CPU de aplicación atribuible. La CPU agregada del cgroup compartido se conserva por separado y no se distribuye entre solicitudes. El costo real de Qwen requiere motor y perfil físico.
- **Visibilidad.** La recepción del detalle docente se correlaciona con el mismo trabajo que se confirmó. Se informa el tiempo desde el acuse y una cota desde la primera llegada usando como extremo inicial la emisión del primer POST en el mismo reloj de cliente. El tramo commit–detección también se conserva como cota. Cada origen está identificado en los resultados.
