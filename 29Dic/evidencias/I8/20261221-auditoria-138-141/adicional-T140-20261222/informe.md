# Evidencia adicional T140 · 22 de diciembre de 2026

## Alcance y origen

Este complemento se generó el 22 de diciembre de 2026 sobre el candidato 2fd35868ec2e1490220b9ce17950930320db37b9. Conserva intactos el informe, resultados y manifiesto del expediente del 21. La prueba agrega una variante a una definición V2 sintética dentro de la SQLite temporal de la fixture; no modifica los archivos de catálogo, B ni C.

La procedencia se enlaza con la fila opaca V03 del replay nuevo T139. El manifiesto de 20261221-T139-replay y el manifiesto del expediente de auditoría se verificaron completos antes de agregar esta evidencia; la fila V03 se copia a datos/t139-v03.csv.

La conciliación entre la operación replay V03 y la operación nueva de T140 está en datos/pares.csv. El par coincide por hecho y hash de fuente; la operación T140 y su paráfrasis sintética son nuevas.

V03 corresponde a una selección del hecho lr-inicio, familia desarrollo-inicio-disnea-lr, SHA de fuente d8f99a42e1d27ccef03f4d0a0d2f03f0e20483cb1eb2a98ebc03b4c0bf1a257 y motivo codificado seleccion_respaldada_por_pasaje. El SHA aparecía verificado en la traza del replay T139. Ese origen respalda el hecho de caso, no la frase nueva. La paráfrasis se creó exclusivamente para esta prueba y no se atribuye a conversación histórica ni al corpus.

## Control T140

La definición temporal entrevista-ensayo-prueba-reversion-v2 parte de V1, retira la variante de control «¿Cuándo empezó la disnea?» y añade «¿En qué momento notaste por primera vez que te faltaba el aire?» al hecho lr-inicio. La prueba importa V2 en SQLite de fixture y fija esa versión al crear un alta nueva. V1, su SHA y los datos de catálogo productivo no se alteran.

El resultado final pasa 1/1 en catalogo_reversion y 6/6 en catalogo, ambos con dobles-m02, offline y locked. La alta nueva bajo V2 seleccionó inicio-disnea / lr-inicio, respondió 201 y guardó una traza con V2 y su huella 0da1a187fb44c331e658d7a9481dc30b153fe0f36af8cea4b7888848b36bdadb. La operación creada para la variante fue 2b2798aaf1623573355bb28b68c9ba84.

La prueba conserva la frontera de altas:

- Un intento V1 abierto antes de activar V2 rechaza la variante sintética con 503 y sigue aceptando su variante V1 con 201; su selección permanece V1.
- Un alta hecha con V2 acepta la variante nueva. La frase de control retirada responde 503.
- Tras seleccionar V1 de nuevo, un alta nueva acepta la frase V1 y rechaza la variante sintética con 503.
- El intento V2 ya creado sigue siendo V2 después de la reversión y continúa rechazando la frase retirada.
- La entrega V1 previa mantiene exactamente id, revisión, escenario, versiones de caso/rúbrica, SHA de rúbrica e instantánea; también se conserva estado y revisión del intento. La traza previa se compara completa antes y después. El intento V1 abierto conserva estado y revisión tras la reversión y su traza permanece idéntica.

El registro de ejecución incluye identificadores de operación nuevos de la fixture y no exporta texto conversacional. No se incorporó la paráfrasis al catálogo productivo, a las revisiones de catálogo ni a B. Esta evidencia amplía T140, pero no cambia sus marcas ni resuelve por sí sola la dependencia T139.

## Fallos de preparación y reanudación

1. La primera compilación del test falló con E0609 porque el wrapper de pregunta devolvía un serde_json::Value, no una respuesta HTTP. Se ajustó la aserción al contrato del helper y volvió a compilar.
2. La primera pasada funcional reintentó una misma clave de idempotencia después de incrementar la revisión del intento; el servidor devolvió 409 revision_obsoleta donde el control buscaba comprobar la selección V2. Se corrigió el test usando una clave inédita para esa petición. La suite completa pasó en la repetición final.

## Huellas y límites

Las huellas del test modificado, del catálogo base y de los manifiestos de origen están en resultados.json. El SHA actual del catálogo base coincide con el contenido del candidato; solo cambió backend/tests/catalogo_reversion.rs. Este expediente es evidencia en copia, no adopción de una variante clínica ni correlación histórica V→traza.
