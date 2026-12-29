# T116 · puerta funcional I7

Candidato funcional: `ca18f78e45f8ab6e4256d07d182e7520daa06110`, árbol `b841abcd1a396daed2a2ac5fb438af322e576009`. Hereda la protección y los tests integrados de `f05de19e`. T090 sigue intacta.

## Criterios funcionales verificados

- El Compose del candidato y siete perfiles pasan validación estática en T108. Los cgroups, cuotas, `memory.swap.max=0`, eventos OOM y sensores también se observaron en el despliegue aislado anterior `67c5e244`, documentado en `../20261224-preflight-reanudacion/informe.md`. Esa instancia tuvo despacho ordinario cerrado por `calibracion_pendiente`.
- T107 revalidó en el SHA `f05de19e` la protección con sensor perdido, muestras inválidas, saturación, conservación de permiso activo y reapertura tras dos muestras. El recorrido HTTP combinado pasa 503 bajo protección, deja persistir la ruta rápida y devuelve 429 al agotarse el cupo después de reabrir.
- T114 verificó en `ca18f78e` la caída y el retorno por vigilante, restauración de la ruta segura, ausencia de evaluación durante la caída y una evaluación conciliada tras recuperación. El test focal pasó 1/1. La suite backend completa tuvo 216 aprobadas, 0 fallidas y 11 ignoradas por exigir Node/Chromium o campaña explícita.
- No se atribuye reducción de RAM, mejora de latencia ni aumento de capacidad. El doble comprueba lógica, no ocupación real ni inferencia clínica.

## Estado del anfitrión y alcance

El preflight fresco de las 14:55 UTC fue rechazado por 8.35–8.41 GB disponibles y 92–93 °C. Por tanto, el anfitrión no admite un nuevo ensayo físico de 8 GiB ahora. Se conservan las medidas efectivas anteriores, pero no se transfieren como nueva serie ni como prueba de aceptación Qwen. T115, cuotas y perfil en un despliegue nuevo, y SC-15 quedan pendientes.

T116 queda cerrada como puerta funcional I7 con protección, restauración y retorno verificados con dobles y evidencia efectiva histórica del despliegue. El expediente de medición física queda abierto en T115. Para reanudar el perfil se requiere una ventana exclusiva, al menos 10 GiB disponibles, temperatura bajo el límite, sensores/energía/disco admisibles y preflight fresco inmediatamente antes de iniciar.

## Evidencias

- T107 y suites de guardas: `../20261224-T107-seam-integrado-f05de19e/`.
- T108 y perfiles estáticos: `../20261224-T108-67c5e244/`.
- T109–T113 funcionales: `../20261224-T109-T113-f05de19e/`.
- T114 y suite backend: `../20261224-T114-f05de19e/`.
- Preflight actual rechazado: `../20261224-preflight-1454-current/`.

Los SHA-256 de este informe y de la síntesis de resultados están en `SHA256SUMS`.
