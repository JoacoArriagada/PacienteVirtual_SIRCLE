# T145 · Actualización del informe funcional para el candidato 6+2

## Candidato y trazabilidad

- SHA de producto: `e1a233bddfdba77163c3f9fc501b329845bdeb68`.
- Árbol de producto: `8778f6dcf9154daac7a7cb7ab1e0b46a083d582c`.
- HEAD del checkout de evidencia: `9c01359340428d5ef00047271e5ed8b06cc019e8`.
- El informe funcional anterior es `evidencias/I9/20261224-T144-T145-b87a49e2/T145-informe-funcional.md`, producto `b87a49e278c0a10577399dcbfc98f487ed6cc5f2`. Su SHA-256 es `349e04f47c45a13f52723131509d340aeab73ca470cb50b1a225ad1a104e9e9e`; el manifiesto de aquel expediente es `32452581cbbc1ca4140c22c0b796b6371ba578dba000b99501844997a51cbe1e` y se verificó.

## Delta de producto desde T145 anterior

`e1a233bd` desciende de `b87a49e2`. Entre esos commits solo cambiaron la distribución de cuotas, el inicializador y las guardas/validadores de recursos: `backend/src/app/estado.rs`, `backend/src/app/recursos.rs`, `backend/tests/preparacion.rs`, `compose.yaml`, `inferencia/preparar.sh`, los perfiles `.env`, `pruebas/capacidad/compose-6g.yaml`, el preflight y sus pruebas, `pruebas/capacidad/recursos.test.ts` y `contracts/recursos.md`. No cambió código de interfaz ni de los flujos clínicos de entrevista, entrega o evaluación. El expediente conserva el informe b87 como base y añade los controles de los componentes modificados, sin atribuir al candidato e1a resultados de rendimiento comparativo.

## Controles repetidos sobre e1a

- **T116 y dependencias técnicas afectadas:** 67/67 pruebas Rust (47 unitarias, preparación 3/3, recuperación E22 9/9, restauración 5/5 y router 3/3); retorno T114 1/1 con `dobles-m02`; Node de recursos/preflight 12/12; Compose 6+2 resuelve con código 0. Las salidas y sus hashes están en `20261227-T116-recheck-e1a233bd/`.
- **T049, identidad local del tokenizer:** el verificador del prefijo GGUF confirma `qwen35`/GPT-2, la plantilla contractual y cobertura BPE de 256 bytes. Es validación offline; todavía no fija la cota de un vector concreto ni autoriza una llamada. Ver `20261227-T049-tokenizer-e1a233bd/`.
- **Despliegue protegido:** r4 pasó el preflight 6+2 y verificó cuotas efectivas de inferencia/backend/frontend/sqlite-init de 5632/256/128/128 MiB, swap 0 y digest contractual de Qwen. La recuperación de la marca SQLite por cambio de boot pasó `quick_check=ok` y conservó las 53 tablas; la carga física del modelo no produjo texto. Las muestras del cgroup mostraron presión alta tras cargar y cero OOM; el despacho permaneció cerrado. Detalle en `20261227-r4-qwen-reanudacion-e1a233bd/`.
- **T128 sobre el candidato actual:** 100 sesiones ficticias, dos rondas, 200/200 lecturas, 100 historiales propios, 100 accesos ajenos denegados, cero cruces/duplicados e inferencias. p95 descriptivos 344/316 ms. Se construyó el binario desde e1a y la prueba usó una copia SQLite local con Ollama inaccesible. Evidencia en `20261227-T128-e1a233bd/`.

## Dictamen actualizado y límites

El material T145 de b87 conserva los resultados funcionales de navegador, aislamiento, integridad, colas, T139–T144 y la matriz por revisión. El delta de e1a revalida el perfil, las guardas, el arranque protegido, el retorno funcional y la lectura autenticada; no cambió los flujos de paciente/docente. Esto proporciona un expediente funcional actualizado para que Joaquín emita T146 sobre el SHA indicado.

La aceptación contextual y de evaluación con Qwen real sigue pendiente: no se hizo generación clínica ni E12, y el estado de despacho termina en `calibracion_pendiente`. La ruta rápida registrada es determinista, con cero filas de inferencia. T005/T115 y la campaña SC-15 tampoco se acreditan como comparación de rendimiento; C permanece sellado. T090 y su expediente original no se modificaron.

No se cambia ninguna marca de tarea en este suplemento. El registro de T146 debe guardar la decisión explícita de Joaquín sobre el SHA de producto anterior y la huella de este informe/expediente.
