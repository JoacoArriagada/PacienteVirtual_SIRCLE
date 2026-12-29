# T142–T143 · regresión transversal, CHK090 y paquete público

Fecha: 2026-12-24. SHA de producto `b87a49e278c0a10577399dcbfc98f487ed6cc5f2`; árbol `bba53bc9fa67215d083e2ce855b8afa8a4345fef`. Se ejecutó en el worktree limpio de producto, con datos temporales, dobles locales y sin Compose/Qwen. T141 ya estaba cerrada; T116/T128 tenían revalidaciones separadas en este SHA.

## T142 · resultado

- E22: `recuperacion_e22`, 23 aprobadas, 0 fallidas.
- Entregas, reenvíos, restauración y autorización: 17 aprobadas, 0 fallidas (autorización 5, entregas 2, restauración 5, turnos/reenvío 5).
- Frontend con Node `v24.18.0`: 9 aprobadas, 0 fallidas, 16 omitidas por depender del navegador cuando `SIRCLE_CHROMIUM` no está configurado en la suite genérica. El build de ejemplo y el build integrado terminaron con código 0.
- Recorrido integrado con Chromium 156: test ignorado explícito ejecutado con `SIRCLE_CHROMIUM`, salida 0 y 1/1. El harness usa dos bases ficticias independientes para los guiones de entrevista/chat, doble local, permisos de un solo uso, entrega y evaluación. Se generaron cuatro capturas del recorrido y un JSON de guion en un directorio privado fuera del repositorio.
- Accesibilidad por teclado: salida 0, cuatro acciones seleccionadas con foco visible de 3 px, 1280×900, escala 1, una entrada de historial y cero solicitudes API. Se generaron cuatro capturas; el JSON saneado está en esta carpeta.
- Los comandos, versiones, salidas resumidas, códigos de salida y huellas están en los archivos de esta carpeta. Los JSON y logs de navegador con identificadores/texto de fixture quedan fuera del repositorio; `browser-private-dir-ref.txt` apunta al directorio temporal y `private-artifacts.sha256` conserva sus hashes.

Durante la preparación, el primer frontend test/build no encontró `frontend/node_modules/typescript`; se instaló con `npm ci` usando el lockfile y ambos controles se repitieron con salida 0. La primera invocación del helper de teclado usó una ruta relativa desde la raíz equivocada y terminó antes de ejecutar el navegador; se repitió desde `frontend` con la ruta absoluta del helper y pasó. Ninguno de esos fallos de preparación modificó el producto.

## T143 · resultado

- CHK090 en `observabilidad`: salida 0, 1/1, ocho testigos sintéticos, sin filtración no autorizada.
- Escaneo del `frontend/dist` generado desde este candidato: 96 archivos, ocho testigos comprobados, `witnessMatches=[]`, cero extensiones de datos prohibidas.
- El artefacto público incluye solo CSS/HTML/JS/JSON/SVG/WebP. Los resultados saneados están en `public-scan.json`.

## Alcance y reanudación

T142 y T143 pasan como controles funcionales con doble sobre `b87a49e2`. No acreditan aceptación Qwen, cuota bajo carga clínica, T005/T115 completos, campaña A/A–A/B ni SC-15. Repetir los controles afectados si cambian el producto, el navegador/harness o las fuentes de autorización, recuperación o publicación. Las capturas sin sanear y el JSON del recorrido se conservan fuera de Git; las huellas relativas se encuentran en `capturas-privadas.sha256`.

