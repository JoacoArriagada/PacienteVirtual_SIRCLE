# T093 · recorrido docente aislado en la revisión actual

**Fecha:** 2026-12-24  
**Revisión de producto indicada al navegador:** `ab7e582f3186e4d8ca548102e5922d1f6e7d3b07`  
**Ámbito:** lista y detalle docente, rectificación, publicación condicionada al post, acceso de docente ajeno y reactivación/reenvío por ciclo. El entorno no contiene servicio de inferencia y usa una base ficticia con una evaluación preparada por el doble local.

## Resultado

T093 pasó sobre el árbol actual. El script de Playwright terminó con código 0. La lista y el detalle dieron HTTP 200; la revisión 2 se rectificó a la 3 con motivo y autor asignado; publicar devolvió 201. La estudiante no recibió la devolución mientras el post estaba pendiente y, después de omitirlo, recibió la revisión publicada 3. El docente ajeno recibió 403 para lista, detalle y reactivación. Reenviar la misma reactivación fixture devolvió 200; repetir la clave con otro cuerpo devolvió 409 y dos solicitudes competidoras produjeron 200/409. La API real rechazó con 409 reactivar una entrega ya evaluada.

La parte positiva de reactivación por ciclo dentro de la UI usa el fixture del propio script; no representa una inferencia ni una escritura de reactivación en la base servida. La política de la API para una entrega ya evaluada sí se comprobó en la instancia, con el 409 esperado. El flujo E22 de T091 aporta los controles backend de ciclo bajo reloj/doble. Estos límites quedan declarados para no ampliar la afirmación de T093.

## Aislamiento y preparación

Se instaló Playwright Chromium 156.0.8078.4 (build 1248) en la caché local del usuario y se configuró `SIRCLE_CHROMIUM` explícitamente. Las imágenes se construyeron desde el checkout actual, sin iniciar `inferencia`. Compose declaró solo `backend` y `frontend`, proyecto `sircle-i9-t093-20261224`, red propia `sircle-i9-t093-20261224_default` y volumen nuevo `sircle-i9-t093-20261224-datos`. Solo frontend publicó `127.0.0.1:8080`.

El seed se generó con `rectifica_con_motivo_y_reproduce_desglose_de_v1_despues_de_v2` bajo `dobles-m02`, usando `SIRCLE_T062_DB` para exportar la copia SQLite. Antes de copiarla al volumen, Python SQLite verificó `integrity_check=ok`, `user_version=29`, una entrega, una evaluación y dos revisiones. La operación usó identidades ficticias. No abrió C ni ningún expediente sellado.

Un primer intento de `docker compose build` falló al resolver el contexto porque la ruta del compose estaba un nivel corta (`lstat .../specs/frontend`). Se corrigió de cinco a seis niveles ascendentes; el `config --quiet` y el build de backend/frontend pasaron. Se conserva ese diagnóstico y el reintento en `pruebas/compose-build.log`.

## Comandos reproducibles

```sh
SIRCLE_T062_DB="$PWD/specs/002-optimizacion-recursos/evidencias/I9/20261224-T093/pruebas/seed.sqlite" \
  cargo test --offline --locked --manifest-path backend/Cargo.toml \
  --features dobles-m02 --test agente_evaluador \
  rectifica_con_motivo_y_reproduce_desglose_de_v1_despues_de_v2 -- --exact --nocapture

cargo test --offline --locked --manifest-path backend/Cargo.toml \
  --features dobles-m02 --test visibilidad \
  -- --exact proyecta_solo_registros_de_la_fase_y_el_propietario --nocapture

docker compose -p sircle-i9-t093-20261224 \
  -f specs/002-optimizacion-recursos/evidencias/I9/20261224-T093/pruebas/compose.yaml config --quiet
docker compose -p sircle-i9-t093-20261224 \
  -f specs/002-optimizacion-recursos/evidencias/I9/20261224-T093/pruebas/compose.yaml build backend frontend
docker compose -p sircle-i9-t093-20261224 \
  -f specs/002-optimizacion-recursos/evidencias/I9/20261224-T093/pruebas/compose.yaml up -d

SIRCLE_CHROMIUM=/home/joaquin/.cache/ms-playwright/chromium-1248/chrome-linux64/chrome \
M02_CANDIDATE_SHA=ab7e582f3186e4d8ca548102e5922d1f6e7d3b07 \
  node frontend/scripts/verificar-revision-docente.mjs \
  specs/002-optimizacion-recursos/evidencias/I9/20261224-T093/pruebas/navegador
```

## Evidencia

- `pruebas/navegador/navegador.json`: candidato, respuestas HTTP, motivos, puntajes, controles de acceso, post y reactivación.
- `pruebas/navegador/*.png`: desglose, rectificada, publicación docente, post pendiente, publicación titular y reactivación.
- `pruebas/seed.log`, `backend-visibilidad.log`, `playwright.log`: comandos y resultados.
- `pruebas/compose.yaml`, `compose-build.log`, `compose-up.log`, `compose-runtime.log`, `compose-ps.json`, `image-ids.txt`: configuración, fallo corregido, arranque, servicios e imágenes.
- `pruebas/fuentes.sha256`: fuentes y seed.
- `SHA256SUMS`: integridad de los artefactos del expediente.

Después de guardar la evidencia se retiraron los contenedores y la red del proyecto. Compose conservó el volumen porque se había creado manualmente para copiar el seed; se eliminó explícitamente `sircle-i9-t093-20261224-datos` y se verificó su ausencia. No se tocó ningún volumen histórico. Las imágenes locales de T093 quedan identificadas por sus IDs para poder inspeccionarlas; no se usan como evidencia de rendimiento. El guion no contactó ni despachó Qwen.
