"""Compara los resultados funcionales del mismo ensayo en A0, A y B."""
import argparse
import copy
import hashlib
import json
import re
from pathlib import Path


def leer(ruta):
    marca = "EQUIVALENCIA_M02 "
    registros = [
        json.loads(linea.removeprefix(marca))
        for linea in ruta.read_text().splitlines()
        if linea.startswith(marca)
    ]
    if len(registros) != 1:
        raise ValueError(f"{ruta.name}: se esperaba un resultado focal")
    return registros[0]


def normalizar(resultado):
    resultado = copy.deepcopy(resultado)
    identificadores = {}
    for peticion in resultado["peticiones_motor"]:
        mensaje = peticion["messages"][1]
        detalle = json.loads(mensaje["content"])
        for turno in detalle["intercambios_confirmados"]:
            original = turno["turno_id"]
            if not re.fullmatch("[0-9a-f]{32}", original):
                raise ValueError("Identificador histórico inesperado")
            turno["turno_id"] = identificadores.setdefault(
                original, f"turno-{len(identificadores) + 1}"
            )
        mensaje["content"] = detalle
    return resultado


def huella(objeto):
    return hashlib.sha256(
        json.dumps(objeto, sort_keys=True, ensure_ascii=False).encode()
    ).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("registros", type=Path, nargs=3, metavar="TAP_RUST")
    args = parser.parse_args()
    brazos = [normalizar(leer(ruta)) for ruta in args.registros]
    referencia = brazos[0]
    cambio = copy.deepcopy(referencia)
    cambio["peticiones_motor"].reverse()
    alteracion_detectada = referencia != cambio
    equivalentes = all(brazo == referencia for brazo in brazos)
    print(json.dumps({
        "equivalentes": equivalentes,
        "alteracion_orden_detectada": alteracion_detectada,
        "normalizacion": "IDs de respuesta volátiles y turno_id en el historial del prompt",
        "brazos": {
            nombre: {"huella_normalizada": huella(brazo),
                     "estados": brazo["estados"], "llamadas_doble": brazo["llamadas"],
                     "turnos": brazo["turnos"], "trazas": brazo["trazas"]}
            for nombre, brazo in zip(("A0", "A", "B"), brazos)
        },
    }, indent=2, ensure_ascii=False))
    return 0 if equivalentes and alteracion_detectada else 1


if __name__ == "__main__":
    raise SystemExit(main())
