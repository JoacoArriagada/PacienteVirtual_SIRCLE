ALTER TABLE trabajos_evaluacion ADD COLUMN intentos INTEGER NOT NULL DEFAULT 0 CHECK(intentos>=0);
ALTER TABLE trabajos_evaluacion ADD COLUMN manual INTEGER NOT NULL DEFAULT 0
    CHECK(manual IN (0,1) AND (manual=0 OR (estado='pendiente' AND toma_id IS NULL AND vence IS NULL)));
ALTER TABLE trabajos_evaluacion ADD COLUMN llegada_ms INTEGER NOT NULL DEFAULT 0 CHECK(llegada_ms>=0);
ALTER TABLE trabajos_evaluacion ADD COLUMN llegada_verificada INTEGER NOT NULL DEFAULT 0 CHECK(llegada_verificada IN (0,1));
ALTER TABLE trabajos_evaluacion ADD COLUMN secuencia INTEGER NOT NULL DEFAULT 0 CHECK(secuencia>=0);
ALTER TABLE trabajos_evaluacion ADD COLUMN ciclo INTEGER NOT NULL DEFAULT 0 CHECK(ciclo>=0);
ALTER TABLE trabajos_evaluacion ADD COLUMN inicio_ciclo_ms INTEGER NOT NULL DEFAULT 0 CHECK(inicio_ciclo_ms>=0);
ALTER TABLE trabajos_evaluacion ADD COLUMN aviso_tardio_ms INTEGER CHECK(aviso_tardio_ms>=llegada_ms);

WITH orden AS MATERIALIZED (
    SELECT entrega_id,row_number() OVER (ORDER BY creado_en,entrega_id) AS posicion
    FROM trabajos_evaluacion
)
UPDATE trabajos_evaluacion
SET llegada_ms=coalesce(unixepoch(creado_en)*1000,0),
    inicio_ciclo_ms=coalesce(unixepoch(creado_en)*1000,0),
    secuencia=(SELECT posicion FROM orden WHERE orden.entrega_id=trabajos_evaluacion.entrega_id);

CREATE UNIQUE INDEX evaluacion_secuencia ON trabajos_evaluacion(secuencia);
CREATE INDEX evaluacion_abiertas_fifo ON trabajos_evaluacion(llegada_ms,secuencia)
    WHERE estado='pendiente' AND manual=0;
CREATE INDEX evaluacion_plazos ON trabajos_evaluacion(llegada_ms,secuencia)
    WHERE estado!='terminado' AND (manual=0 OR aviso_tardio_ms IS NULL);
CREATE INDEX ejecuciones_por_entrega ON ejecuciones(entrega_id,estado) WHERE entrega_id IS NOT NULL;

CREATE TABLE ciclos_evaluacion (
    entrega_id TEXT NOT NULL REFERENCES trabajos_evaluacion(entrega_id),
    ciclo INTEGER NOT NULL CHECK(ciclo>0),
    inicio_ms INTEGER NOT NULL CHECK(inicio_ms>=0),
    docente_id TEXT NOT NULL REFERENCES identidades(id),
    motivo TEXT NOT NULL CHECK(length(trim(motivo))>0),
    operacion_id TEXT NOT NULL UNIQUE,
    PRIMARY KEY(entrega_id,ciclo)
) STRICT;

-- Conserva las declaraciones legadas y armoniza las etiquetas de procedencia.
DROP VIEW evidencias_registradas;
CREATE VIEW evidencias_registradas AS
SELECT t.intento_id, 'turno' AS tipo, t.id AS origen_id, 'declaracion' AS categoria,
       t.hablante AS autor, 'Entrevista' AS origen,
       coalesce(json_extract(tr.detalle, '$.declaracion'), t.respuesta) AS texto, NULL AS instrumento,
       NULL AS valor, NULL AS unidad, NULL AS momento, t.revision
FROM turnos t LEFT JOIN trazas_turno tr ON tr.turno_id=t.id WHERE t.tipo_respuesta='hecho'
UNION ALL
SELECT m.intento_id, 'medicion', m.id, 'medicion', i.estudiante_id,
       CASE WHEN m.procedencia_ensayo IS NULL THEN 'Valoración instrumental'
            ELSE 'Semana 5, material de ensayo' END,
       NULL, m.instrumento, m.valor, m.unidad, m.momento, m.revision
FROM mediciones m JOIN intentos i ON i.id=m.intento_id
UNION ALL
SELECT e.intento_id, 'hallazgo', h.id, 'observacion', i.estudiante_id,
       CASE WHEN h.procedencia_ensayo IS NULL THEN e.etiqueta
            ELSE 'Semana 5, material de ensayo · ' || e.etiqueta END,
       h.texto, e.instrumento, NULL, NULL, e.momento, e.revision
FROM exploraciones e JOIN hallazgos_exploracion h ON h.exploracion_id=e.id
JOIN intentos i ON i.id=e.intento_id
UNION ALL
SELECT o.intento_id, 'informe', f.id, 'informe', 'simulacion', 'Electrocardiograma inicial',
       f.resultado, NULL, NULL, NULL, f.consultado_en, o.revision
FROM ordenes o JOIN informes f ON f.orden_id=o.id WHERE f.consultado_en IS NOT NULL
UNION ALL
SELECT a.intento_id, 'apunte', a.id, 'interpretacion', a.autor_id, 'Apunte del estudiante',
       a.intencion, NULL, NULL, NULL, a.momento, a.revision
FROM apuntes a;
