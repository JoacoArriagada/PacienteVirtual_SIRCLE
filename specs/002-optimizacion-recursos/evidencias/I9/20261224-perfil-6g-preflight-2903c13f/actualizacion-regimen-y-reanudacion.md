# Actualización del perfil 6 GiB · régimen y reanudación

Fecha: 2026-12-24. Preparación realizada sin ejecutar preflight físico ni comandos Docker, según la coordinación vigente. HEAD de la rama aislada de evidencias antes de esta actualización: `f61e2809f92df0b1f1464c30a99fa923726c9153`. Base de producto revisada: `2903c13fe2b00e09bac37c3e9711b9ca56cc2597`, árbol `97fb2b87b596b449fab12588abe9c89bf00fcbd2`. La coordinación aún no publicó un SHA integrado para los cambios de perfil.

## Corrección recibida y revisada

El perfil `perfiles/6g.env` ahora fija:

```dotenv
SIRCLE_INFERENCIA_MIB=5120
SIRCLE_ALIMENTACION=bateria
SIRCLE_REGIMEN=pausado
```

`compose-6g.yaml` transmite la energía y régimen elegidos al backend y a inferencia. `preflight-6g.ts` requiere que el argumento de energía coincida con la configuración efectiva de ambos servicios y que el régimen sea `pausado`. En la copia aislada corrí:

```sh
node --experimental-strip-types --test pruebas/capacidad/preflight-6g.test.ts
```

Resultado 6 aprobadas, 0 fallidas. Incluye una prueba que acepta `bateria` cuando backend e inferencia declaran el mismo régimen, rechaza intentar clasificar ese Compose como `red`, y rechaza el régimen backend incompatible. No ejecuté `docker compose config`, preflight físico, Compose up, build, `ollama list` ni llamadas HTTP después de la instrucción de no tocar el host. La coordinación informó que la validación estática batería/pausado del Compose da 6144 MiB.

Los SHA-256 de `compose.yaml`, `compose-6g.yaml`, `preflight-6g.ts`, test, perfil, guardas Rust y script de inferencia copiados a este worktree están en `fuentes-actualizacion.sha256`. El SHA Git de esos cambios de producto no está fijado aún. Los resultados 6/6 pertenecen a los contenidos con esas huellas y no a un candidato integrado.

## Identidad de modelo fijada

- Nombre Ollama: `qwen3.5:4b`.
- Digest contractual completo: `d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04`.
- Plantilla GGUF contractual: `a4aee8afcf2e0711942cf848899be66016f8d14a889ff9ede07bca099c28f715`.
- Perfil esperado: Q4_K_M en CPU, cuatro hilos, `num_parallel=1`, un modelo residente, cola interna 4, KV f16, prefijo 256 MiB y `keep_alive=10m`.
- Presupuesto total de servicios: 6144 MiB. El backend lee la identidad calibrada con `presupuesto_mib = cuota de inferencia + 1024 = 6144`.
- Régimen para esta configuración: `bateria:pausado`.

El identificador de entorno debe ser la identidad de host aprobada concatenada con `:bateria:pausado`. La calibración también fija el digest, SHA de plantilla, expiración y hash de evidencia. No hay un archivo de calibración real vigente identificado para esta combinación.

## Calibración que permite reanudar

Primero se acredita el presupuesto de tokens y ventana efectiva sin generar texto. La calibración ordinaria necesita diez o más medidas reales frías y diez o más residentes por clase/banda para entrevista corta, entrevista completa y evaluación. Conserva `frio_ms`, `residente_ms`, `incertidumbre_ms`, ventana efectiva y margen por banda. La peor muestra más incertidumbre tiene que quedar por debajo de 40 s para entrevistas y 240 s para evaluación. Una etiqueta de régimen, muestra simulada o medida de arranque no acredita servicio real.

Secuencia después de recibir ventana exclusiva:

```sh
# Perfil en batería y pausado. Usar nombre de proyecto irrepetible.
node --experimental-strip-types pruebas/capacidad/preflight-6g.ts "$PWD" "$PROYECTO" bateria 0 1024 > "$EVIDENCIA/preflight.json"

# Solo si el resultado está limpio, verificar configuración estática en la misma revisión.
SIRCLE_INFERENCIA_MIB=5120 SIRCLE_ALIMENTACION=bateria SIRCLE_REGIMEN=pausado \
  docker compose -p "$PROYECTO" --env-file perfiles/6g.env \
  -f compose.yaml -f pruebas/capacidad/compose-6g.yaml config --format json \
  > "$EVIDENCIA/compose.json"
```

Después se inicia una pila aislada con sensores host/cgroup requeridos. Se revisan las cuotas efectivas, `memory.max`, `memory.swap.max=0`, `memory.events`, memoria, PSI, temperaturas y energía en todos los cgroups; se verifica que la instancia de inferencia tenga el digest contractual en su volumen aislado y que la marca de preparación indique carga sin generación. No se habilita despacho ordinario todavía.

Para `control.modo=ensayo`, el descriptor privado tiene `digest`, `plantilla_gguf_sha256`, `entorno`, `presupuesto_mib`, `vigente_hasta_ms`, `evidencia_sha256` y un control con `agente`, `intento_id` ficticio, `huella_contenido`, `ventana_efectiva`, `margen` y `plazo_ms`. Cada autorización cubre un agente, un intento y un vector. Se mide cada solicitud real a través del planificador con las guardas vigentes y se registra el contenido por hash, sin exponer prompts o respuestas en la evidencia pública. El ensayo individual no abre tráfico ordinario.

Para abrir modo ordinario, generar descriptor con las tres clases citadas, diez o más muestras reales frías/residentes por clase, incertidumbre, ventanas, márgenes, vencimiento, entorno, digest, plantilla y huella de evidencia. El backend verifica de nuevo la identidad y el descriptor. Ejecutar T087/T088/T120 reales solo después de que el despacho autorizado aparezca vigente para esa generación.

## Bloqueo actual

La pila anterior `sircle-m02-i9-20261224-67c5e244` conserva `127.0.0.1:8080` en uso. La coordinación indicó que no hay ventana exclusiva todavía. No se detiene ni cambia esa pila y no se arranca el proyecto nuevo. Los preflights previos en batería pertenecen a la configuración anterior a esta corrección y no habilitan la versión actual. Repetir preflight físico inmediatamente antes de reservar o cargar el host cuando la coordinación confirme exclusividad. Hasta entonces, este apéndice solo acredita la prueba estructural 6/6.
