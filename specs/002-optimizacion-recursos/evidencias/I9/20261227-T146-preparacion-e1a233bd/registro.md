# T146 · Expediente preparado, dictamen pendiente

## Objeto exacto del dictamen

- SHA de producto limpio: `e1a233bddfdba77163c3f9fc501b329845bdeb68`.
- Árbol del producto: `8778f6dcf9154daac7a7cb7ab1e0b46a083d582c`.
- El checkout principal de trabajo conserva modificaciones locales en HEAD `2903c13fe2b00e09bac37c3e9711b9ca56cc2597`; no es el candidato a dictaminar. Abrir el SHA de producto anterior en un clon limpio.
- T090 permanece intacta. Ninguna línea de tareas fue marcada por esta preparación.

## Expediente T145 y rechecks sobre el SHA

La actualización de T145 está en `../20261227-T145-refresh-e1a233bd/informe.md`.

- SHA-256 del informe T145: `79b103add3d263ea83ab2a48de9c7314fff80340babe4205a410cd4a7ed34fff`.
- SHA-256 del manifiesto del paquete T145: `627852492f59b16f0f982d13d23e1f0d6a9b122dac63c4827c4261784a03b71c`.
- T049 offline GGUF/tokenizer: `../20261227-T049-tokenizer-e1a233bd/`; SHA-256SUMS `6c9bc75e56b3fffc2ed47e470571415b88891e4bdfd68d34bb5ebe11c9dc5d33`. Confirma la plantilla y la cota BPE, sin crear permiso ni medir generación.
- T116 focal: `../20261227-T116-recheck-e1a233bd/`; SHA-256SUMS `c562992db293b0410048f5408c2b3c9a4332c6675b09e443c9d5eadba1ef7953`.
- T128 con binario construido desde e1a y copia SQLite local: `../20261227-T128-e1a233bd/`; SHA-256SUMS `ffc10d0f60ce4cb74377a616d6082328a678018c551f46d9fbca142ed9e2a4fe`.
- Reanudación Qwen, arranque protegido y ruta rápida determinista: `../20261227-r4-qwen-reanudacion-e1a233bd/`; SHA-256SUMS `0168a14e2acc755fb88d41941e4ae675311a0af0306778beb047a50c6f590a7f`.
- T145 base b87, con manifiesto verificado: `../20261224-T144-T145-b87a49e2/`.

## Límites que deben quedar en el registro

- **Entrega funcional:** lista para decisión sobre el SHA exacto indicado; no hay decisión de Joaquín registrada en este paquete.
- **Aceptación Qwen real:** pendiente. La pregunta nueva fue de catálogo y determinista; no produjo inferencia. No se ejecutaron entrevista contextual ni E12. El despacho ordinario terminó cerrado por `calibracion_pendiente`.
- **Optimización SC-15:** sin demostrar. Este expediente no contiene A/A y A/B comparables con la oferta y corpus exigidos. C sigue sellado y su déficit no se cubre con paráfrasis.

## Campo de dictamen de Joaquín

```text
responsable: Joaquín
producto_sha: e1a233bddfdba77163c3f9fc501b329845bdeb68
informe_t145_sha256: 79b103add3d263ea83ab2a48de9c7314fff80340babe4205a410cd4a7ed34fff
decisión funcional T146: PENDIENTE
fecha: PENDIENTE
comentario/condiciones: PENDIENTE
```

La marca `[X]` de T146 se conserva pendiente hasta que Joaquín registre su decisión explícita sobre este producto y este informe. La aceptación con Qwen y SC-15 se informan como dictámenes independientes aunque se apruebe la entrega funcional.
