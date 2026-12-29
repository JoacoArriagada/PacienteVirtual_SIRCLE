# Datos y procedencia

El [catálogo completo MedSP1000](../dataset/README.md) conserva los documentos por escenario y rol. El [índice original](../dataset/medsp1000/scenario_index.json) relaciona cada entrada con su carpeta. La imagen de backend toma la selección necesaria para preparar los tres escenarios de la aplicación.

| Caso | Fuentes originales |
|---|---|
| P01 · LR | [MedEdPORTAL 10181, escenario 1](../dataset/medsp1000/mededportal_10181/scenario1/) |
| P02 · Nannu | [MedEdPORTAL 10924, escenario 3](../dataset/medsp1000/mep_2374-8265.10924-s001/scenario3/) |
| P03 · Dan Sparks | [MedEdPORTAL 3171, escenario 1](../dataset/medsp1000/mededportal_3171/scenario1/) |

Las [adaptaciones de LR](../datos/adaptaciones/lr/) documentan la traducción y selección utilizadas en el proyecto. Los recursos de ensayo que se incorporan al backend viven en [backend/recursos](../backend/recursos/) y se distinguen de las pruebas y del material formal aprobado.

El preparador registra versiones y huellas de las fuentes. Para una instalación nativa, el directorio indicado por `--fuentes` contiene `medsp1000/`. En Docker se utiliza `/datos`. Los intentos fijan la versión utilizada durante su apertura. Cambiar el material habilitado para futuros intentos conserva el vínculo histórico de los anteriores.

SQLite guarda intentos, operaciones, resultados y asignaciones en el volumen `sircle-datos`. Los pesos de Ollama se guardan en `sircle-pesos`. El contrato de migración conserva los pasos publicados por develop y agrega los cambios de SIRCLE con nuevas posiciones. Las bases provenientes de otros historiales requieren identificación previa. Consulta el [procedimiento de actualización y respaldo](operacion.md).
