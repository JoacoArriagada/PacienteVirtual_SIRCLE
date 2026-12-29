# SC-15 · expediente aislado de catálogo y perfil P

Este paquete vive en `~/sircle-sc15-adjudicacion-20261228`. No modifica el checkout principal, no usa la reserva C y no ejecuta Docker.

## Catálogo

`tecnica-61.tsv` registra cotejo reproducible por fila. Las 61 anclas coinciden y agrupan en 43 objetivos preliminares. `lote-fuerte-7.tsv` conserva siete objetivos de LR con pasaje, polaridad, temporalidad y oráculo extraídos de la fuente. Son siete miembros de los 43, no siete nuevos; el déficit de intenciones independientes sigue en siete. `revision-fuentes-roles.tsv` y `cobertura-roles.md` explican el cotejo de `sp_actor`, `environment_controller`, `examinee`, `evaluator` y EKG y qué no puede transferirse a voz de paciente.

Las candidatas X01–X04 mantienen su decisión técnica previa en `adjudicacion.tsv`. `descubrimiento-brecha.md` registra por qué las fuentes clínicas autorizadas no aportan siete objetivos nuevos y qué decisión humana lo desbloquearía.

## Perfil P

`P-manifiesto-provisional.json`, `calendario-P-provisional.csv`, `contextuales-P.json` y `estado-inicial-P.json` definen una plantilla pública de 108 slots en 36 ciclos de 25 s. Cada actor recibe 24 rápidas y 12 contextuales. Dos variantes rápidas de catálogo se rotan 12 veces cada una. Tres consultas contextuales públicas referencian antecedentes fijados por actor y usan hechos/respuestas existentes.

El calendario y las semillas tienen validación estructural. `verify_p_predicates.py` coteja las consultas con clasificador/filtros. `control_estado_P.py` comprueba fixtures/oráculos y forma estática; `control_estado_candidaturas_sqlite.py` ejecuta el alcance y la proyección de candidatos en nueve bases SQLite temporales. Ninguno usa Router, Qwen o build. `conductor_http_P.py` queda inerte por defecto y preparado para un sondeo HTTP con snapshots presembrados; el control runtime sigue pendiente de ventana aprobada. Las rápidas ya ajustadas son carga pública conocida, no un conjunto independiente de generalización. Las familias P quedan públicas y fuera de C.

## Reproducción y huellas

Ejecutar `python3 verify.py`, `python3 build_review.py`, `python3 validate_p.py`, `python3 verify_all.py`, `python3 verify_roles.py`, `python3 verify_p_predicates.py`, `python3 control_estado_P.py`, `python3 control_estado_candidaturas_sqlite.py` y `python3 conductor_http_P.py conductor-http-P-ejemplo.json` (dry run, sin peticiones); verificar paquetes con `sha256sum -c SHA256SUMS`. `source-lock.json` fija copias y fuentes autorizadas; `SHA256SUMS` fija todos los artefactos del paquete.
