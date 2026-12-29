# Informe de preparación M02 para Qwen real y demostración de optimización

**Fecha de comprobación:** 2026-12-24 (UTC en las muestras del preflight)  
**Revisión del repositorio:** `ab7e582f3186e4d8ca548102e5922d1f6e7d3b07`  
**Alcance:** dependencias inmediatas posteriores a T090, aptitud actual del anfitrión, configuración de 8 GiB, guardas de ejecución, estado de modelo/calibración y déficit del catálogo.  
**Expediente anterior conservado:** `evidencias/I6/20261223-T090-cierre/`.

## Resultado ejecutivo

El anfitrión pasa el preflight de recursos del perfil de 8 GiB en esta comprobación: las dos lecturas dieron 12.323.078.144 y 12.334.129.152 bytes disponibles (aprox. 11,47 y 11,48 GiB), por encima de los 10 GiB requeridos al sumar el margen de 2 GiB. Docker local informa Fedora Linux, cgroup v2, límites de memoria e intercambio disponibles y 16.420.806.656 bytes de RAM. El espacio libre medido entre el checkout y Docker fue 371.741.503.488 bytes. El sensor de temperatura entregó 44 °C y 34 °C, PSI full de 10 s fue 0, alimentación de red activa y batería al 39 %. El resultado reproducible fue `previa_apta`, sin causas de rechazo.

Esto habilita la siguiente preparación, pero no el despacho de inferencias. El preflight declara expresamente `instancia_verificada=false` y `despacho_autorizado=false`. Compose valida estáticamente el perfil y sus cuotas declaradas, pero no se inició el servicio, por lo que aún no se verificaron las cuotas ni los sensores efectivos de cada contenedor. El volumen local de pesos no contiene archivos; no hay un inventario vivo de Ollama que autentique `qwen3.5:4b`. Tampoco existe un expediente local de calibración. Por tanto, no se ejecutaron entrevista ni evaluación con Qwen real: se preservó la guarda que exige identidad, generación y calibración coincidentes.

La suite dirigida ejecutada en la revisión actual pasó en recuperación E22 (23/23), evaluador (18 aprobadas, 2 ignoradas por requerir Qwen real), versión de rúbrica (1/1) y visibilidad backend (1/1). T091 y T092 quedaron marcadas. T093 sigue abierta porque falta repetir el recorrido de navegador de rectificación, publicación y reactivación sobre esta revisión; no hay Chromium configurado en el anfitrión. El código de `verificar-revision-docente.mjs` pasó el control sintáctico, que no sustituye al navegador.

## Gobierno, revisión y estado de trabajo

Se revisaron la Constitución M02, `spec.md`, `plan.md`, `tasks.md`, `quickstart.md`, `contracts/recursos.md`, `contracts/validacion.md`, `contracts/clinica.md`, `contracts/planificacion.md` e `ipc.md`, además de `research.md` y `data-model.md`. Los dos checklists de la feature tienen todos sus ítems marcados: `requirements.md` 16/16 y `calidad-tecnica.md` 106/106. No existe `.specify/extensions.yml`, por lo que no hay hooks de implementación que ejecutar.

`python3 tools/flujo_m02.py estado` identificó 146 tareas totales, 129 funcionales y 17 opcionales; antes de este trabajo había 95 funcionales marcadas y T091, T092 y T093 eran elegibles después de T090. T090 permanece cerrada y su expediente no fue alterado. Se marcaron T091 y T092 a partir de la repetición reproducible enlazada en este expediente. T093 queda pendiente. T094 depende de T091–T093 y T078; mientras T093 no cierre, la migración y el bloque posterior T094–T104 no se pueden cerrar conforme al grafo.

El árbol de trabajo ya tenía cambios ajenos a esta ejecución, incluidos `backend/tests/t114_retorno.rs`, `tools/flujo_m02.py`, `tools/test_flujo_m02.py`, documentación, matriz y numerosos expedientes sin seguimiento. No se limpiaron ni sobrescribieron. El único cambio adicional en tareas fue marcar T091/T092 y añadir sus referencias a la evidencia actual. Los ensayos utilizaron SQLite temporal, dobles cuando correspondía y no abrieron C ni modificaron fuentes clínicas selladas.

## Preflight actual del anfitrión

Comando de quickstart, con parámetros concretos de esta ejecución:

```sh
node pruebas/capacidad/preflight-8g.ts "$PWD" sircle-m02-i9-preflight red 0 1024 \
  > specs/002-optimizacion-recursos/evidencias/I9/20261224-preflight-host/preflight.json
```

El valor adicional de RAM fue 0 MiB porque el consumo de escritorio y procesos ajenos ya estaba reflejado en las muestras. Se pidió un mínimo de 1.024 MiB de disco, muy inferior al espacio observado. Resultado: código 0, `causas=[]`, `problemaDocker=null` y `problemaDisco=null`.

