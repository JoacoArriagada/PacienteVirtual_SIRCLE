# Huella y cota offline de la pregunta LR

La prueba `modules::entrevista::ollama::tests::exporta_huella_y_cota_offline_de_pregunta_lr_exacta` abre el respaldo sintético indicado por `SIRCLE_M02_FICTITIOUS_DB`, crea una copia temporal privada y verifica el intento resuelto en revisión 1. Exige cero turnos y cero referencias; reconstruye el contexto y comprueba que la memoria está vacía antes de armar la pregunta exacta.

El test deriva la huella pública de `Pregunta`, selecciona únicamente `lr-inicio`, usa el renderizador interno de Ollama y calcula la cota estructural para la plantilla fijada. Atestigua clase `entrevista`, ventana 2048, reserva de salida 72 y cota de entrada 771. El resguardo de 1 es explícito y positivo para este control offline; no es una calibración ordinaria ni un coste de servicio. No carga ni llama a un modelo.

Reproducir desde `backend/` con `SIRCLE_M02_FICTITIOUS_DB` apuntando al respaldo sintético privado:

```sh
./evidencia/repro-huella-cota.sh
```

La salida final capturada está en `evidencia/huella-cota.log`. El primer intento de compilación falló porque faltaba el argumento de voz en `hechos::ids`; quedó preservado en `evidencia/huella-cota-fallo-1.log`. La corrección fue pasar `"LR"` y la repetición pasó. No se incluye SQLite ni cookie.
