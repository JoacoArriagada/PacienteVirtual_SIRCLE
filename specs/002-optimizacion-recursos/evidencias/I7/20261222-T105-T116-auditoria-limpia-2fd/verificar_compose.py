#!/usr/bin/env python3
"""Valida configuración Compose y montajes declarados sin arrancar servicios."""

import argparse
import json
import os
import subprocess
from pathlib import Path


def cargar(root: Path, perfil: str | None = None, sensores: bool = False) -> dict:
    comando = ["docker", "compose"]
    entorno = os.environ.copy()
    if perfil:
        comando += ["--env-file", f"perfiles/{perfil}.env"]
    if sensores:
        comando += ["-f", "compose.yaml", "-f", "compose.sensores.yaml"]
        entorno.update({
            "SIRCLE_SENSOR_TEMPERATURA": "/tmp/sircle-sensor-cpu",
            "SIRCLE_SENSOR_ALIMENTACION": "/tmp/sircle-sensor-ac",
            "SIRCLE_SENSOR_BATERIA": "/tmp/sircle-sensor-battery",
            "SIRCLE_ARCHIVO_CALIBRACION": "/tmp/sircle-calibration",
        })
    comando += ["config", "--format", "json"]
    salida = subprocess.run(comando, cwd=root, env=entorno, check=True, text=True, capture_output=True)
    return json.loads(salida.stdout)


def validar_perfil(root: Path, nombre: str, total_gib: int) -> dict:
    config = cargar(root, nombre if nombre != "default" else None)
    servicios = config["services"]
    assert set(servicios) == {"frontend", "sqlite-init", "backend", "inferencia"}
    limites = {nombre: int(servicio["mem_limit"]) for nombre, servicio in servicios.items()}
    assert all(limites[nombre] == int(servicios[nombre]["memswap_limit"]) for nombre in servicios)
    assert sum(limites.values()) == total_gib * 1024**3
    cuota = int(servicios["inferencia"]["environment"]["SIRCLE_INFERENCIA_MIB"])
    assert cuota == int(servicios["backend"]["environment"]["SIRCLE_INFERENCIA_MIB"])
    assert cuota * 1024**2 == limites["inferencia"]
    puertos = [puerto for servicio in servicios.values() for puerto in servicio.get("ports", [])]
    assert len(puertos) == 1
    assert puertos[0]["host_ip"] == "127.0.0.1" and str(puertos[0]["published"]) == "8080"
    assert {"sircle-datos", "sircle-pesos"} <= set(config["volumes"])
    assert any(m.get("source") == "sircle-datos" for m in servicios["sqlite-init"].get("volumes", []))
    assert any(m.get("source") == "sircle-datos" for m in servicios["backend"].get("volumes", []))
    assert any(m.get("source") == "sircle-pesos" for m in servicios["inferencia"].get("volumes", []))
    assert servicios["sqlite-init"]["command"][-1] == "--preflight-compose"
    return {"perfil": nombre, "total_gib": total_gib, "cuota_inferencia_mib": cuota}


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[3])
    root = parser.parse_args().root.resolve()
    matriz = [("default", 8), *[(f"{n}g", n) for n in (8, 10, 12, 14, 16, 18, 20)]]
    filas = [validar_perfil(root, perfil, total) for perfil, total in matriz]

    sensores = cargar(root, sensores=True)["services"]
    destinos = {
        "/run/sircle/recursos/temperatura",
        "/run/sircle/recursos/alimentacion",
        "/run/sircle/recursos/bateria",
        "/run/sircle/recursos/calibracion.json",
    }
    montajes = [m for nombre in ("backend", "inferencia") for m in sensores[nombre].get("volumes", [])]
    por_destino = {m.get("target"): m for m in montajes if m.get("target", "").startswith("/run/sircle/recursos/")}
    assert destinos <= set(por_destino)
    assert all(por_destino[ruta].get("read_only") for ruta in destinos)
    assert all("docker.sock" not in str(m) for servicio in sensores.values() for m in servicio.get("volumes", []))

    print(json.dumps({"perfiles": filas, "sensor_overlay": "ok", "montajes_solo_lectura": len(destinos),
                      "socket_docker": False, "servicios_iniciados": 0}, separators=(",", ":")))


if __name__ == "__main__":
    main()
