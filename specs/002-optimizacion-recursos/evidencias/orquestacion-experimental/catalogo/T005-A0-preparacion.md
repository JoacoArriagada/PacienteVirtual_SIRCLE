# T005 / A0: preparación previa a ventana física

## Qué se puede hacer antes de T121

T005/A0 puede correr antes de T121 una vez que se fijen la oferta contextual clínica pública, sus tres preguntas/oráculos y el calendario común de observación. Debe quedar como medición preliminar si aún no se han completado equivalencia y controles que T121 exige. No necesita C. La secuencia no debe competir con la ventana E12 vigente.

El checkout A0 de preparación existe en:

```sh
git -C /home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_M02_A0_6g_20261224 rev-parse HEAD
git -C /home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_M02_A0_6g_20261224 status --porcelain
```

Resultado observado: HEAD `ee733de7a03083c3c1492aba041c21ed16ab37de`, árbol limpio.

## Bloqueo actual concreto

La evidencia previa T005 registró la imagen backend que ejecutó como ID `sha256:b31816c28a2c8e53c91e1f222793ba90fee89c89068742aeacd88f86be409a19`. Ese objeto no estaba en el daemon. Las imágenes A0 frontend e inferencia etiquetadas `sircle-m02-i9-t005-a0-6g-20261224-*` siguen presentes, y existe `sircle-rend26-backend:ee733de` (`sha256:2b05e060…`), pero ese tag por sí solo no demuestra igualdad con la imagen backend de la corrida previa. Además, no existe `images/servicio` en este checkout. La dependencia de imagen quedó resuelta con un build nuevo, aislado y fijado: `sircle-t005-a0-backend:ee733de`, ID `sha256:13140f72483952faf3ed00782610394507bc77ce81fab414c31f54042f0e7195`. No se usó ni se considera verificado el tag histórico. No usar `sircle-backend:local`: apunta a otro experimento.

Comprobaciones read-only para la próxima ventana:

```sh
test ! -e images/servicio
docker image inspect sha256:b31816c28a2c8e53c91e1f222793ba90fee89c89068742aeacd88f86be409a19
docker compose ps --format '{{.Project}} {{.Service}} {{.State}}'
```

Las dos primeras condiciones se observaron como ausente/error “No such image” antes del build A0 nuevo; al final del build no había contenedores activos.

## Secuencia preparada; no ejecutar durante prioridad E12

1. Con ventana autorizada por el responsable, reconstruir backend con `--pull=false` desde el checkout limpio exacto; registrar salida, `git rev-parse`, árbol limpio, ID de imagen y hash del binario. Etiquetar con un nombre dedicado, por ejemplo `sircle-t005-a0-backend:ee733de`, y fijar el ID en el overlay experimental A0. No reemplazar tags compartidos.
2. Antes de iniciar, congelar y hashear el calendario de 108 ofertas P, las tres preguntas contextuales, sus oráculos y el orden A/A/A/B que corresponda al protocolo aprobado. La plantilla actual sigue provisional: los controles SQLite/loopback no son oferta clínica ejecutable ni acreditan resultados.
3. Aplicar solo los overlays externos de 6+2 GiB, sensores y observación. Confirmar `docker compose ... config --quiet`, proyecto y volúmenes exclusivos, cuotas efectivas, margen anfitrión, swap/OOM, temperatura, energía, digest del modelo y autorización de dispatch.
4. Lanzar A0 únicamente tras preflight apto. Registrar desde observador externo t0, cada oferta programada/real, acuse, estado, prefijo, proceso/cgroup y resolución. Separar arranque/carga del tiempo de oferta. Preservar crudos privados y publicar solo resúmenes saneados.
5. Parar A0 y reconciliar efectos antes de cualquier brazo posterior. Si el host queda no apto, mantener T005 abierta y conservar motivo/estado de preparación.

Comandos de build y control de identidad ejecutados durante ventana vacía de E12:

