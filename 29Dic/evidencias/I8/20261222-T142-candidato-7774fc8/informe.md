# I8 · regresión transversal T142 en `7774fc8` · 22 dic 2026

## Dictamen

El candidato `7774fc8fe3e386bf955eb730e66d44507e214cba` pasó los recorridos de navegador con Chromium 156, la regresión de teclado a 1280 × 900, la suite frontend y los controles Rust enlazados de E22, E12 y recuperación. Los dos guiones integrados usaron bases temporales separadas y el modo doble. El recorrido completo produjo tres despachos autorizados, respondió pre y cerró post como omitido, confirmó la entrega, publicó la revisión 2 y mostró 100/100. El guion de chat produjo un despacho autorizado; el recorrido docente produjo dos.

La suite Rust limpia del candidato tiene 39 suites, 214 aprobadas, 0 fallidas y 11 ignoradas. La suite frontend pasa 8/8. El control de teclado pasa 4/4 acciones con foco visible de 3 px, una sola entrada de historial y cero solicitudes API. Se guardaron cuatro capturas del recorrido integrado y cuatro del control de teclado.

## Alcance y oráculos

- `quickstart.md` exige Node 24, `SIRCLE_CHROMIUM`, pruebas independientes y un recorrido separado con doble. Se usó Node 24.18.0, Playwright Core 1.64.1 y Chromium 156.0.8078.4.
- El E2E de `navegador_m02` corrió sobre el clon limpio del SHA indicado, con dobles y SQLite temporal independiente por guion. Verificó entrevista rápida/contextual, pre/post, medición registrada, orden/informe, hipótesis, entrega, evaluación, revisión y publicación.
- `verificar-brazalete.mjs` recorrió las cuatro acciones por Tab/Enter, comprobó foco visible, paridad 1280 × 900 y que el ejemplo no llamara al API. La salida está reducida a resultados y conteos; no conserva IDs de las operaciones.
- E12/E22, CHK090, restauración y aislamiento se enlazan desde sus paquetes actuales en vez de duplicar sus datos. El control T143 y el escaneo público quedaron aprobados, aunque T143 esperaba que se resolviera T142.

## Fallos corregidos durante la ejecución

1. `npm ci --offline` informó `ENOTCACHED` para TypeScript 5.9.3. Se repitió `npm ci --no-audit --no-fund` con el lockfile dentro del workspace y se instalaron dos paquetes.
2. La primera compilación del E2E agotó la cuota de `/tmp` antes de ejecutar. Se eliminó solo el target parcial de ese clon y se repitió con `CARGO_TARGET_DIR` del workspace y `TMPDIR` creado allí. La fuente del clon permaneció limpia.
3. Un primer intento indicó `ENOENT` porque el directorio puesto en `TMPDIR` todavía no existía. Se creó y el E2E pasó 1/1 en 7,80 s.
4. El primer intento de teclado arrancó `dev-ejemplo.mjs` sin generar antes `dist/ejemplos/valoracion.html`. Se ejecutó `npm run build:ejemplo` según quickstart y luego servidor/guion; pasó 4/4.

Las causas, expectativas y condiciones de reanudación están estructuradas en [resultados.json](../../../../specs/002-optimizacion-recursos/evidencias/I8/20261222-T142-candidato-7774fc8/resultados.json). Las capturas y salidas saneadas están en `pruebas/`.

## Límites

No se inició Compose ni Qwen real. Las 11 pruebas Rust ignoradas requieren motor real, históricos u otro entorno. Este expediente no certifica SC-15, cinco estudiantes, capacidad ni estabilidad bajo carga; esos resultados siguen en sus hitos de campaña. C permaneció sellado y los originales custodiados no se consultaron.

## Reproducción

```sh
export PATH="$HOME/.nvm/versions/node/v24.18.0/bin:$PATH"
export PLAYWRIGHT_BROWSERS_PATH="$PWD/.cache/m02-playwright"
export SIRCLE_CHROMIUM="$PLAYWRIGHT_BROWSERS_PATH/chromium_headless_shell-1248/chrome-headless-shell-linux64/chrome-headless-shell"
npm --prefix frontend ci --no-audit --no-fund
npm --prefix frontend test
npm --prefix frontend run build
SIRCLE_EVIDENCIA_NAVEGADOR="$PWD/specs/002-optimizacion-recursos/evidencias/I8/20261222-T142-candidato-7774fc8/pruebas/browser" \
  cargo test --offline --locked --manifest-path backend/Cargo.toml --features dobles-m02 \
  --test navegador_m02 navegador_rapida_contextual_y_evaluacion_con_permisos_de_un_solo_uso -- --ignored
```

Para teclado, ejecutar `sh specs/002-optimizacion-recursos/evidencias/I8/20261222-T142-candidato-7774fc8/pruebas/teclado/ejecutar-teclado.sh <directorio-de-capturas>` desde `frontend/`. Su resumen saneado está en `pruebas/teclado/resultados-teclado.json`.
