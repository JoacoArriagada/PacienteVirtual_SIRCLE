# Auditoría del inventario de catálogo y disponibilidad SC-15

Fecha: 2026-12-24. Producto inspeccionado `b87a49e278c0a10577399dcbfc98f487ed6cc5f2`, árbol `bba53bc9fa67215d083e2ce855b8afa8a4345fef`. Checkout aislado `PacienteVirtual_M02_catalogo_b87`. No se iniciaron contenedores ni Qwen, no se hicieron pares A/A o A/B, no se modificó el catálogo de producción ni las tareas y no se consultó la partición reservada C.

## Conteos y dictamen

| Medida | Conteo | Interpretación |
|---|---:|---|
| Registros candidatos por pasaje | 61 | Etiquetas preliminares, no 61 intenciones independientes. |
| Anclas de fuente únicas | 26 | Varias etiquetas del mismo hecho/proposición derivan de una línea. |
| Objetivos semánticos preliminares distintos | 43 | Conteo raw repartido entre P01 24, P02 14 y P03 23, con objetivos repetidos entre escenarios colapsados. |
| Objetivos del subconjunto vigente con respaldo/selección comparable | 4 | Cinco reglas activas, con inicio de disnea LR/Dan contado como un objetivo semántico común. |
| Objetivos comparables vigentes en el catálogo (no corpus C) | 4 | Son evidencia del subconjunto activo; no se han validado como corpus C. Los 43 candidatos siguen pendientes de adjudicación individual. |
| Objetivos C validados / pares C completos | 0 / 0 | C permanece sellado; no hay corpus independiente ni pares A0/A/B disponibles. |
| Objetivos adicionales necesarios para llegar a 50 | Al menos 7 | Se requieren siete nuevos objetivos semánticos respaldados si los 43 preliminares sobreviven a la validación. |
| Pares completos de corpus 50–100 en A0/A/B | 0 | No hay manifiesto común adjudicado, dos paráfrasis inéditas y contrastes por objetivo y por brazo. |

Las 61 rutas, líneas y huellas de línea del raw se verificaron contra el árbol local después de traducir el prefijo de ruta registrado `datos/medsp1000/` a `dataset/medsp1000/`. Los 61 archivos existen y los 61 hashes de línea coinciden. Eso verifica la integridad del ancla. El propio raw marca los candidatos como necesitados de validación de significado, voz y alcance, así que el hash no equivale a aceptación clínica.

El raw fija además que hay 43 objetivos candidatos, el mínimo es 50 y quedan 46 objetivos comunes verificados por completar. La diferencia entre “faltan siete sobre el inventario preliminar” y “faltan 46 verificados” es que solo cuatro objetivos del subconjunto actual tienen respaldo/comparación activa. Esos cuatro no constituyen validación de C; por tanto, el conteo de objetivos C validados sigue en cero. No se deben sumar variantes de redacción, voces ni repeticiones del mismo ancla para cerrar el déficit.

## Clasificación revisada

El archivo `candidatos-61.csv` conserva, para cada registro, caso, objetivo, origen, línea, hash, condición de voz, fase, tiempo, polaridad, familia de partición, respaldo y estado de par. Se limita a metadatos y etiquetas. No copia pasajes clínicos ni preguntas/respuestas.

- **Voz.** Los 24 candidatos P01 remiten al actor LR y los 23 P03 a Dan Sparks. Su atribución individual todavía necesita cotejo y decisión de alcance. En P02 hay ocho etiquetas en una ancla HPI con participación de paciente y familiar. El pasaje identifica explícitamente a la paciente para dolor y al acompañante para tos productiva. El resto necesita atribución por hecho. Cuatro etiquetas más vienen de la tabla de historia de P02. El propio inventario destaca como discrepancia revisar origen y voz de su línea 7.
- **Fase.** Las etiquetas no llevan una fase individual en `candidatos_por_pasaje`. El contexto de los tres scripts es una presentación inicial, pero no resuelve si cada afirmación es antecedente, episodio actual o evolución. El raw también exige separar la disnea de inicio de la evolución posterior.
- **Temporalidad y negación.** Hay anclas con tiempos explícitos y estados actuales, previos o negados. Varias etiquetas comparten una misma línea compuesta. Por eso el CSV marca la temporalidad y polaridad como por adjudicar por objetivo. No se puede convertir un estado basal, negación, historia pasada o evolución en una respuesta positiva simple.
- **Familia.** El raw establece grupos separados de desarrollo, validación y calibración con cinco registros cada uno, pero no asigna los 61 candidatos restantes a una partición por familia. El CSV los deja sin particionar. No asigné ni abrí las familias reservadas de C.
- **Equivalencia.** El único mapa de equivalencia raw explícito es `inicio-disnea`, que agrupa `lr-inicio` y `p03-inicio`. Debe resolverse la discrepancia de fase anotada por el raw antes de aceptar el par como misma intención para campaña. No inferí otras equivalencias solo porque dos filas tengan nombres parecidos.
- **Respaldo.** La huella confirma los pasajes. Solo las cuatro intenciones del subconjunto vigente tienen selección comparable documentada en I4. No se trasladan al conteo de C. Las restantes no tienen una decisión independiente por intención que resuelva fuente, hablante, alcance, negación, fase y familia.

