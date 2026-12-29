# T049/T051 · Verificación local del GGUF y BPE de Qwen 3.5 4B

## Identidad y método

Se ejecutó `pruebas/capacidad/verificar-tokenizador-qwen.py` sobre el manifiesto fijado y los primeros 32 MiB del blob GGUF `a9d0a3e1…e2ac50`, leídos en modo solo lectura desde el volumen r4. El prefijo contiene los metadatos tokenizer/template; no se copió ni inspeccionó el resto de los pesos para esta validación.

```sh
python3 pruebas/capacidad/verificar-tokenizador-qwen.py \
  specs/002-optimizacion-recursos/evidencias/I9/20261227-T049-tokenizer-e1a233bd/manifest.json \
  specs/002-optimizacion-recursos/evidencias/I9/20261227-T049-tokenizer-e1a233bd/qwen.gguf.prefix
```

## Resultado observado

- Manifiesto `d8b0f5e9…e38c04` y capa del modelo `a9d0a3e1…e2ac50` fijados.
- `general.architecture=qwen35`, modelo tokenizer `gpt2`, pretokenizador `qwen35`.
- Plantilla GGUF SHA-256 `a4aee8af…9c28f715`, coincidente con el contrato.
- Vocabulario de 248.320 tokens, 247.587 fusiones y cobertura de los 256 bytes del alfabeto GPT-2 para la cota conservadora del BPE.
- Ventana declarada por metadatos GGUF: 262144. La ventana efectiva del motor queda `null` en este verificador; `/api/ps` observó 2048 para entrevista. El resultado no atribuye una ventana evaluadora.

`tokenizer-verification.json` tiene la salida completa; `qwen.gguf.prefix` y `manifest.json` permiten repetir el análisis sin cargar el modelo. La cota de bytes de `shared/presupuesto.rs` queda respaldada para esta plantilla y vocabulario.

## Lo que no acredita

Esto es offline y no produjo inferencias. Verifica identidad de tokenizer, plantilla y cota, pero no fija una cota de un vector clínico concreto, no crea permiso `control.modo=ensayo` y no mide tiempo de servicio. Por eso T051/T087 todavía requieren preparar un vector exacto, vincular su intento y huella a un permiso individual del planificador, y observar costes reales antes del despacho ordinario. La calibración ordinaria sigue ausente y el despacho continúa protegido.
