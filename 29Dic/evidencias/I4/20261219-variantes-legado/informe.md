# Contraste local del catálogo legado y el catálogo de ensayo

Sobre `eb565c86f649b3276f10ebde23ab33eacfb68135` con la sonda `backend/tests/catalogo.rs` de huella `64ad3c725eb060f370a678074d466e50af0fdcb920d68c36c392c680a490f4e0`, se ejecutaron 23 variantes de desarrollo en ambos modos con bases independientes. Las 23 solicitudes sin ID de sugerencia se derivaron en legado y devolvieron 503 con motor ausente. En ensayo quedaron 23 respuestas confirmadas para la voz prevista y con referencias persistidas. La tabla registra latencia local de la petición, caso, variante y código HTTP.

El material proviene del catálogo de desarrollo. Los 503 acreditan la rama de derivación con motor ausente. El conteo efectivo de invocaciones con doble y el control literal con ID de sugerencia siguen pendientes para T056. La revisión ciega de T068 conserva su propio corpus.

Reproducir con `cargo test --offline --manifest-path backend/Cargo.toml --test catalogo compara_variantes_de_desarrollo -- --nocapture`. [Métricas](../../../../specs/002-optimizacion-recursos/evidencias/I4/20261219-variantes-legado/metricas.csv)
