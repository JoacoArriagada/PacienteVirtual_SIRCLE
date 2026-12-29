# Contraste de plantilla y ventana efectiva de Qwen

El 18 de diciembre de 2026 se comprobó el modelo `qwen3.5:4b` Q4_K_M con Ollama 0.40.5 en un contenedor rootless aislado, con CPU, cuota efectiva de 7 GiB para el motor y cero intercambio en su cgroup. Las guardas comprobaron un margen previo de 8 GiB más 2 GiB y el régimen de batería. El contenedor temporal usó el digest fijado de la imagen y del modelo. Esta ejecución no incluyó frontend ni backend en el presupuesto.

La consulta de metadatos mostró un renderizador y analizador `qwen3.5`. La ficha compacta no incluye la plantilla incorporada al GGUF. La validación cruza el digest del inventario, la ficha, el vocabulario ya verificado fuera de línea y el renderizado de los vectores sintéticos. En el perfil de dos mensajes de texto, sin herramientas, imágenes ni pensamiento, el código de Ollama produce el marco esperado y recorta espacios de los extremos, una operación que disminuye el número de bytes. [Renderizador oficial de Ollama 0.40.5](https://github.com/ollama/ollama/blob/v0.40.5/model/renderers/qwen35.go)

| Ventana pedida | Ventana efectiva por secuencia | KV f16 | Memoria estimada por el motor |
| ---: | ---: | ---: | ---: |
| 2.048 | 2.048 | 64 MiB | 3.077.528.615 bytes |
| 4.096 | 4.096 | 128 MiB | 3.146.734.631 bytes |

Los registros de arranque y `/api/ps` coinciden en ambas ventanas. Se observaron cuatro hilos, una secuencia, cero bytes en VRAM y límite de 256 MiB para la caché de prompts. La muestra de Unicode incluyó español, acento descompuesto, emoji y espacios alrededor de ambos mensajes. En ambas ventanas se obtuvo el mismo resultado de renderizado y cero tokens generados. El primer intento local devolvió ese resultado, pero el extractor esperaba un nombre de campo distinto. La repetición leyó `_debug_info.rendered_template` y terminó ambas comprobaciones. [Contrato de Ollama para renderizado](https://github.com/ollama/ollama/blob/v0.40.5/server/routes.go#L3039-L3060)

El binario de M02 verifica el renderizador sin pedir la ficha verbosa y envía `truncate: false` y `shift: false` en ambas clases. Se registrarán por separado el total de entrada, el prefijo en caché y los tokens nuevos si el motor entrega ambos contadores. Una ausencia queda sin dato. [Definición del total en el runner](https://github.com/ollama/ollama/blob/v0.40.5/llm/llama_server.go#L1511-L1523)

Este control verifica la ventana y la cota preliminar de T049. T087 conserva pendientes los despachos reales autorizados, los vectores de frontera y la medición de las bandas de servicio. El renderizado aislado no mide capacidad, calidad de respuestas ni SC-15. [Resultados y custodia](../../../../specs/002-optimizacion-recursos/evidencias/I3/20261218-render-ollama/pruebas/resultados.json) · [Huellas](../../../../specs/002-optimizacion-recursos/evidencias/I3/20261218-render-ollama/SHA256SUMS)
