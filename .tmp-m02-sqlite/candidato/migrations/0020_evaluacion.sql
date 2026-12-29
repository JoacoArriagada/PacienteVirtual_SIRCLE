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
