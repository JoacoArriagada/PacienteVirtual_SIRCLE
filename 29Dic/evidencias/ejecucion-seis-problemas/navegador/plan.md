# Regresión Chromium M02 · preparación

Estado: preparada; no se ha ejecutado ni compilado nada. Esperando autorización del orquestador para build + suite.

## Sujeto y entorno

- Checkout aislado: `/home/joaquin/sircle-exp-integrado`
- Commit: `d450bed843311839924e55248602d66b7c38fce2`
- Árbol Git: `f6a47755b480ac174639953a0bce02c4b05806cc`
- Chromium indicado: `/home/joaquin/.cache/ms-playwright/chromium-1248/chrome-linux64/chrome`
- Node para activar: `/home/joaquin/.nvm/versions/node/v24.18.0/bin`
- Target reutilizable, si cargo lo admite: `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_M02_6g_5632_20261224/backend/target`
- Datos: sólo las bases de fixture que crea `navegador_m02`; doble `dobles-m02`, `SIRCLE_MODO_IA=doble`; sin Docker ni pila previa.
- Evidencia externa a Git: este directorio. Mantener privados los artefactos del navegador; no publicar cookies, JSON de fixtures ni capturas sin sanear.

## Invocación autorizada pendiente

Desde la raíz del checkout, tras la señal del orquestador:

```sh
export PATH=/home/joaquin/.nvm/versions/node/v24.18.0/bin:$PATH
export SIRCLE_CHROMIUM=/home/joaquin/.cache/ms-playwright/chromium-1248/chrome-linux64/chrome
export CARGO_TARGET_DIR=/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_M02_6g_5632_20261224/backend/target
export SIRCLE_EVIDENCIA_NAVEGADOR=/home/joaquin/sircle-exp-chromium-evidencia/browser-private
npm --prefix frontend run build
cargo test --offline --locked --manifest-path backend/Cargo.toml --features dobles-m02 --test navegador_m02 navegador_rapida_contextual_y_evaluacion_con_permisos_de_un_solo_uso -- --ignored --nocapture
```

El segundo comando sigue el patrón T142/T120 de `quickstart.md` y la evidencia integrada previa. El harness crea bases ficticias independientes. El directorio `browser-private` se conserva fuera del repositorio; para reporte público sólo se registran estado, conteos y huellas saneadas.

CHK090 es un control aparte y no se ejecuta en esta autorización:

```sh
cargo test --offline --locked --manifest-path backend/Cargo.toml --features dobles-m02 --test observabilidad chk090_busca_los_ocho_testigos_en_entrada_salida_traza_y_registros
```

## Referencias locales

- `specs/002-optimizacion-recursos/quickstart.md` (T120)
- `specs/002-optimizacion-recursos/evidencias/I9/20261224-T142-T143-b87a49e2/comandos.txt`
- `specs/002-optimizacion-recursos/evidencias/I9/20261224-T142-T143-b87a49e2/informe.md`
- Informe raíz para enlazar al cerrar: `Ejecución experimental del Módulo 02.md`
