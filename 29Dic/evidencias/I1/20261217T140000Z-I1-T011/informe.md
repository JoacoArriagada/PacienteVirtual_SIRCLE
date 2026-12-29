# T011 · Captura externa de recursos

El observador permite registrar series a intervalos de un segundo por cgroup, estadísticas de CPU, presión, intercambio, eventos OOM, sensores configurados y PSS de procesos verificables. Las asignaciones del runner se leen como registros separados y no se suman al consumo conjunto. Se registra el coste del observador y se conserva como desconocido el pico instantáneo conjunto sin contador acreditado.

Pasaron tres pruebas con archivos y registros simulados. Se comprobó el rechazo de cgroups anidados, la propagación de lecturas ausentes como nulas y la distinción entre asignaciones y picos. La referencia del código anterior es `dd92369f6a77bf3e0a56e6dad5a8f69da6044f49`. La atribución real y el coste comparativo del observador quedan pendientes de un ensayo en equipo apto.
