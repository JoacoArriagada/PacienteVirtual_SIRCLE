# Preparación de T005, calibración Qwen y campaña SC-15

Fecha de revisión: 2026-12-24  
Checkout de trabajo: `/tmp/m02-qwen-2903`  
HEAD de este checkout: `2903c13fe2b00e09bac37c3e9711b9ca56cc2597`  
Árbol inicial: limpio  
Alcance: análisis de contratos, protocolo reproducible y evaluación de bloqueos. No se arrancó Compose, no se cargó el modelo y no se ejecutaron solicitudes de inferencia.

## Estado verificable

La lista de tareas conserva T005 y T121–T136 abiertas. T005 depende de T004 y T014. La campaña T121 depende de T120, T014, T005 y T115. T115 depende de T114 y es un hito futuro de contraste físico. T122 depende de T121. T123 depende de T122 y abre primero A/A. T124 depende de T123 y ejecuta A/B en P. T125 evalúa C después de T123/T124. T126 documenta el dictamen ciego o la imposibilidad de C. T127 y los perfiles posteriores continúan después de esa decisión documentada, de acuerdo con la regla de continuidad de `tasks.md`.

T128 figura cerrada para la lectura funcional con autorización, conciliación y cero inferencias. Su fila mantiene pendiente la medición física. T129 requiere una réplica física de T128 además de T127. T135 exige cuatro mejoras y deja SC-15 sin demostrar si faltan pares de C, turnos útiles o métricas determinadas. El déficit de C bloquea su aceptación, SC-05 y SC-15 completo, pero no invalida perfiles independientes P que sí satisfagan sus puertas.

T005 tiene una referencia de protocolo en T014, pero no existe una serie T005 física cerrada en la evidencia versionada localizada. La evidencia T014/T015 declara como pendientes la RAM, CPU, latencia, variabilidad A/A y ventanas físicas. La línea base A0 contractual es `ee733de7a03083c3c1492aba041c21ed16ab37de`.

El expediente de reanudación del 24-12-2026 en el checkout de coordinación registra dos preflights del candidato `67c5e244`. RAM, disco y energía aprobaron. El host rechazó una muestra por temperatura de 68 y 87 °C contra el límite de 65 °C. En esa revisión no se arrancó Compose ni se cargó el modelo. En una ejecución previa del mismo día, con temperaturas menores, el proyecto aislado `sircle-m02-i9-20261224-67c5e244` verificó el digest del modelo y plantilla, y observó cuotas efectivas y cero eventos OOM en las muestras disponibles. Esa instancia quedó con despacho ordinario cerrado por `calibracion_pendiente`. El arranque vacío usado para cargar el modelo no constituye una entrevista ni evaluación. Estas observaciones no demuestran despacho clínico, calibración, latencia de servicio ni SC-15.

Actualización del coordinador para esta reanudación: el preflight más reciente rechazó con 8,35–8,41 GB disponibles y CPU a 92–93 °C. Ambas condiciones están bajo el margen requerido de 10 GiB y sobre el umbral térmico de 65 °C. Este resultado prevalece para cualquier intento inmediato. Por esa razón, el frente permanece en lectura y preparación estática, sin Compose, modelo, build ni ensayos físicos.

## Calibración real

El código `backend/src/app/calibracion.rs` admite dos modos. `ordinario` exige, para entrevista corta, entrevista completa y evaluación, ventanas y márgenes más al menos diez medidas de servicio frío y diez residente por clase/banda, más incertidumbre. La cota máxima más incertidumbre debe quedar estrictamente bajo 40 s para entrevista y 240 s para evaluación. Las huellas de digest, plantilla, entorno, presupuesto y vigencia deben coincidir con el runtime. El backend mantiene el tráfico ordinario cerrado si falta la configuración compatible.

`ensayo` habilita una operación individual asociada a un intento ficticio habilitado y un vector por intento, con ventana acreditada, margen, huella de contenido y plazo menor al límite de su clase. La instalación exige una generación viva y pasa por el planificador y sus guardas. Este checkout no contiene un generador/procedimiento de campaña que obtenga por sí solo las muestras reales, calcule incertidumbre y emita el descriptor ordinario. Las fixtures y tests existentes usan medidas simuladas para probar validación de estructuras. No sirven para abrir despacho real ni para poblar un archivo de calibración de aceptación.

La secuencia autorizada antes del tráfico ordinario es verificar tokenizador/plantilla y cota de entrada, acreditar la ventana real sin generación, después ejecutar vectores ficticios individualmente bajo modo `ensayo` y guardas normales, medir el servicio completo con inicio/fin definidos por el contrato, y reunir las muestras frías y residentes requeridas. Se debe guardar la procedencia de cada muestra, el modelo y digest, plantilla, ventana, clase/banda, estado frío/residente, tokens previstos/efectivos, tiempo total, incertidumbre y resultado. Si la instrumentación no identifica el inicio/fin de servicio o la cota de tokens, no se puede emitir una calibración ordinaria a partir de aproximaciones.

El host de coordinación no se puede usar durante este frente paralelo. Además, la última muestra térmica disponible para el candidato 67c5 fue rechazada. La condición de reanudación es obtener una ventana exclusiva del anfitrión y ejecutar un preflight fresco inmediatamente antes de Compose; ambas muestras deben cumplir RAM disponible de 8 GiB más 2 GiB, energía/red exigida, sensores, presión, disco y temperatura. La campaña debe abortar antes de carga cuando cualquiera de esas guardas falle.

