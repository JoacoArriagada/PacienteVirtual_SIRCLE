# I8 · auditoría T144 · matriz de controles y responsabilidades · 22 dic 2026

## Dictamen de auditoría

Se cotejaron las 62 filas del crosswalk T003 y las 32 responsabilidades contra el expediente y la matriz actual, sobre el candidato de producto 7774fc8fe3e386bf955eb730e66d44507e214cba. El registro por control está en [controles.csv](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261222-T144-auditoria/controles.csv): cada fila contiene la referencia y texto del oráculo, tareas previstas y marcas observadas, resultado histórico T003, resultado observado, alcance, SHA de producto, SHA de fuentes de prueba disponibles, artefactos y sus SHA-256, fecha/comando documentado y condición de reanudación. Los vacíos se representan como ausencias; no se interpretan las marcas [X] como aprobación adicional del oráculo.

## Estado de los 62 controles

| Familia | Controles | Pasa funcional con doble | Parcial | Pendiente de campaña | No comparable |
|---|---:|---:|---:|---:|---:|
| M02 A01–A23 | 23 | 0 | 16 | 7 | 0 |
| M01 E01–E24 | 24 | 2 | 20 | 2 | 0 |
| R4 T01–T15 | 15 | 0 | 0 | 0 | 15 |
| **Total** | **62** | **2** | **36** | **9** | **15** |

Los dos controles con resultado funcional completo identificado son E12 y E22, con dobles locales. El expediente T103 registra para E12 A: 3 aciertos y 1 omisión, 9.000/10.000; B: 1 acierto, 2 errores y 1 omisión, 7.000/10.000; ocho citas propias por clase y prioridad de la contradicción ECG. E22 tiene 23/23 en la ejecución actual dirigida. Ninguno equivale a una aceptación con Qwen real.

Las nueve filas que esperan campaña conservan sus IDs y reanudación en el CSV: A06, A07, A08, A14, A19, A20, A21, E23 y E24. Las 15 referencias R4 solo están disponibles como referencias de T003 (sección/línea); el documento R4 no está presente en el workspace y por eso no se compara el contenido normativo ni se les asigna un pase.

La distribución de tareas previstas marcadas —A 16 completas, 6 parciales y 1 sin marca; E 22 completas y 2 parciales; R4 8 completas, 6 parciales y 1 sin marca— es un indicador de preparación, no un resultado de control. T003 conserva sus 62 valores históricos «pendiente de ejecutar íntegramente por build».

## Responsabilidades de agentes

El registro contiene las 32 combinaciones (LR, Nannu, Dan Sparks y Evaluador, ocho responsabilidades por agente). T003 documenta 30 pruebas dirigidas verdes solo en A0 y deja dos controles explícitos pendientes: LR 04_identidad_acceso y Nannu 07_enrutamiento. Las columnas A y B permanecen pendientes para las 32 responsabilidades. La suite actual del candidato (39 suites, 214 aprobadas) no se atribuye a filas individuales sin un resultado por responsabilidad y perfil.

## Correcciones y hallazgos de trazabilidad

- La matriz actual tiene 147 filas y cero enlaces a archivos inexistentes tras cotejar informe y archivo. Se corrigió T002 para enlazar su informe disponible y señalar que oraculos.json está en un depósito privado fuera del workspace. C no se abrió ni se consultaron sus originales.
- Se corrigió la ubicación del CSV histórico de T090. Se actualizaron las filas actuales de T138/T139 y se incorporaron evidencias de activación, reversión y rectificación de T140/T141.
- Se incorporó T142 después del E2E de Chromium sobre 7774fc8, y T143 después de T142. Sus evidencias y estados funcionales están enlazados en la matriz.
- El paquete histórico I8/20261220-T142-T143-preparacion-0d2091a8 conserva dos entradas de SHA256SUMS que no coinciden con sus archivos actuales (public-manifest.csv y scan_public.mjs). No se reescribió el original; el paquete actual de T142 tiene su propio manifiesto y huellas válidas.

## Límites de aceptación

Qwen real, Compose en el host, SC-15, mejoras de capacidad y cupo siguen sin demostrar. Los 17 hitos físicos/de campaña permanecen fuera de las 129 tareas funcionales. La auditoría conserva por separado el alcance de doble, los controles focales y las ausencias.

## Archivos de auditoría

- [Crosswalk por control y responsabilidad](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261222-T144-auditoria/controles.csv)
- [Conteos reproducibles](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261222-T144-auditoria/conteos.json)
- [Generador de la tabla](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261222-T144-auditoria/generar_auditoria.py)
- [Huellas](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261222-T144-auditoria/SHA256SUMS)