| Control | Resultado actual | Alcance comprobado |
|---|---|---|
| Memoria del host | 16.420.806.656 B total; 12.323.078.144 B y 12.334.129.152 B disponibles | Las dos muestras pasan 8 GiB + 2 GiB de margen. No certifican presión durante inferencia. |
| RAM de Docker | 16.420.806.656 B | Motor local Linux. |
| Docker / Compose | Docker 29.10.2, Compose 5.8.1, Fedora Linux 45 | Daemon local accesible. |
| Cgroups | v2; daemon declara `MemoryLimit=true`, `SwapLimit=true` | Capacidad del daemon; no se desplegó perfil para observar `memory.max`, `memory.swap.max` y eventos efectivos. |
| Disco | 371.741.503.488 B libres en la ruta compartida checkout/Docker | Supera el mínimo declarado; no hubo descarga de pesos. |
| Temperatura, PSI y alimentación | 44 °C y 34 °C; PSI full10=0; red=true; batería=39 % | Dos muestras con 1,008 s entre ellas. Es estado puntual, no serie de carga. |
| Perfil 8 GiB | 256 MiB frontend + 256 MiB sqlite-init + 512 MiB backend + 7.168 MiB inferencia | La suma declarada es 8.192 MiB; sin intercambio por encima de cuota en el YAML de perfil. Falta inspección de cgroups vivos. |
| Aislamiento Compose | `docker compose ... config --quiet` finalizó con código 0 | Validación estática de `compose.yaml` y `pruebas/capacidad/compose-8g.yaml`. |

Comprobaciones complementarias: `docker info --format ...` devolvió `OSType=linux`, `CgroupVersion=2`, driver `systemd`, `MemoryLimit=true` y `SwapLimit=true`; `df -h . /var/lib/docker` mostró 347 GiB libres en la partición anfitriona; el script de preflight midió 371,7 GB disponibles usando su intersección de rutas. El estado previo de 9,82 GiB queda sustituido como dato histórico, no como medida actual.

## Modelo, Compose, guardas y calibración

La identidad contractual es `qwen3.5:4b`, digest esperado `d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04`. El perfil estático establece CPU sin aceleradores, `OLLAMA_NO_CLOUD=1`, un modelo y una secuencia paralela, cola máxima 4, caché KV f16, residencia 10 min y caché de prefijos de 256. La configuración fue cotejada en `compose.yaml`, `compose-8g.yaml` e `ipc.md`; `docker compose config --quiet` pasó.

La inspección de solo lectura del volumen `sircle_sircle-pesos` no encontró archivos de modelo. El contenedor histórico `sircle-inferencia-1` aparece detenido desde hace cinco días; no se inició ni reutilizó. En consecuencia no hay `/api/tags`, `/api/version`, digest GGUF, cuantización, ventana efectiva, CPU real de inferencia ni salida de generación observables en esta revisión. El digest contractual no equivale a identidad verificada de un modelo descargado.

El quickstart exige calibración por modelo, plantilla, entorno, energía, régimen y presupuesto. No se encontró archivo local de calibración con `digest`, huella de plantilla, vencimiento, hashes de evidencia y control. El servicio debe comprobar además guardas actuales, inventario real y generación; un fixture simulado no concede autorización ordinaria. No se fabricó una calibración ni se usó un doble para afirmar que Qwen real está listo. La condición precisa para reanudar la validación contextual y evaluadora es disponer del modelo con digest verificado en la instancia del perfil desplegado, obtener cgroups y sensores efectivos frescos, generar una calibración vigente para este host/perfil/régimen con los controles de ambas clases y verificar que el backend habilita despacho. Después se ejecutan los casos ignorados, no antes.

El anfitrión cumple el umbral de RAM de preparación actual, así que la causa no es la antigua lectura de memoria. El bloqueo que persiste es de instancia y evidencia: modelo no presente, configuración física aún no observada y calibración ausente. A esto se suma que el anfitrión está enchufado pero reporta 39 % de batería; este estado fue aceptado por el preflight en modo `red`, aunque el régimen debe mantenerse controlado durante una futura campaña.

## T091–T093 y verificación ejecutada

Comando repetido y guardado en `pruebas-focales.log`:

```sh
cargo test --offline --locked --manifest-path backend/Cargo.toml \
  --features dobles-m02 --test recuperacion_e22 --test agente_evaluador \
  --test version_rubrica --test visibilidad -- --quiet
```

Resultados por binario, en el orden emitido por Cargo:

- `agente_evaluador`: 18 aprobadas, 0 fallidas y 2 ignoradas. Las dos pruebas están anotadas expresamente para requerir Ollama/Qwen real; este resultado no las satisface.
- `recuperacion_e22`: 23 aprobadas, 0 fallidas, 0 ignoradas. Incluye orden, toma, reintentos, reinicio y resultado tardío con dobles/reloj del test.
- `version_rubrica`: 1 aprobada.
- `visibilidad`: 1 aprobada para la proyección de fase y propietario.

