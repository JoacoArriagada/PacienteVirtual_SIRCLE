# Revalidación funcional de I4

En `5cb5734880ac77da156ce2d62b0b9d024bd61135` pasaron 15 pruebas de catálogo, autorización, HTTP, indisponibilidad, entregas y reenvíos. Las cuatro pruebas omitidas corresponden a recorridos con motor real. Los controles activos verifican la ruta rápida, la denegación por voz, fase, permisos y revisión, la conservación del historial ante indisponibilidad y la unicidad de los efectos. Este expediente aporta evidencia de regresión a T067.

T056 conserva pendiente el contraste completo por voz y variante con el literal de M01 y un doble que contabilice llamadas. T068 conserva pendiente la revisión ciega de material inédito con sus decisiones y métricas. Ambas verificaciones condicionan la puerta T069. C permanece sellado.

Pasaron nueve pruebas de recursos y preflight y tres pruebas de los oráculos locales. La consulta estática de Compose confirmó cuatro cuotas por perfil, suma exacta y límites iguales de memoria e intercambio en 8, 10, 12, 14, 16, 18, 20 y 24 GiB. SC-15, las mejoras comparativas y el cupo siguen sin demostrar. [Resultados](../../../../specs/002-optimizacion-recursos/evidencias/I4/20261219-revalidacion-funcional/resultados.json)