## Protocolo de T005 que queda preparado

T005 debe ejecutarse con árbol original A0 y configuración externa equivalente de 8 GiB, no con instrumentación de A ni con B. Debe conservar la oferta, preguntas, identidad ficticia, calendario y estado por réplica definidos por T014. El protocolo mínimo por serie debe registrar de forma separada:

1. Hash de commit y árbol de A0, archivo de configuración Compose y sus huellas, motor/modelo por digest, cuantización, plantilla, CPU/threads, ventana, caché, régimen térmico/energético, sistema, Docker y estado inicial.
2. Preflight antes de carga, inspect y cgroups efectivos de cada contenedor, `memory.max`, `memory.swap.max`, `memory.events`, PSI, temperatura, alimentación y almacenamiento. Las lecturas estáticas de Compose no cuentan como cuotas efectivas.
3. Eventos desde inicio de Compose a interfaz usable, motor verificado y primera respuesta contextual. Separar red, construcción, disponibilidad de base, petición de carga, carga fría, tiempo de inferencia y primer resultado; distinguir arranque frío y reinicio con volúmenes/caché residente.
4. Ventanas medidas con muestreo y resolución fijados antes de comenzar. Registrar RAM media conjunta y pico muestreado como campos distintos, CPU, latencias de operación y respuesta, llamadas, tokens, confirmaciones, rechazos y resultados incompletos. Atribuir datos solo a respuestas clínicas finalizadas y válidas.
5. Guardar datos brutos, manifiesto, informe, salida de comandos y `SHA256SUMS`; conservar interrupciones y causa. La repetición debe iniciar desde el estado inicial documentado y mantener la misma oferta.

Comandos base de preparación, a adaptar a nombres únicos de proyecto/volúmenes y paths absolutos de la campaña:

```sh
git worktree add --detach <A0-checkout> ee733de7a03083c3c1492aba041c21ed16ab37de
node pruebas/capacidad/preflight-8g.ts <A0-checkout> <proyecto-unico> red 0 1024
docker compose -p <proyecto-unico> -f compose.yaml -f pruebas/capacidad/compose-8g.yaml config --quiet
```

Estos comandos son preparación. La validación T005 requiere luego la ejecución física apta, no el mero éxito de `config --quiet`.

## Puertas SC-15

Antes de iniciar comparaciones, T121 debe fijar A0, A y B con árboles limpios y ejecutor, observación, oferta, corpus, semillas, orden, perfiles, instrumentos y diferencias declaradas. También exige controles reales T087, T088 y T120, equivalencia funcional con A0, sobrecoste de observación T014, guardas y bandas de servicio verificadas. La comparación usa un solo brazo activo y estado/volumen restaurados entre réplicas.

Para cada perfil primario P y, solo cuando sea apto, C, hacen falta cinco pares A/A independientes previos. La banda de ruido por métrica se fija con la mayor diferencia absoluta A/A o la resolución del instrumento. A continuación son seis pares A/B, orden AB, BA, BA, AB, AB, BA, con igual semilla dentro de cada par. SC-15 requiere dirección favorable en los seis pares y mediana superior a la banda de ruido para cada una de cuatro medidas: RAM media conjunta menor, p95 confirmado menor, más turnos útiles en plazo por minuto y menos inferencias por turno útil.

No se puede declarar SC-15 si hay menor oferta, más rechazo, peor calidad, confirmaciones inválidas, una réplica incompleta, una métrica primaria indeterminada o ausencia de corpus comparable. Mantener separados tiempos de doble, prueba real Qwen y mediciones físicas. No combinar percentiles ni tomar solicitudes correlacionadas por réplicas independientes.

## Próximos pasos y condición de reanudación

1. Esperar anfitrión con temperaturas bajo límite contractual y reservar una ventana sin otro agente o brazo activo. Repetir preflight completo para el SHA limpio que se vaya a usar.
2. Completar T005 en A0 solo después de que el preflight pase. Guardar manifiesto y resultados físicos, incluyendo arranque y medida contextual, o dejar fallo con salida del preflight y condición concreta de reintento.
3. En el B integrado, comprobar digest, plantilla, cgroups efectivos, cuota de 8 GiB, swap, régimen y ventana efectiva de ambas clases. No reutilizar el descriptor de calibración de una revisión, host, digest o plantilla distinto.
4. Completar acreditación de tokens/ventanas y ensayos individuales autorizados. Solo tras reunir series reales válidas instalar calibración ordinaria y comprobar que el estado de API permite despacho.
5. Ejecutar T087/T088/T120 reales y revisar los criterios de T121. Después proceder a T122–T136 respetando el orden y publicando explícitamente faltantes de C.

## Resultado de este frente

No se acredita T005, aceptación de Qwen, ninguna muestra de calibración real ni medición SC-15. Se preparó el protocolo y se confirmó que el código contiene una vía de ensayo acotada, mientras que la habilitación ordinaria requiere muestras reales. El bloqueo inmediato es la disponibilidad de una ventana exclusiva con host apto, incluida temperatura bajo el umbral. El segundo bloqueo es la ausencia de una calibración ordinaria vigente para la combinación final de host, revisión, digest, plantilla, presupuesto y régimen. Reanudar con preflight fresco y sin relajar guardas.
