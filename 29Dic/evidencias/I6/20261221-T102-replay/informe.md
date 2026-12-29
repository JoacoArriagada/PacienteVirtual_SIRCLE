# I6 · T102 — recorrido docente y entrega de devolución

## Identificación y procedencia

- Candidato funcional: 2fd35868ec2e1490220b9ce17950930320db37b9.
- La ejecución Playwright válida del mismo candidato quedó registrada en I6/20261221-auditoria-complementaria. Reutilicé esos bytes como evidencia, sin atribuir esa ejecución a esta repetición.
- Verifiqué el SHA256SUMS de origen: todas sus entradas pasaron. La huella actual de frontend/scripts/verificar-revision-docente.mjs coincide con la registrada allí: 1b8a037b1dae8823d1b436117a692413266806daf7236ab1324fbeb179952cc4. Compose, navegador.json y las seis capturas coinciden con el manifiesto de origen y se incluyen aquí sin cambios.
- El Compose fuente declara solo backend y frontend. El proyecto usa red y volumen nombrados propios; el volumen fue m02-i6-auditoria-complementaria-20261221-db. El frontend quedó enlazado a 127.0.0.1:8080. El inventario compose ps registra solo esos dos servicios. No se inició inferencia.
- El seed fue sintético y se produjo con el doble de evaluación a partir de la prueba rectifica_con_motivo_y_reproduce_desglose_de_v1_despues_de_v2. Su copia quedó fuera del repositorio.

## Resultado del recorrido ya ejecutado

El guion Playwright terminó con código 0 en la evidencia fuente, identificado con el SHA candidato completo. Los controles observados fueron:

- Docente asignado: listado y detalle respondieron 200. El detalle mantuvo rúbrica V1; la revisión 2 conservó autor y motivo previos.
- Rectificación: PATCH 201, de revisión 2 a 3, con motivo, autor y cambio de crédito 75 a 50 conservados.
- Publicación docente: POST 201 para revisión 3. Para el titular, mientras el post seguía pendiente, la devolución permaneció bloqueada; al omitir el post, apareció únicamente la revisión publicada 3 y su puntaje.
- Docente ajeno: sesión y actividades sin asignaciones; listado, detalle y reactivación respondieron 403.
- El handler real rechazó con 409 reactivar la entrega ya evaluada.
- La reactivación positiva, replay idempotente, conflicto de misma clave con cuerpo distinto y competencia se probaron en la UI con un fixture de ruta. No se presentan como ejecución del handler. E22 conserva el control positivo del handler real, sus ciclos y replay.

## Repetición ambiental de esta sesión

Intenté regenerar la base sintética con el comando que usa el doble y la misma prueba. Falló antes de abrir el guion Playwright: el entorno restringido negó el bind de loopback a 127.0.0.1 en backend/tests/agente_evaluador.rs:221 (PermissionDenied / Operation not permitted, código 101). La causa es el permiso de socket del sandbox, no una aserción funcional. La condición para repetir esta preparación es habilitar ese bind local.

Además, el ejecutable Chromium requerido por el guion no está disponible en el PATH ni en las ubicaciones locales revisadas; solo se encontró /usr/bin/firefox. No instalé dependencias. Para una ejecución nueva se requiere un Chromium local. Estos límites no invalidan la pasada Chromium ya registrada: la huella del guion, Compose, manifest, JSON y capturas se cotejó con SHA256SUMS de esa misma evidencia.

## Dictamen

El recorrido docente actual queda respaldado como PASA para el candidato 2fd35868ec2e1490220b9ce17950930320db37b9, usando la ejecución Playwright existente y cotejada. La repetición ambiental de esta sesión quedó fallida y separada. La cobertura positiva de reactivación UI es fixture; la cobertura backend real permanece en E22. No se modificaron tasks.md ni matriz.csv.
