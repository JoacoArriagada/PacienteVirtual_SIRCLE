# I6 · auditoría complementaria de T091–T104

## Identificación

- Revisión funcional: `2fd35868ec2e1490220b9ce17950930320db37b9`.
- Rama de pruebas de esta auditoría: tree de `2fd3586` más cambios de test en `trabajos.rs`, `calibracion.rs` y `recuperacion_e22.rs`. Los módulos de ejecución del candidato en `estado.rs` y `trazas.rs` corresponden al SHA indicado. No se tocaron `tasks.md` ni `matriz.csv`.
- No se inició ni contactó un servicio de inferencia; T093 usó una base creada por una prueba con doble.
- Artefactos de navegador, compose y sus resultados están en `pruebas/`; los originales de bases quedaron en `/tmp` y no se incorporaron al repositorio.

## T094 · restauración v28 y compatibilidad del binario anterior

Se amplió `migra_el_orden_de_las_entregas_heredadas_sin_convertirlo_en_hora_de_recepcion`. El control genera el estado heredado en una copia, migra otra copia a v29, repite la migración, verifica estados, secuencias únicas, índice, `integrity_check` y `foreign_key_check`. Después copia el respaldo v28 a una ruta de restauración nueva y confirma que sigue en v28, sin `llegada_ms` y con los dos estados legados intactos.

Para verificar el retorno con código compatible, se extrajo y compiló offline el padre de `94654b4ba219a9d8ce2874e8a16393638a61c05d`, commit que introduce M02 migration 0020. Ese binario corresponde al esquema 28 (`VERSION_CONTEXTO=28`). Su `sircle preparar --db <copia-restaurada> --fuentes <datos-de-esa-revisión> --rubrica-ensayo` terminó con código 0. Después de abrir la copia con ese binario se obtuvo: `user_version=28`, `integrity_check=ok`, cero violaciones FK, 2 trabajos y 0 columnas `llegada_ms`. La preparación se hizo exclusivamente sobre la copia restaurada; el respaldo y cualquier base original quedaron intactos.

Esto acredita ida, repetición y restauración de reversión en copia con el binario anterior. La verificación no conmuta una instalación servida ni reemplaza un volumen activo.

## T097 · bordes CHK046

Se añadieron dos controles unitarios al planificador, usando tiempo controlado:

- Ciclo inicial: 479999 ms desde la llegada no pasa a manual; a 480000 ms exactos pasa a manual con `plazo_de_espera`.
- Ciclo reactivado: 239999 ms desde el inicio del ciclo no pasa a manual; a 240000 ms exactos pasa a manual con `plazo_de_espera`.

Los controles existentes siguen cubriendo el aviso a 240 s, la barrera con ejecución activa y conservación/conciliación tardía. El grupo de pruebas dirigido de `trabajos::pruebas` pasó 5/5.

## T099 · presupuesto y ausencia de copia profunda

Se añadieron dos pruebas enfocadas:

- La ruta de compactación de `contenido_evaluacion` conserva el mismo `Arc<Entrada>` con `Arc::ptr_eq`; hay tres referencias compartidas (fixture, contexto y solicitud), no una copia profunda de la entrega.
- Una solicitud evaluadora que supera la cota del régimen devuelve `EntradaExcesiva` y la resolución para Evaluador es `RevisarEvaluacion`, no una salida parcial. El test de calibración pasó y la suite `presupuesto` pasó 5/5. El control existente de errores de evaluación acredita que no se persiste un borrador cuando el procesamiento falla.

Límite de atribución: el doble de `dobles-m02` fija 80 tokens y no usa el estimador de plantilla de Qwen; por eso no se presenta como prueba integrada del desbordamiento real después de tomar el trabajo. La rama productiva comprueba `consumir_control` tras toma y antes de `enviar_autorizado`; la prueba de sobrepresupuesto valida el estimador y su resolución de revisión por separado. No se activó Qwen para intentar unir ambos controles.

## T093 · recorrido docente actual

Se construyeron imágenes locales de backend y frontend y se usó Compose aislado con volumen propio y sin el servicio `inferencia`. La base de entrada provino de `rectifica_con_motivo_y_reproduce_desglose_de_v1_despues_de_v2`, que pasó con doble y quedó fuera del repositorio. El guion ejecutado fue `frontend/scripts/verificar-revision-docente.mjs`, con `SIRCLE_CHROMIUM` local y `M02_CANDIDATE_SHA=2fd35868ec2e1490220b9ce17950930320db37b9`.

Resultado Playwright, código 0: lista y detalle docente 200; revisión 2 rectificada a revisión 3 con motivo; publicación 201; el titular no ve devolución mientras el post está pendiente y, al omitirlo, ve solo la revisión publicada 3; docente ajeno recibe 403. La reactivación real de la entrega ya evaluada devuelve 409. La reactivación positiva, replay y carrera en la UI usan fixtures; E22 mantiene la prueba backend de ciclos con doble separada.

El registro de Compose enumera solo `backend` y `frontend`; no se inició inferencia. La ruta local que faltaba en la auditoría anterior queda ejecutada sobre el candidato actual.

## Comandos, expectativas, resultados y reanudación

Los comandos exactos y estados se conservan en `pruebas/resultados.json`. Los controles con fallo de preparación se corrigieron y repitieron:

1. Primer ensayo unitario de T097 esperaba leer `ultimo_error` como texto y falló con SQL `NULL`. Se corrigió el fixture a `Option<String>`; reanudación: repetir el grupo unitario, que quedó 5/5.
2. El primer `sqlite3` de la copia v28 usó comillas dobles alrededor de `llegada_ms`, que SQLite interpretó como identificador. Se corrigió a literal SQL con comillas simples; reanudación: la consulta devuelve v28, integridad ok, FK 0, 2 trabajos y 0 columnas nuevas.
3. El primer retiro del volumen Docker dio `volume is in use` porque quedaba el contenedor auxiliar detenido. Se retiró el auxiliar y se repitió; compose y volumen propios se borraron correctamente.
4. La primera pasada Playwright omitió `M02_CANDIDATE_SHA`. Se regeneró el seed desde copia limpia, se etiquetó `2fd3586` y el guion volvió a pasar.

La conexión al socket Docker local y el acceso Playwright a localhost requirieron ampliación de sandbox. Se usaron solo para la pila sintética local, sin inferencia; los servicios, red y volumen de esta prueba ya fueron retirados.