```sh
cd /home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_M02_A0_6g_20261224
test "$(git rev-parse HEAD)" = ee733de7a03083c3c1492aba041c21ed16ab37de
test -z "$(git status --porcelain)"
sed 's/RUN cargo build --release --locked --bin sircle/RUN cargo build --release --locked --bin sircle -j 2/' \
  backend/Dockerfile > /ruta/privada/Dockerfile-A0-j2
docker build --pull --no-cache --progress=plain \
  -t sircle-t005-a0-backend:ee733de -f /ruta/privada/Dockerfile-A0-j2 .
docker image inspect sircle-t005-a0-backend:ee733de \
  --format '{{.Id}} {{.Created}} {{json .RepoTags}}'
```

Antes de `compose up`, crear un overlay privado con `services.backend.image` y `services.sqlite-init.image` apuntando al tag dedicado y `pull_policy: never`, y verificar `docker compose ... config --quiet`. Mantener los overrides 6+2/sensores externos fijados por el protocolo; no editar `compose.yaml` A0.

Resultado real: el árbol quedó en `ee733de7a03083c3c1492aba041c21ed16ab37de`, limpio; solo se cambió el comando Cargo de la copia temporal a `-j 2`. El Dockerfile original, la copia temporal y el diff tienen sus SHA en `T005-A0-build-hashes.txt`; identidad final y bases fijadas durante el build están en `T005-A0-build-result.json`. Cargo terminó el perfil release en 2m20s. `docker compose config --quiet` pasó con A0 + overlays 6+2/sensores + overlay privado de imagen, usando `/dev/null` solo como valor de sustitución para las variables requeridas de sensor/calibración durante el render de configuración. No se inició ningún servicio.

## Puerta mínima antes de ofertas P sobre producto

- [ ] Congelar/hash del calendario de 108 ofertas y sus oráculos; el calendario actual es provisional.
- [ ] Completar los 36 controles de coreferencia contextual; el control SQLite solo prueba alcance/proyección, no la ruta de contexto real.
- [ ] En cada intento P real, leer antes del POST el estado exacto sembrado (actor, caso, versión, fase, hablante, ID lógico, pregunta, respuesta y fuente/hash). Usar réplicas nuevas e iguales para A0/A/B.
- [ ] Enviar una pregunta por intento con la configuración privada del conductor y comprobar el oráculo de respuesta: no basta con el fragmento sintético de loopback.
- [ ] Para B, verificar en runtime la referencia/proyección al mismo hecho y rechazar fase/voz incorrectas.
- [ ] Acordar ventana y host apto con e12_ventana; T005 física no se inicia con esta evidencia de preparación.

El control de loopback acredita que el conductor manda tres POST ante seeds sintéticos válidos y bloquea un seed inválido antes de POST. No acredita que el producto HTTP lea esas semillas, resuelva coreferencia, use el oráculo clínico o cumpla rendimiento.

El comando anterior de `tasks.md` ya registra que A0/T005 sigue abierta porque el ensayo existente fue exploratorio (probe `OK`, 10 sondas residentes por condición) y careció de oferta clínica congelada, calendario completo y prefijos. Las lecturas físicas de ese experimento no se reciclan como campaña P.

## Observador y dependencia

El observador debe correr fuera del backend, en paralelo al calendario, con reloj monotónico y correlación por intento/entrega. Debe capturar también fallos, muestras ausentes y rondas sin correlación, y respetar presupuesto/resolución de T014. La base de campaña debe tomar como referencia la plantilla de `evidence-plan.md` (`manifiesto.json`, `pruebas/resultados.json`, `datos/metricas.csv`, `datos/pares.csv`, `graficas/`).

La dependencia concreta inmediata es reconstruir/verificar la imagen backend A0 exacta. Después, antes de ofertas, aún deben congelarse y hashearse la oferta P contextual y el calendario externo completo. T121 aporta equivalencia/observador y remata controles pendientes; sus resultados no se sustituyen por loopback ni SQLite.
