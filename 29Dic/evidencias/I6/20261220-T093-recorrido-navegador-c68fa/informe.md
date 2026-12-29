# I6 · T093 recorrido docente repetido en Compose

## Candidato y ejecución

La revisión funcional probada es `c68fa1768dcefddbd309e5c18034e1e06c346670` (`feature/prototipo`). El guion ampliado `frontend/scripts/verificar-revision-docente.mjs` tiene SHA-256 `1b8a037b1dae8823d1b436117a692413266806daf7236ab1324fbeb179952cc4`; el Compose r5 se ejecutó con ese guion, Node/Playwright local y Chromium, frontend publicado solo en `127.0.0.1:8080`, backend interno `backend:8081`, sin servicio de inferencia y con una base aislada generada por el control de rectificación V1→V3.

El Compose r5 terminó con Playwright **exit 0**, ambos servicios sanos, apagado limpio y sin contenedores remanentes. El seed de evaluación tiene SHA-256 `c6c666dff79401fb8c52d5a4aba4ce64a0aeb50d018c28ee5d11bfe561e5060b`; la comprobación local de SQLite dio `integrity_check=ok` y `foreign_key_check` vacío. El nombre histórico `seed-T062.sqlite` describe su origen de fixture y **no atribuye este control a la tarea T062**: lo creó el test de rectificación `rectifica_con_motivo_y_reproduce_desglose_de_v1_despues_de_v2`, 1/1 con doble. La base SQLite generada quedó excluida del repositorio según las reglas de `tasks.md`; el manifiesto y el log de seed conservan su huella y el comando para regenerarla. Los logs restantes, JSON, capturas y script de reproducción están en este expediente y enumerados en [SHA256SUMS](../../../../specs/002-optimizacion-recursos/evidencias/I6/20261220-T093-recorrido-navegador-c68fa/SHA256SUMS).

## Oráculos observados

- Docente asignado: lista y detalle HTTP 200; valoración inicial revisión 2 y rúbrica 1; rectificación motivada crea revisión 3, conserva el motivo y cambia el puntaje mostrado de 35 a 30; publicación devuelve revisión 3.
- Estudiante titular: con el post pendiente, `/devolucion` devuelve `post_pendiente` y la pantalla no muestra la devolución. Al omitir el post, el estado pasa a `publicada`, revisión 3 y puntaje 30.
- Docente ajeno: lista y detalle protegidos con 403. La reactivación real de una entrega ya evaluada responde 409; en un recorrido separado de backend con doble, el control E22 de reactivación/replay/competencia pasó dentro del recheck 27/27.
- La UI de reactivación positiva usa fixtures Playwright porque este Compose no levanta el coordinador con doble ni un motor operativo. El fixture verifica ciclo 0→1, replay idéntico 200, cuerpo divergente 409 y competencia de dos claves 200/409. Esto acredita el contrato de UI; el resultado positivo real del backend se acredita por el control E22 dirigido, no por el fixture.

El runner T093 guarda JSON y cinco capturas; la línea de Playwright resume lista/detalle, rectificación, publicación, post y fixture de reactivación. Las respuestas HTTP completas están en `pruebas/navegador-compose-r5/navegador.json`.

## Controles relacionados y alcance

En la misma revisión se ejecutó el recheck dirigido **27/27** (12 controles de recuperación y 15 de evaluación) y el rerun exacto del test de navegador T088 **1/1**. Después de ese bloque, una invocación adicional del test de rectificación falló porque el path relativo de la DB no existía dentro del contenedor; queda visible al final del log dirigido y no se cuenta como PASS. Se corrigió la preparación mediante un seed aislado y el mismo test de rectificación pasó **1/1**; Compose r5 volvió a comprobar rectificación, publicación y post de punta a punta. El test usó el doble HTTP en red sin salida: no cargó Qwen real, aunque el log conserve la etiqueta configurada del motor. Los logs y comandos aislados están enlazados en `pruebas/compose/`. En I6 se mantienen aparte los controles T094–T103 con dobles y reloj controlado; no se mezclan con la corrida T093 ni con la serie M.

No se usó Qwen ni se habilitó inferencia real. T093 sigue sin marcar porque depende de T090: falta fijar y ejecutar la oferta M con el observador de I1. El recorrido de este expediente queda listo para repetirse sobre la oferta congelada. El código probado y el guion de verificación están identificados en el manifiesto; la aceptación de T093 requiere resolver T090 y volver a comprobar su dependencia en el candidato integrado.
