# Evaluador · orden durable, plazos y recuperación docente

Referencia anterior `9c22e2dcce596e30a62cff4fd3627af1fef697d8`. M01 `ee733de7a03083c3c1492aba041c21ed16ab37de`. Candidato de backend `94654b4ba219a9d8ce2874e8a16393638a61c05d`. Pruebas locales del 18 de diciembre de 2026 UTC con SQLite temporal y un doble HTTP en localhost. La compilación del frontend también incorporó los dos cambios de entrevista de I4 que estaban en el directorio de trabajo.

- T094–T095. En dos entregas heredadas con la misma fecha, la migración 28→29 conservó el desempate por identificador, asignó secuencias distintas y marcó el origen de llegada como estimado. La copia de origen siguió en versión 28 y la repetición de la migración dejó intactas las dos filas. El reinicio resolvió las esperas sin envío y preservó la barrera con posible ejecución.
- T096–T097. Las pruebas con reloj controlado verificaron esperas de 15 y 30 segundos, paso a intervención después del tercer intento y exclusión de ejecuciones inciertas. Se conservó el aviso original tras la reactivación. El doble sostenido durante 31 s terminó con un borrador y una invocación. La expiración inducida de una toma descartó el resultado y mantuvo una única invocación.
- T101–T102. El estudiante recibió 403 en reactivación. El docente asignado recibió 409 con motor indisponible y pudo consultar la incidencia. No se creó empleo de evaluación, ciclo ni ejecución extra. La transición interna rechazó el ciclo consumido y la barrera pendiente de conciliación.

La migración, las transiciones y los consumidores del nuevo esquema viajaron juntos para mantener un candidato utilizable y una única regla de recuperación. Los controles positivos bajo el planificador de producción, la visibilidad de la evaluación en la campaña M, E12 A/B y el retorno con motor real quedan pendientes de las verificaciones de puerta. La toma larga se ejecutó contra el flujo heredado de regresión. Las pruebas no acreditan capacidad, coste por entrega ni SC-10.

[Resultados y comandos](pruebas/resultados.json) · [Huellas](SHA256SUMS)