`node --check frontend/scripts/verificar-revision-docente.mjs` pasó. No se pudo ejecutar el navegador porque `SIRCLE_CHROMIUM` no está definido y no se encontró Chromium/Chrome en las rutas locales consultadas. El guion necesita frontend integrado en `127.0.0.1:8080`, base sembrada para revisión/publicación, navegador y destino de capturas. La evidencia histórica de navegador en `I6` se conserva como antecedente y no se atribuye a esta revisión.

T091 queda cerrada por repetición del conjunto de recuperación y las evidencias de bordes/reversión ya ligadas en tasks.md. T092 queda cerrada para su alcance funcional con dobles: los oráculos de E12, crédito/citas, traza, rúbrica y exclusiones están cubiertos; Qwen real permanece fuera del cierre, tal como separa su descripción y el contrato. T093 permanece abierta hasta repetir en esta revisión lista, detalle, rectificación motivada, publicación tras post pendiente, acceso ajeno y ciclo en navegador; requisito de reanudación: disponer de Chromium, configurar `SIRCLE_CHROMIUM` y levantar una aplicación/base aisladas para el guion, sin tocar los volúmenes históricos.

## Déficit de catálogo y reserva C

El catálogo activo de ensayo tiene versión `entrevista-m02-ensayo-v1`, ámbito `ensayo` y cinco reglas. El expediente de T060–T064 registra 61 candidatos iniciales ligados a pasajes y 43 objetivos preliminares; solo cinco reglas respaldadas se importaron y representan cuatro objetivos comparables al unificar el inicio de disnea entre LR y Dan. Otros 56 candidatos se dejaron inactivos por necesidad de validar sentido, alcance, voz y exclusiones. La aceptación de C exige al menos 50 intenciones comunes y el rango planificado es 50–100; por tanto faltan como mínimo 46 objetivos adicionales respecto de los cuatro comparables actualmente activados.

Las cinco reglas actuales cubren inicio de disnea en LR y Dan (un objetivo común), antecedentes familiares desconocidos de LR, dolor pleurítico de Nannu y tos productiva atribuida al acompañante. Sus revisiones preservan voz, tiempo y hechos reservados; la consulta del ECG de Dan se mantiene excluida del atajo. Las variantes lingüísticas no cuentan como objetivos nuevos, tampoco las voces duplicadas ni hechos ausentes. Los candidatos restantes requieren cotejar pasaje y huella de fuente, versión, fase, hablante autorizado, semántica, negación/tiempo, relevancia y exclusiones, además de revisión clínica independiente. No basta copiar los 56 al catálogo.

La reserva C continúa sellada. El contrato de validación requiere familias inéditas, corpus común, separación de familias, comparación ciega, controles A/A antes de A/B y ausencia de filtración en el ajuste. No se abrió C, no se incorporaron sus resultados ni se inventaron pares. Las cinco reglas de ensayo no certifican SC-05 ni SC-15. Para reanudar: ampliar candidatos con respaldo clínico y revisión, alcanzar 50 objetivos comunes válidos, preservar versiones y reglas reversibles, sellar las familias inéditas, validar de nuevo T060–T069 y preparar la campaña de T121 en el orden prescrito.

## Estado de afirmaciones de rendimiento

No se ejecutó una entrevista ni una evaluación con Qwen y no se corrió una campaña A/A o A/B. No se atribuye mejora de RAM, CPU, latencia, inferencias evitadas ni capacidad. T090 aporta una serie funcional de 75/75 sobre doble y conserva su alcance y limitaciones en el expediente de cierre. El preflight presente no es una comparación de rendimiento. Para atribuir mejoras de SC-15 hacen falta las revisiones y brazos equivalentes, régimen, oferta, repetición y medidas indicadas en `contracts/validacion.md`, incluidos coste del observador, dispersión y respuestas completas.

## Secuencia concreta para reanudar

1. Instalar/configurar Chromium y completar el guion T093 en una base nueva y proyecto Compose aislado; conservar captura, respuestas, huellas y limpieza de recursos.
2. Con T093 validada, volver a ejecutar `python3 tools/flujo_m02.py estado`; T094 podrá ejecutarse al estar cerrados también T078 y T091–T093.
3. Seguir T094–T104 en secuencia, recalculando elegibilidad tras cada cierre; separar sus pruebas con dobles de cualquier resultado real.
4. Para Qwen real, comprobar modelo/tag y digest, desplegar con nombre de proyecto nuevo, verificar cuotas/cgroups y muestras efectivas, obtener calibración vigente y ejecutar las dos pruebas ignoradas primero. Una prueba con `dobles-m02` no satisface esta condición.
5. Para la demostración comparativa, resolver host y calibración en T121–T122 y el perfil M/C conforme a las puertas opcionales. No anunciar ahorro ni cupo hasta que los datos satisfagan SC-15.

## Artefactos de este expediente

- `preflight.json`: medidas actuales y resultado de guardas previas.
- `pruebas-focales.log`: repetición de T091–T093 backend y estado de dos pruebas Qwen ignoradas.
- `sintaxis-navegador.log`: comprobación sintáctica del guion UI.
- `SHA256SUMS`: integridad de los archivos de este expediente.
