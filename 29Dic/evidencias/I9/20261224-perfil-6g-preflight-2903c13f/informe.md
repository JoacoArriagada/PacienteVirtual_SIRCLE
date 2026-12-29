# Perfil 6 GiB · preflight fresco y revisión de guardas

Fecha: 2026-12-24 16:29 UTC  
Base Git: `2903c13fe2b00e09bac37c3e9711b9ca56cc2597`, árbol `97fb2b87b596b449fab12588abe9c89bf00fcbd2`  
Worktree: `/home/joaquin/Descargas/2026-2/Practicas/PacienteVirtual_M02_recursos_20261224`  
Este ensayo aislado contiene las actualizaciones de perfil 6 GiB copiadas para inspección. Los SHA-256 de esos archivos están en `fuentes.sha256`. El commit de evidencia no representa una revisión integrada del producto.

## Perfil auditado

`perfiles/6g.env` fija `SIRCLE_INFERENCIA_MIB=5120`. `pruebas/capacidad/compose-6g.yaml` asigna frontend 256 MiB, sqlite-init 256 MiB, backend 512 MiB e inferencia 5120 MiB. La suma es 6144 MiB (6 GiB). Cada `memswap_limit` coincide con el límite de memoria, de modo que no reserva swap de contenedor. La prueba del perfil también comprueba nombre de proyecto, red y volúmenes dedicados.

`preflight-6g.ts` calcula 6144 MiB de servicios y añade 2048 MiB para el anfitrión. Rechaza cada muestra por debajo de 8192 MiB. `inferencia/preparar.sh` calcula cuota de inferencia + 1024 MiB para los otros servicios + 2048 MiB de margen. El backend acepta la cuota mínima de inferencia de 5120 MiB y su guarda usa cuota del motor + 3072 MiB. Los umbrales coinciden para el perfil de 6 GiB. Las cinco pruebas de `preflight-6g.test.ts` pasaron.

La salida resuelta de Compose reporta 6,144 MiB, las cuatro cuotas y límites de swap iguales, y volúmenes/red prefijados por el proyecto de auditoría. Esta es una comprobación estática. No demuestra `memory.max`, `memory.swap.max`, `memory.events` ni la carga efectiva de una instancia nueva.

## Preflight fresco

Se tomaron muestras con el perfil 6 GiB en modo de alimentación de red y batería. El Docker local reportó 16,420,806,656 bytes, cgroups v2, cuotas y swap disponibles, versión 29.10.2. El almacenamiento medido entre el checkout y `DockerRootDir` estuvo sobre 361 GB libres. En ambas corridas PSI full avg10 fue 0, temperaturas de CPU 43–45 °C y capacidad de batería 100 %.

En modo red, las muestras disponibles fueron 8,818,376,704 y 8,802,889,728 bytes, superiores al umbral de 8,589,934,592 bytes. El resultado se rechazó solo por `perdida_de_red`, pues el sensor indicó `red=false`.

En modo batería, las muestras fueron 8,808,026,112 y 8,808,919,040 bytes, también sobre el umbral. La carga de batería fue 100 %, por lo que el preflight terminó con `causas=[]` y `preparacion=previa_apta`. La política documentada permite batería con carga superior al 15 %. Esa salida solo autoriza la preparación preliminar. Informa expresamente `instancia_verificada=false` y `despacho_autorizado=false`.

## Discrepancia del régimen y condición de ejecución

El perfil 6 GiB no configura ni transmite `SIRCLE_ALIMENTACION=bateria`. `backend::estado::requiere_red()` considera obligatoria la red salvo cuando esa variable dice `bateria`. `inferencia/preparar.sh` también presupone red si la variable falta. Por lo tanto, el preflight en batería pasa, pero el perfil todavía no es ejecutable de forma coherente bajo ese régimen. Requiere una configuración explícita de régimen de batería, huella del entorno y repetición de los controles antes de abrir la IA. Si se quiere operar en red, se necesita una fuente Mains activa y un preflight de red nuevo que pase.

Además, la pila anterior `sircle-m02-i9-20261224-67c5e244` continuaba activa con frontend, backend e inferencia. Se dejó intacta. El modelo visible en esa pila no prueba que los volúmenes aislados del perfil nuevo tengan los pesos ni acredita un digest/configuración efectiva para esta combinación. El candidato no tiene calibración ordinaria vigente demostrada para host, régimen, cuota, digest y plantilla. No se arrancó Compose, no se cargó o descargó el modelo y no se ejecutó inferencia. El puerto local publicado por la pila previa impide una demostración normal concurrente en el mismo anfitrión.

## Resultado por puerta

- **T005** sigue abierta. No se midió A0.
- **T115** sigue abierta. Se verificó el reparto estático del perfil, pero no sus cuotas efectivas ni el contraste físico del observador.
- **Qwen real** sigue pendiente. Falta resolver el régimen del host, obtener o verificar pesos en el volumen del candidato, comprobar digest y configuración efectiva y acreditar una calibración ordinaria vigente.
- **SC-15** no se midió. No se atribuye ahorro ni capacidad.

Para reanudar, preparar un perfil de batería que configure `SIRCLE_ALIMENTACION=bateria` y una huella propia, o esperar conexión de red. Confirmar que no hay otro ensayo usando el host, pasar un preflight inmediato, iniciar un proyecto Compose nuevo y verificar cuotas/cgroups efectivos. Verificar modelo y plantilla contractual, acreditar presupuesto y muestras reales, y mantener el despacho cerrado hasta registrar calibración compatible. Luego ejecutar solo los ensayos autorizados por el contrato.

## Evidencia

- `preflight-red.json` y `preflight-red.exit` conservan el rechazo por falta de red.
- `preflight-bateria.json` y `preflight-bateria.exit` conservan la previa apta en batería.
- `compose-config.json` y `compose-config.exit` conservan la configuración resuelta.
- `preflight-tests.log` y `preflight-tests.exit` conservan cinco pruebas aprobadas.
- `pila-existente.txt` identifica los servicios activos observados.
- `fuentes.sha256` fija los archivos de perfil, guardas y Compose revisados.
- `SHA256SUMS` fija los artefactos de este informe.
