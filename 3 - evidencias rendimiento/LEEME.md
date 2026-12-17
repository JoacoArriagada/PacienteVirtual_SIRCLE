# Evidencias de rendimiento Docker

- `criterios.md` y su huella fechada en `bruto/criterios-registrados.txt` preceden al arranque.
- `configuracion/` contiene el Compose aislado, el manifiesto hijo exacto sin pesos y las sobrecapas de recursos y perfil.
- `banco/` contiene el generador de solicitudes, consultas de evaluación, análisis y orquestación. Usa Python estándar, Docker Compose y una sesión con acceso permitido al daemon y al loopback local.
- `bruto/` incluye inventarios, Graphify, logs, lecturas de memoria, SQLite y ensayos. Las carpetas `base-vigente`, `principal` y `recuperacion` corresponden a arranques del banco o recuperaciones parciales. Los CSV se generan a partir del resto de las corridas y de los controles parciales válidos cuando aparecen.
- Una lista de interacciones esperadas y transacciones observadas se conserva en JSONL. El prefijo `PVX` señala marcadores sintéticos deliberados del banco.
- El inventario del modelo se valida por nombre y digest. La copia de manifiesto en las evidencias contiene metadatos y digests, sin blobs. Las bases de laboratorio quedan en volúmenes Docker independientes. No se conservan cookies.
- Regenerar tablas con `python3 banco/resumir.py bruto` y `python3 banco/tablas_informe.py`. Los CSV agregan datos de logs y trazas sólo cuando la asociación es inequívoca.

- La serie `bruto/resistencia-3600` terminó por margen de batería habiendo completado 15 y 30 minutos. `resistencia.json` resume los cortes, y las evidencias de recarga y de temperatura están en las ramas `resistencia-ac-3600`, `resistencia-ac-ef`, `resistencia-ac4` y `resistencia-ac2`.
- `bruto/resistencia-ac2` conserva el intento conectado con 14 turnos confirmados antes de la parada térmica y `resistencia-ac2.json` agrega esa serie parcial. Los scripts de conversaciones se conservaron para retomar los niveles pendientes en condiciones térmicas estables.
- `runner-intervalos.csv` enumera las tareas extraídas del log de Ollama. Las ventanas de capturas de Ollama pueden incluir actividad de arranque o fases previas del mismo contenedor. `turnos.csv` asocia intervalos a una respuesta sólo cuando hay un candidato por tiempo.

- La corrida espaciada posterior completó 15, 30 y 60 minutos. Se conserva en `bruto/resistencia-pausada` y `resistencia-pausada.json`. Incluye la continuación del intento Nannu, 50 turnos de Dan y una fase LR, y una descarga explícita posterior al reposo. La verificación del corte forma parte de su evidencia.
- El control `bruto/dos-activos` conserva dos alumnos durante 900 s con una inferencia activa y la espera medida antes del despacho. Su exportación CSV es `admisiones.csv`.
