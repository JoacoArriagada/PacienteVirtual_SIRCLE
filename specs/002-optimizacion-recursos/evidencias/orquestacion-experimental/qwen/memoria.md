# Intervención focal sobre caché de archivos de Qwen

**Candidato** `e1a233bddfdba77163c3f9fc501b329845bdeb68`. Proyecto Compose `m02-qwen-experiment-20261227`, volumen de pesos propio, perfil 6+2 GiB con 5.632 MiB de inferencia. Régimen pausado en batería. Qwen 3.5 4B Q4_K_M CPU, digest `d8b0f5e9760cd1682034f292d7ef72ec46f432149be0df7574bf2d6e92e38c04` y ventana de entrevista 2.048. Se mantuvo el límite de 95 % de la protección de inferencia.

| Instante | memory.current B | anon B | file B | Ocupación |
|---|---:|---:|---:|---:|
| Después de la carga sin generación | 3.992.883.200 | 3.578.511.360 | 400.769.024 | 67,61 % |
| Después de leer los blobs para su comprobación SHA-256 | 5.817.126.912 | 3.577.872.384 | 2.226.081.792 | 98,50 % |
| Después de `POSIX_FADV_DONTNEED` al blob principal | 4.357.423.104 | 3.577.937.920 | 766.349.312 | 73,78 % |

La segunda captura incluye la intrusión de `sha256sum` ejecutado dentro del cgroup. La intervención se hizo sobre el inode 1570424 del volumen aislado, archivo regular de 2.648.593.216 B, sin otras ligaduras, a través de un descriptor de solo lectura. El sistema devolvió código 0. El contador `file` disminuyó 1.459.732.480 B y `anon` aumentó 65.536 B entre las dos capturas. La reducción en memoria total fue 1.459.703.808 B. Este contraste identifica una contribución recuperable de la caché de archivos en la sesión medida. No identifica por sí solo todas las causas de la diferencia histórica entre arranques.

Para reproducir, recoger los contadores en las fronteras del ensayo y verificar primero que el blob exclusivo no figure mapeado en el runner. Compilar el [control focal](fadvise.c) y ejecutarlo solo en la pila de ensayo sobre el inode documentado. Registrar `memory.current`, `memory.stat`, `memory.events`, `memory.swap.current` y `/api/estado` antes y después. Identificar toda lectura de pesos hecha por los instrumentos. La serie de generación debe medir sin recalcular el SHA de los blobs dentro de la ventana, con inventario y archivos verificados previamente. Nunca liberar la caché global. El [estado después de cargar](app-state-after-load.json) separó disponibilidad del modelo y calibración de despacho.

Capturas de esta sesión [carga](cgroup-after-load.txt), [antes](before-fadvise-cgroup-files.txt), [intervención](fadvise-model.txt) y [después](after-fadvise-model-cgroup.txt).

## Arranque repetido sin recalcular hashes

Se repitió la preparación sobre una nueva generación del motor sin leer los blobs con SHA-256 durante la ventana. La carga vacía volvió a 5.856.239.616 B (99,16 % de la cuota), con 2.262.798.336 B de archivos y 3.578.032.128 B anónimos. La misma intervención sobre el blob propio, seguida de dos lecturas, dejó 4.340.994.048 B (73,51 %), 749.879.296 B de archivos y 3.577.380.864 B anónimos. La diferencia de archivos fue −1.512.919.040 B. Los contadores de swap y OOM permanecieron en cero. El acumulado `memory.events.max` de la carga fue 4.336. Este evento señala actividad en el límite y se conserva aun cuando el kernel evitó OOM. [Carga](cgroup-after-reload.txt) · [Intervención](fadvise-reload-model.txt) · [Segunda muestra](post-fadvise-sample2.txt).

El backend había ligado el descriptor a una generación anterior. Después del arranque del motor y la recuperación de margen, se reinició solo el backend del proyecto aislado para volver a verificar la generación. La compilación previa también se separó explícitamente de las ventanas físicas. El trabajo paralelo de enlazado elevó temporalmente el uso de swap del anfitrión. Antes de continuar se dejaron drenar los compiladores, se acotó el build focal y se verificaron guardas, presión y cgroups efectivos de la serie nueva.
