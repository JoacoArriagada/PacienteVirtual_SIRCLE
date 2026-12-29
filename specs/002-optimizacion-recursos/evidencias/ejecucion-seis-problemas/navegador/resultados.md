# Regresión Chromium M02 y CHK090

- Producto: `/home/joaquin/sircle-exp-integrado`, commit `d450bed843311839924e55248602d66b7c38fce2`, árbol `f6a47755b480ac174639953a0bce02c4b05806cc`.
- Ejecución: 2026-12-27 (hora local Santiago).
- Node: `v24.18.0`; Chromium ejecutable: `/home/joaquin/.cache/ms-playwright/chromium-1248/chrome-linux64/chrome`.
- Target: `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_M02_6g_5632_20261224/backend/target`.
- Sin Docker ni servicios ajenos; el harness de navegador usa sus dobles y fixtures locales ficticios.

## Controles

| Control | Resultado |
|---|---|
| Instalación lockfile `npm ci --no-audit --no-fund` | 0; necesaria porque faltaba TypeScript en `node_modules` |
| `npm --prefix frontend run build` | 0 en repetición; primer intento 1 por la dependencia ausente |
| `navegador_m02 navegador_rapida_contextual_y_evaluacion_con_permisos_de_un_solo_uso -- --ignored --nocapture` | 0; 1 aprobada, 0 fallidas, 0 omitidas |
| `observabilidad chk090_busca_los_ocho_testigos_en_entrada_salida_traza_y_registros` | 0; 1 aprobada, 0 fallidas, 0 omitidas; 8 testigos y 0 coincidencias no autorizadas |

## Artefactos y privacidad

La salida completa del navegador y CHK090, más cuatro capturas y los JSON generados por el recorrido, se guardan en `/home/joaquin/sircle-exp-chromium-evidencia/browser-private` (permisos de directorio 0700). No se copian al informe ni al repositorio. Los logs saneados son `navegador.stdout.sanitized.txt` y `chk090.stdout.sanitized.txt`; estados y códigos están en `status.txt`. Las capturas privadas tienen huellas en `private-artifacts.sha256`.

No se observó fallo de producto en estos controles. El único fallo inicial fue de preparación del checkout sin `frontend/node_modules/typescript`; se resolvió instalando según `package-lock.json`, sin editar fuentes.
