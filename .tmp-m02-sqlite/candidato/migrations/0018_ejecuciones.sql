ALTER TABLE reservas_operaciones ADD COLUMN revision INTEGER CHECK (revision >= 0);
ALTER TABLE reservas_operaciones ADD COLUMN llegada_ms INTEGER CHECK (llegada_ms >= 0);
ALTER TABLE reservas_operaciones ADD COLUMN operacion_id TEXT CHECK (length(operacion_id) = 32);

-- Las filas heredadas conservan huella, toma y vencimiento. La migración se
-- detiene ante reservas incompatibles en vez de declarar su fin por su cuenta.
CREATE UNIQUE INDEX reservas_un_activo_por_intento
    ON reservas_operaciones (ambito) WHERE vence > 0;
CREATE UNIQUE INDEX reservas_operacion_publica ON reservas_operaciones (operacion_id)
    WHERE operacion_id IS NOT NULL;

CREATE TABLE epoca_inferencia (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    generacion INTEGER NOT NULL CHECK (generacion >= 0)
) STRICT;

INSERT INTO epoca_inferencia (id, generacion) VALUES (1, 0);

CREATE TABLE ejecuciones (
    id TEXT PRIMARY KEY NOT NULL,
    operacion_id TEXT NOT NULL,
    toma_id TEXT NOT NULL UNIQUE,
    intento_id TEXT NOT NULL REFERENCES intentos(id),
    entrega_id TEXT REFERENCES entregas(id),
    revision INTEGER NOT NULL CHECK (revision >= 0),
    agente TEXT NOT NULL CHECK (agente IN ('lr','nannu','dan_sparks','evaluador')),
    clase TEXT NOT NULL CHECK (clase IN ('entrevista','evaluacion')),
    secuencia INTEGER NOT NULL UNIQUE CHECK (secuencia > 0),
    generacion_canal INTEGER CHECK (generacion_canal >= 0),
    generacion_motor INTEGER CHECK (generacion_motor >= 0),
    llegada_ms INTEGER NOT NULL CHECK (llegada_ms >= 0),
    limite_ms INTEGER NOT NULL CHECK (limite_ms >= llegada_ms),
    estado TEXT NOT NULL CHECK (estado IN (
        'reservada','pendiente','autorizada','enviando','incierta','finalizada','confirmada','resuelta'
    )),
    ruta TEXT CHECK (ruta IN ('determinista','inferencia','evaluacion')),
    motivo TEXT,
    invalidada_ms INTEGER CHECK (invalidada_ms >= llegada_ms),
    fin_ms INTEGER CHECK (fin_ms >= llegada_ms),
    CHECK (
        (clase = 'entrevista' AND entrega_id IS NULL AND agente <> 'evaluador') OR
        (clase = 'evaluacion' AND entrega_id IS NOT NULL AND agente = 'evaluador')
    )
) STRICT;

CREATE UNIQUE INDEX ejecuciones_una_barrera_global
    ON ejecuciones ((1)) WHERE estado IN ('autorizada','enviando','incierta');
CREATE INDEX ejecuciones_operacion_secuencia ON ejecuciones (operacion_id, secuencia);
