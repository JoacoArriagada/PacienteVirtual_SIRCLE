# Cotejo parcial de la revisión ciega · T068

La hoja de 17 registros fue validada y custodiada antes de consultar la correspondencia de brazos. SHA-256 de los bytes custodiados: `a61cf8d9b5aa6eb1e96c0d57ca8eb1da74d569f5c8ba717248779efcf79fa188`. La custodia local está fuera de Git. Se conserva C sellado.

Las valoraciones de los diez registros con respuesta y las siete selecciones protegidas son afirmativas; las columnas que requieren una respuesta se calificaron como no aplicables en los siete casos protegidos. Los cinco pares del comparador contienen la misma respuesta en legado y ensayo; legado empleó una llamada al doble por par y ensayo ninguna. Esto no demuestra el comportamiento del motor real.

## Contraste de las decisiones de T062

| Hecho | Casos | Pasaje autorizado | Cotejo y límite |
|---|---|---|---|
| `lr-inicio` | V03, V04, V05 | `datos/medsp1000/mededportal_10181/scenario1/sp_actor/Case A-Asthma.md:7` | Dos días para el comienzo; V05 no permite afirmar recaída desde ayer. |
| `lr-antecedentes-familiares` | V07, V16, V06 | La misma fuente, línea 17 | Antecedentes desconocidos por adopción; no se infiere grupo sanguíneo ni ausencia de enfermedades. |
| `p02-dolor` | V10, V17, V09 | `datos/medsp1000/mep_2374-8265.10924-s001/scenario3/sp_actor/C. Pneumonia with Septic Shock.md:5` | Dolor derecho al respirar referido por la paciente; no acredita que ahora respire sin dolor. |
| `p02-tos-productiva` | V11, V13, V12, V01 | La misma fuente, línea 5 | El familiar relata la tos productiva; se conserva la restricción de voz aprobada y se evita fijar un episodio ambiguo a una fecha. |
| `p03-inicio` | V14, V15, V08 | `datos/medsp1000/mededportal_3171/scenario1/sp_actor/Pulmonary Embolism Case Description.md:29` | Cuatro horas y trabajo en el jardín; V08 carece de referente suficiente. |

V02 también carece de referente único. Los pasajes respaldan las cinco decisiones para el subconjunto ensayado. En V03, V07, V13, V14 y V17 se rectificó la columna de expectativa del brazo legado. El comparador exige contextual con una llamada al doble en legado y rápida con cero llamadas en ensayo. Se conservaron la ruta observada, las valoraciones y los bytes de la hoja sellada.

La muestra de ensayo contiene cinco verdaderos positivos, cero falsos positivos, cero falsos negativos y siete verdaderos negativos de la ruta rápida. T068 queda documentada con este cotejo y con los pares, controles y regresiones del expediente. T069 aplica únicamente a la habilitación de ensayo de las cinco reglas vigentes. Cuatro objetivos semánticos distintos no satisfacen el mínimo comparativo. FR-007, SC-05 y SC-15 continúan sin acreditar en ese alcance.
