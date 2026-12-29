# Registro del arnés E12 HTTP

- Revisión base: `f394553d396e0313f4672e3870e007c9d37c4e76` (worktree `experimental/arnes`, derivado de `e1a233bd`).
- Entorno de verificación: Node `v22.23.4`, servidor HTTP loopback controlado.
- Comando: `node --experimental-strip-types --test pruebas/capacidad/e12-http.test.ts pruebas/capacidad/visibilidad.test.ts pruebas/capacidad/comparar.test.ts`.
- Resultado: 28 aprobadas, 0 fallidas, código de salida 0.
- Casos de E12: t0 precede al POST; lista y detalle del docente devuelven la primera evaluación íntegra; cotejo de juicios, citas, rúbrica, prioridad hipotesis-2 y traza; ensayo restringido sólo bajo modo explícito; acuse lento omite t+1…5 y consulta en t+6; error de POST incierto no se reenvía; doble reconocido antes de POST; fixture vacío rechazado antes de HTTP.
- Alcance: control de integración de arnés. No ejecuta Qwen, no crea vector/permiso y no acredita cgroups, sensores, independencia del motor ni eficacia física.

SHA-256 de entradas verificadas:

| Archivo | SHA-256 |
|---|---|
| `pruebas/capacidad/comparar.ts` | `ca0454ccce5bbee3e19a6dc3dc03ca8fdb8e9897fbc7111063e289bf93f6e542` |
| `pruebas/capacidad/comparar.test.ts` | `f3550dbd7b1a2e44c7adc18f59604d435ee0f31d69af7e45967578adde981499` |
| `pruebas/capacidad/visibilidad.test.ts` | `3191ab299446abd0dec1be6451e28660915c9467fad027c96e2234658951f402` |
| `pruebas/capacidad/e12-http.test.ts` | `1ef5f4fd079d6087136983f5f7cb5e4fab63a951f9526ca7df267d8ec3ebcb45` |
| `pruebas/capacidad/ejecucion-servicio.md` | `92b2d05a6f1de4fce5ad7f957328ab1e70331bd967ec67991ae4297f91c8c358` |
