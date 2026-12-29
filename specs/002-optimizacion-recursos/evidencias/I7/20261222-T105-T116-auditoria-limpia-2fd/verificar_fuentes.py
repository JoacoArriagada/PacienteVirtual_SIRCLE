#!/usr/bin/env python3
"""Verifica la partición sintética 4/4/6 sin conservar el inventario clínico."""

import argparse
import collections
import json
import subprocess
import tempfile
from pathlib import Path


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", type=Path, required=True)
    parser.add_argument("--bin", type=Path, required=True)
    args = parser.parse_args()
    root = args.root.resolve()
    with tempfile.TemporaryDirectory(prefix="sircle-i7-fuentes-") as temporal:
        base = Path(temporal) / "restauracion.sqlite"
        salida = subprocess.run(
            [str(args.bin.resolve()), "preparar", "--db", str(base), "--fuentes", str(root / "datos"), "--rubrica-ensayo"],
            check=True,
            capture_output=True,
            text=True,
        )
        filas = [line.split("\t") for line in salida.stdout.splitlines()[1:] if line]
        recuento = collections.Counter(fila[0] for fila in filas)
        assert len(filas) == 14 and sorted(recuento.values()) == [4, 4, 6]
        print(json.dumps({"fuentes": len(filas), "por_escenario": sorted(recuento.values()), "db_temporal": True}))


if __name__ == "__main__":
    main()
