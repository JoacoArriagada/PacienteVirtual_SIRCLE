CREATE TABLE catalogos (
    version TEXT PRIMARY KEY NOT NULL CHECK(length(version) > 0),
    huella TEXT NOT NULL CHECK(length(huella) = 64 AND huella NOT GLOB '*[^0-9a-f]*'),
    manifiesto TEXT NOT NULL CHECK(json_valid(manifiesto))
) STRICT;

CREATE TABLE fichas_lr_verificadas (
    revision_fuente_id INTEGER PRIMARY KEY REFERENCES revisiones_fuente(id),
    sha256 TEXT NOT NULL CHECK(length(sha256)=64 AND sha256 NOT GLOB '*[^0-9a-f]*')
) STRICT;

CREATE TABLE intenciones (
    catalogo_version TEXT NOT NULL REFERENCES catalogos(version),
    id TEXT NOT NULL CHECK(length(id) > 0),
    regla TEXT NOT NULL CHECK(json_valid(regla)),
    PRIMARY KEY (catalogo_version, id)
) STRICT;

CREATE TABLE intenciones_hechos (
    catalogo_version TEXT NOT NULL,
    intencion_id TEXT NOT NULL,
    version_clinica_id INTEGER NOT NULL,
    fase TEXT NOT NULL,
    hablante TEXT NOT NULL,
    hecho_id TEXT NOT NULL,
    PRIMARY KEY (catalogo_version, intencion_id, version_clinica_id, fase, hablante, hecho_id),
    FOREIGN KEY (catalogo_version, intencion_id) REFERENCES intenciones(catalogo_version, id),
    FOREIGN KEY (version_clinica_id, fase, hablante, hecho_id)
        REFERENCES hechos(version_clinica_id, fase, hablante, id)
) STRICT;

CREATE TABLE catalogo_intento (
    intento_id TEXT PRIMARY KEY NOT NULL REFERENCES intentos(id),
    catalogo_version TEXT NOT NULL REFERENCES catalogos(version),
    UNIQUE (intento_id, catalogo_version)
) STRICT;

CREATE TABLE referencias_turno (
    intento_id TEXT NOT NULL,
    orden INTEGER NOT NULL,
    posicion INTEGER NOT NULL CHECK(posicion >= 0),
    catalogo_version TEXT,
    intencion_id TEXT,
    polaridad TEXT CHECK(polaridad IN ('afirmada','negada','desconocida')),
    instante_clinico TEXT,
    version_clinica_id INTEGER,
    fase_hecho TEXT,
    hablante_hecho TEXT,
    hecho_id TEXT,
    orden_antecedente INTEGER CHECK(orden_antecedente < orden),
    PRIMARY KEY (intento_id, orden, posicion),
    CHECK((catalogo_version IS NULL) = (intencion_id IS NULL)),
    CHECK((hecho_id IS NULL) = (version_clinica_id IS NULL)
        AND (hecho_id IS NULL) = (fase_hecho IS NULL)
        AND (hecho_id IS NULL) = (hablante_hecho IS NULL)),
    CHECK(hecho_id IS NOT NULL OR orden_antecedente IS NOT NULL),
    FOREIGN KEY (intento_id, orden) REFERENCES turnos(intento_id, orden),
    FOREIGN KEY (intento_id, orden_antecedente) REFERENCES turnos(intento_id, orden),
    FOREIGN KEY (intento_id, catalogo_version) REFERENCES catalogo_intento(intento_id, catalogo_version),
    FOREIGN KEY (catalogo_version, intencion_id) REFERENCES intenciones(catalogo_version, id),
    FOREIGN KEY (version_clinica_id, fase_hecho, hablante_hecho, hecho_id)
        REFERENCES hechos(version_clinica_id, fase, hablante, id)
) STRICT;

CREATE INDEX referencias_intencion_orden
    ON referencias_turno (intento_id, intencion_id, orden DESC);

CREATE TRIGGER referencias_hecho_propio BEFORE INSERT ON referencias_turno
WHEN NEW.hecho_id IS NOT NULL AND NOT EXISTS (
    SELECT 1 FROM intentos i JOIN turnos t ON t.intento_id=i.id
    WHERE t.intento_id=NEW.intento_id AND t.orden=NEW.orden
      AND i.version_caso_id=NEW.version_clinica_id AND t.fase=NEW.fase_hecho
      AND t.hablante=NEW.hablante_hecho
)
BEGIN
    SELECT RAISE(ABORT, 'La referencia no pertenece al contexto del turno');
END;

CREATE TRIGGER referencias_inmutables BEFORE UPDATE ON referencias_turno
BEGIN
    SELECT RAISE(ABORT, 'La referencia de un turno confirmado es inmutable');
END;

INSERT INTO catalogos (version,huella,manifiesto) VALUES (
    'legado-m01', 'c7673e0017d5aace799a1c2af7851f333a7dc1e898d6f25bd76cc2d6b6c8c83b',
    '{"modo":"legado","version":"legado-m01"}'
);

INSERT INTO catalogo_intento (intento_id,catalogo_version)
    SELECT id,'legado-m01' FROM intentos;

-- Recuperar la procedencia solo si la traza guardó el hecho completo
-- y los datos todavía coinciden con su fuente y la voz del turno.
INSERT INTO referencias_turno (intento_id,orden,posicion,version_clinica_id,fase_hecho,hablante_hecho,hecho_id)
SELECT t.intento_id,t.orden,0,h.version_clinica_id,h.fase,h.hablante,h.id
FROM trazas_turno z
JOIN turnos t ON t.id=z.turno_id
JOIN intentos i ON i.id=t.intento_id
JOIN versiones_clinicas v ON v.id=i.version_caso_id
JOIN hechos h ON h.version_clinica_id=v.id AND h.fase=t.fase AND h.hablante=t.hablante
    AND h.id=json_extract(z.detalle,'$.hecho.id')
JOIN fuentes f ON f.id=h.fuente_id AND f.rol='sp_actor'
WHERE t.tipo_respuesta='hecho' AND t.respuesta=h.respuesta
    AND v.version=json_extract(z.detalle,'$.hecho.version')
    AND h.escenario_id=json_extract(z.detalle,'$.hecho.escenario')
    AND h.fase=json_extract(z.detalle,'$.hecho.fase')
    AND h.hablante=json_extract(z.detalle,'$.hecho.hablante')
    AND h.revision_fuente_id=json_extract(z.detalle,'$.hecho.revision_fuente_id')
    AND f.ruta=json_extract(z.detalle,'$.hecho.fuente')
    AND h.linea=json_extract(z.detalle,'$.hecho.linea')
    AND h.pasaje=json_extract(z.detalle,'$.hecho.pasaje')
    AND h.respuesta=json_extract(z.detalle,'$.hecho.respuesta');
