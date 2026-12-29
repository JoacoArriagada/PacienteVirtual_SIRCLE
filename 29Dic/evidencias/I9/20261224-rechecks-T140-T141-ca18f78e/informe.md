# Revalidación focal T140 y T141 en ca18f78e

Fecha: 2026-12-24

## Revisión

- SHA de producto: `ca18f78e45f8ab6e4256d07d182e7520daa06110`.
- SHA del árbol: `b841abcd1a396daed2a2ac5fb438af322e576009`.
- El código y las pruebas de producto no se modificaron para estas ejecuciones.
- Cada prueba usó las fixtures de `backend/tests/fixtures/mod.rs`. `Servidor::nuevo` crea una SQLite temporal independiente en un directorio temporal y la elimina al finalizar la prueba. No se compartieron datos persistentes entre T140 y T141.
- Las pruebas usaron dobles locales, `--offline` y `--locked`. No usaron Qwen real.

## T140

Oráculo: `backend/tests/catalogo_reversion.rs::cambiar_y_revertir_el_catalogo_solo_afecta_altas_nuevas`.

Comando ejecutado desde `backend/`:

```sh
cargo test --offline --locked --features dobles-m02 --test catalogo_reversion cambiar_y_revertir_el_catalogo_solo_afecta_altas_nuevas
```

Resultado: salida 0, 1 aprobada, 0 fallidas. La fixture crea temporalmente la versión V2, la fija para un intento nuevo y comprueba que una instancia abierta en V1 conserva V1. Al revertir a V1, una nueva alta vuelve a usar V1 mientras el intento V2 conserva su versión. La entrega previa y su traza permanecen iguales. La variante añadida solo vive en la definición V2 de la SQLite de prueba.

Archivos de salida: `T140.stdout.log` y `T140.exit-code.txt`.

## T141

Oráculo: `backend/tests/agente_evaluador.rs::rectifica_con_motivo_y_reproduce_desglose_de_v1_despues_de_v2`.

Comando ejecutado desde `backend/`:

```sh
cargo test --offline --locked --features dobles-m02 --test agente_evaluador rectifica_con_motivo_y_reproduce_desglose_de_v1_despues_de_v2
```

Resultado: salida 0, 1 aprobada, 0 fallidas. El control cubre rectificación con motivo y cita propia, preservación del desglose previo y rechazos de autorizaciones, motivos, citas y revisiones inválidas. La evaluación de la fixture es simulada mediante doble.

Archivos de salida: `T141.stdout.log` y `T141.exit-code.txt`.

## Alcance

Estas ejecuciones son rechecks focales sobre el mismo SHA de producto. No cierran las tareas por sí solas, no actualizan `tasks.md` ni la matriz y no completan las dependencias del replay T139. Los logs conservan únicamente salida de pruebas de fixtures sintéticas, incluidos IDs aleatorios de operación e intento, sin texto conversacional. Las huellas de los cinco archivos de este expediente se registran en `SHA256SUMS`, con rutas relativas a la raíz del repositorio.
