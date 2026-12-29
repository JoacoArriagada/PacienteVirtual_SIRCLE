# T138 · revalidación focal en 2903c13f

Fecha de ejecución: 2026-12-24. Entorno: worktree limpio `/tmp/m02-supervision-2903`, fuera de Compose y con bases temporales de cada prueba.

## Revisión

- SHA de producto: `2903c13fe2b00e09bac37c3e9711b9ca56cc2597`
- SHA del árbol Git: `97fb2b87b596b449fab12588abe9c89bf00fcbd2`
- Alcance: controles de rubrica y actividad formal requeridos por T138. Se ejecutaron además dos suites de regresión focal, catalogo_reversion y recuperacion_e22.

## Ejecución

Comando exacto, desde `backend/`:

```sh
cargo test --test rubricas --test actividad_formal --test catalogo_reversion --test recuperacion_e22
```

Resultado observado: código de salida 0. T138 pasó 5/5: `actividad_formal` 2/2 y `rubricas` 3/3. `catalogo_reversion` pasó 1/1. `recuperacion_e22` pasó 9/9. En total, 15 pruebas pasaron y no hubo fallos ni ignoradas.

Los casos de T138 verificaron constancias vinculadas a actividad y docente, rechazo de constancia ajena o desvinculada, y aislamiento de autorización de rúbrica por actividad. La actividad secundaria respondió desde el catálogo sin invocar el modelo ni aprendizaje automático.

## Advertencias y límites

Rust informó dos advertencias existentes en `tests/recuperacion_e22.rs`: import sin uso (`shared::trazas`) y función auxiliar `desde_router` sin uso. No impidieron compilar ni ejecutar la suite. La salida estándar completa no se redirigió a un archivo durante la ejecución. `salida-resumen.txt` es una transcripción resumida de los resultados visibles en la sesión y no se presenta como stdout bruto. Los SHA-256 siguientes permiten verificar este expediente.

Este resultado acredita T138 en el SHA indicado. T139 y T141 no se ejecutaron aquí. Las revalidaciones de T142 y posteriores requieren resolver T139/T141 y revisar las diferencias del candidato; este paquete no las cierra ni acredita Qwen o la campaña SC-15.
