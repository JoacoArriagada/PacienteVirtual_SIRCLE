#!/usr/bin/env python3
"""Export a T128 read-only run with stable pseudonyms and aggregate fields."""
import argparse
import json
from pathlib import Path


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("entrada", type=Path)
    parser.add_argument("salida", type=Path)
    args = parser.parse_args()
    raw = json.loads(args.entrada.read_text(encoding="utf-8"))

    identities = sorted({row["identidad"] for key in ("historiales", "accesos_ajenos", "muestras")
                         for row in raw[key]})
    attempts = sorted({row["intento"] for key in ("historiales", "accesos_ajenos", "muestras")
                       for row in raw[key]})
    ids = {value: f"estudiante-{i:03d}" for i, value in enumerate(identities, 1)}
    keys = {value: f"intento-{i:03d}" for i, value in enumerate(attempts, 1)}

    clean = {
        "schema": "T128-lecturas-saneadas-v1",
        "serie": raw["serie"],
        "lectura_por_ronda": raw["lectura_por_ronda"],
        "historiales": [
            {"identidad": ids[row["identidad"]], "intento": keys[row["intento"]],
             "http": row["http"], "propia": row["propia"], "turnos": row["turnos"],
             "mediciones": row["mediciones"], "entrega": row["entrega"]}
            for row in raw["historiales"]
        ],
        "accesos_ajenos": [
            {"identidad": ids[row["identidad"]], "intento_ajeno": keys[row["intento"]],
             "http": row["http"]}
            for row in raw["accesos_ajenos"]
        ],
        "muestras": [
            {"identidad": ids[row["identidad"]], "intento": keys[row["intento"]],
             "accion": row["accion"], "duracion_ms": row["duracion_ms"], "http": row["http"],
             "confirmada": row["confirmada"], "cruce": row["cruce"], "en_curso": row["en_curso"],
             "recuperacion": row["recuperacion"], "ronda": row["ronda"],
             "registro_coincide_con_intento": row.get("registro") == row["intento"]}
            for row in raw["muestras"]
        ],
        "telemetria": {
            "modelo_disponible": raw["modelo"]["disponible"],
            "registro_axum": raw["telemetria"]["registro_axum"],
            "log_truncado": raw["telemetria"]["log_truncado"],
            "eventos_invalidos": raw["telemetria"]["eventos_invalidos"],
            "recepciones_observadas": raw["telemetria"]["recepciones_observadas"],
            "intervalos_entrevista": raw["telemetria"]["intervalos_entrevista"],
            "intervalos_evaluacion": raw["telemetria"]["intervalos_evaluacion"],
            "pico_inferencias": raw["conciliacion"]["pico_inferencias_observadas"],
        },
        "conciliacion": {
            "historiales_propios": raw["conciliacion"]["historiales_propios"],
            "accesos_ajenos_denegados": raw["conciliacion"]["accesos_ajenos_denegados"],
            "cruces": raw["conciliacion"]["cruces"],
            "duplicados": raw["conciliacion"]["duplicados"],
            "perdidos": raw["conciliacion"]["perdidos"],
            "persistidos_sin_acuse": raw["conciliacion"]["persistidos_sin_acuse"],
            "eventos_sqlite_ocupada": raw["conciliacion"]["eventos_sqlite_ocupada"],
        },
    }
    if len(clean["muestras"]) != 200:
        raise SystemExit("Rechazo: cantidad de muestras distinta a 200")
    if any(row["http"] != 200 or not row["confirmada"] or row["cruce"]
           or not row["registro_coincide_con_intento"] for row in clean["muestras"]):
        raise SystemExit("Rechazo: muestra de lectura no conciliada")
    if clean["conciliacion"]["historiales_propios"] != 100 or clean["conciliacion"]["accesos_ajenos_denegados"] != 100:
        raise SystemExit("Rechazo: conteos de autorización incompletos")
    args.salida.write_text(json.dumps(clean, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
