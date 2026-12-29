# Operación y recuperación

## Actualizar una instalación

Primero confirma el proyecto y el volumen con `docker compose ps -a` y `docker volume ls`. La instalación anterior de develop usa 28 migraciones. La integrada añade ejecuciones, contexto y evaluación en las posiciones 29 a 31. El inicializador reconoce los hitos del esquema antes de escribir. Si rechaza la versión, conserva el volumen y comprueba la rama que lo creó.

Drena las escrituras y toma un respaldo con el binario correspondiente a la instalación actual. Utiliza un nombre nuevo para cada corte y un directorio externo preparado con acceso restringido.

```sh
docker compose exec -T backend sircle respaldar --db /var/lib/sircle/sircle.sqlite --destino /var/lib/sircle/corte-01.sqlite
docker compose cp backend:/var/lib/sircle/corte-01.sqlite ./privado/corte-01.sqlite
docker compose stop
```

Antes de actualizar el volumen de trabajo, restaura la copia en un proyecto de prueba con nombre y volumen propios. Con los escritores detenidos, coloca la copia en la ruta del volumen que espera el inicializador. Arranca la versión nueva, comprueba la importación de las fuentes y verifica `PRAGMA integrity_check` y `PRAGMA foreign_key_check` en una copia coherente. Comprueba desde la aplicación que se conservan los intentos, sus revisiones y los acuses. Repite el arranque para verificar que la preparación puede volver a ejecutarse.

Para recuperar la versión anterior, monta otra copia del respaldo anterior en un volumen independiente y levanta las imágenes correspondientes a ese corte. Si se confirmaron nuevas operaciones después del respaldo, conserva también el volumen actualizado y concilia las diferencias antes de reabrir el servicio.

## Diagnosticar inferencia

Lee `/api/estado` y los registros de `backend` e `inferencia`. Si falta un sensor, el montaje no es verificable o la calibración venció, consulta la configuración del perfil. El estado de un trabajo incluye condiciones de protección y resolución. Una pérdida de conexión durante un envío puede dejar el término físico pendiente de conciliación.

La herramienta `sircle conciliar-motor --help` describe los archivos que acreditan la parada del motor anterior y la generación nueva. Antes de usarla, drena el backend, guarda el respaldo, conserva la marca previa y documenta la parada del contenedor en el mismo proyecto. Comprueba después que se conservan los acuses y que el único trabajo de evaluación sigue su estado esperado.