## ¿Puede alcanzarse 50–100?

**Todavía no hay evidencia para afirmar que sí.** El inventario actual queda en 43 objetivos preliminares y 26 anclas únicas. Siete objetivos adicionales podrían existir en el material fuente, pero aún no están inventariados y su existencia no se demuestra por tener 9.961 archivos en `dataset/medsp1000`. De los 14 documentos fuente del manifiesto, solo tres son guiones del paciente que originan los candidatos. Los archivos de evaluador, controlador y examinado sirven para cotejo y límites de autorización, no automáticamente como hechos pronunciables por el paciente.

La mejor expectativa verificable es 43 antes de curación y 4 objetivos con respaldo/comparación vigente. El valor final podría ser menor al descartar o separar por voz, temporalidad o fase. Para alcanzar el umbral, se debe identificar al menos siete objetivos nuevos y semánticamente distintos en guiones de actor autorizados y luego etiquetar referencia, dos paráfrasis inéditas de familias diferentes y dos contrastes por intención. Hacerlo requiere revisión humana de material clínico. Este agente no generó esos objetivos ni reutilizó las paráfrasis actuales como objetivos nuevos.

## Disponibilidad por perfil

**C** no es elegible y permanece sellado. El conteo de objetivos validados para C es cero; el raw registra 46 objetivos comunes verificados pendientes respecto del mínimo. Además, el inventario preliminar tiene 43 objetivos distintos, así que si todos sobreviven aún se necesitan al menos siete objetivos independientes adicionales con fuentes autorizadas. No hay pares completos de aceptación. T123 puede registrar la inelegibilidad de C sin abrirlo. T125 debe conservar el déficit y T126 la revisión como no disponible. SC-05 y la cuarta métrica primaria de SC-15 siguen sin demostrar.

**P** no depende de tener C completo. Su campaña puede continuar una vez que se satisfagan las puertas físicas y de motor y se congele el candidato: T005/A0 y T115 a 6 GiB, controles reales de Qwen T087/T088/T120, T121 y T122. Después P requiere cinco pares A/A en T123 y seis pares A/B en T124, con las mismas ofertas, estado, semillas y configuración. T127 y perfiles posteriores se continúan según la regla de continuidad y dependencias. P puede acreditar RAM, p95 confirmado y trabajo útil en plazo, pero esos resultados solos no bastan para SC-15. No se inicia ninguna comparación con este informe.

El `tasks.md` histórico de `b87a49e2` contiene referencias de 8 GiB en T123/T133. El tablero autoritativo local en el checkout coordinador posterior `2903c13f` ya fija T123 y T133 a 6 GiB. Para una campaña se debe congelar explícitamente el tablero autoritativo que gobierna la ejecución junto con el producto. Este informe se mantiene como preparación de inventario y no reescribe las tareas.

## Huellas y comandos de auditoría

- Raw T002 `../archivo-m02/20261217T124202Z-I1-1501dea0/oraculos.json`: SHA-256 `2717c3f340351f1f609cf6c5b9f2bf9f7c4e68183cc1d51ab0accfc70d6c6b17`, coincidente con manifiesto.
- Catálogo de producción `intenciones.json`: `0e1a8c8c0ae5dc4d11fb7724579659387b3c0b8aaec2eda5d6f7ada44f3d9e08`.
- Revisiones de catálogo: `bb35c8c115a78c2e7945cc33d2e1839d552cfe1f32a25c7dac2b2e1f47786471`.
- Resumen I1 de inventario: `7794d9dae6249c77f6a693c4b453d724d7eb0c08d87d298faa7bf75b89953c0f`.
- Resumen I4 de catálogo: `d8ae5c9c6df94cb45953aca20494ab2a9d2c6a4e075a95279b7dcc1da8aa5946`.

```sh
sha256sum ../archivo-m02/20261217T124202Z-I1-1501dea0/oraculos.json
python3 specs/002-optimizacion-recursos/evidencias/I9/20261224-T121-catalogo-sc15-preparacion/validar-candidatos.py
```

La clasificación por fila está en `candidatos-61.csv` y los conteos en `candidatos-61-resumen.json`. Este trabajo no modifica el producto, no cambia T090 y no acredita selección, Qwen, SC-05, SC-15, RAM, latencia ni capacidad.
