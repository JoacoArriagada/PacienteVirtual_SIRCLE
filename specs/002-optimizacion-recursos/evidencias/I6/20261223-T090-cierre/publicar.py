#!/usr/bin/env python3
"""Verifica el oráculo M y exporta métricas por referencia de guion."""
import argparse
from collections import Counter
import csv
import hashlib
import json
from pathlib import Path
import re
from statistics import median
import shutil

OFERTA = "d48855427e47ec88f5b770ab21954bdfef16973e27b46fc6faa1cdeec897e1be"
ESQUEMA = "07ebecde79bd9493fc39a9386f61277dd26501ccfa1e998dd8c7977fe6593b84"
CONTEOS = Counter(rapida=60, contextual=12, entrega=3)
REFERENCIA = re.compile(r"m-[1-3]-(?:(?:lr|dan_sparks)-(rapida|contextual)-\d+|(entrega))")
NUMERO = re.compile(r"(?:\d+(?:\.\d+)?(?:[eE][+-]?\d+)?)?")
METRICAS = (
    "copias_bytes", "copias_sqlite_transient_bytes", "copias_aplicacion_bytes",
    "sondeos_internos_sqlite", "cpu_sqlite_atribuible_usec",
    "cpu_backend_ns", "cpu_trabajador_ns", "cpu_atribuible_operacion_ns",
)


def exigir(condicion, motivo):
    if not condicion:
        raise SystemExit(motivo)


def cargar(ruta):
    return json.loads(ruta.read_text(encoding="utf-8"))


def guardar(ruta, valor):
    with ruta.open("x", encoding="utf-8") as archivo:
        json.dump(valor, archivo, ensure_ascii=False, indent=2)
        archivo.write("\n")


def resumen(valores):
    positivos = sum(v > 0 for v in valores)
    return {"n": len(valores), "suma": sum(valores), "minimo": min(valores),
            "mediana": median(valores), "maximo": max(valores), "positivos": positivos}


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("brutos", type=Path)
    cli.add_argument("fijacion", type=Path)
    cli.add_argument("destino", type=Path)
    cli.add_argument("--preflight", action="store_true", help="Verificar un calendario a escala 0,05 por separado")
    args = cli.parse_args()
    origen, destino = args.brutos, args.destino

    fijacion = cargar(args.fijacion)
    medicion = cargar(origen / "medicion.json")
    oferta = cargar(origen / "oferta-fijada.json")
    esquema = cargar(origen / "esquema.json")
    entregas = cargar(origen / "entregas.json")
    llamadas = Counter(cargar(origen / "llamadas-doble.json"))
    observar = medicion["observacion"]
    obs = observar["observabilidadServidor"]
    ops = {op["referencia"]: op for op in observar["operaciones"]}
    with (origen / "metricas.csv").open(encoding="utf-8", newline="") as archivo:
        filas = list(csv.DictReader(archivo))

    exigir(medicion["revision"] == oferta["revision"] == fijacion["revision"], "SHA distinto al fijado")
    exigir(oferta["sha256_oferta_logica"] == fijacion["oferta_logica_sha256"] == OFERTA,
           "Oferta distinta al guion M congelado")
    exigir(esquema["sha256_canonico"] == fijacion["esquema_esperado_sha256"] == ESQUEMA
           and esquema["user_version"] == 29 and len(esquema["objetos"]) == 78, "Esquema no equivalente")
    escala, corte = (0.05, 47000) if args.preflight else (1, 940000)
    exigir(fijacion["escala"] == medicion["calendario"]["escalaTiempoPrueba"] == escala
           and medicion["calendario"]["corteMs"] == fijacion["calendario_ms"] == corte,
           "El calendario no corresponde al alcance declarado")
    exigir(len(filas) == len(ops) == 75 and len({f["referencia"] for f in filas}) == len(filas),
           "Faltan ofertas o hay duplicados")
    exigir(llamadas == Counter(lr=6, dan_sparks=6, evaluador=3), "Las llamadas al doble no coinciden")
    exigir(len(entregas["entregas"]) == 3, "Faltan entregas persistidas")
    exigir(obs["registrosInvalidos"] == 0 and obs["solicitudesCorrelacionadas"] == obs["solicitudesHttpRegistradas"],
           "Hay intercambios HTTP sin correlación o registros inválidos")

    clases = {}
    visibilidades = {}
    for fila in filas:
        ref = fila["referencia"]
        match = REFERENCIA.fullmatch(ref)
        exigir(match, f"Referencia fuera de guion: {ref}")
        clase = match.group(1) or match.group(2)
        clases[ref] = clase
        operacion = ops[ref]
        exigir(fila["accion"] == ("entrega" if clase == "entrega" else "entrevista")
               and fila["agente"] in {"lr", "dan_sparks"} and fila["util"] in {"true", "false", ""},
               f"{ref}: metadatos de oferta inesperados")
        exigir(all(NUMERO.fullmatch(v) for k, v in fila.items()
                   if k not in {"referencia", "accion", "agente", "confirmada", "util"}),
               f"{ref}: el CSV contiene un valor fuera de su esquema público")
        exigir(fila["confirmada"] == "true" and operacion["confirmada"], f"{ref}: falta el acuse")
        exigir(clase == "entrega" or operacion["util"], f"{ref}: entrevista sin respuesta útil")
        exigir(all(fila[k].isdigit() for k in METRICAS), f"{ref}: métrica incompleta o inválida")
        valores = {k: int(fila[k]) for k in METRICAS}
        exigir(valores["copias_bytes"] > 0 and valores["copias_bytes"] ==
               valores["copias_sqlite_transient_bytes"] + valores["copias_aplicacion_bytes"],
               f"{ref}: copias sin conciliación")
        exigir(valores["cpu_backend_ns"] > 0 and valores["cpu_atribuible_operacion_ns"] ==
               valores["cpu_backend_ns"] + valores["cpu_trabajador_ns"], f"{ref}: CPU sin conciliación")
        exigir(operacion["eventosServidorPorEtapa"].get("ipc", 0) == (0 if clase == "rapida" else 2),
               f"{ref}: faltan los intercambios esperados del agente")
        exigir((valores["cpu_trabajador_ns"] == 0) == (clase == "rapida"), f"{ref}: CPU de trabajador inesperada")
        if clase == "entrega":
            visible = operacion["visibilidad"]
            exigir(visible and isinstance(visible.get("deteccionMs"), (float, int))
                   and visible.get("cotaRecepcionPositivaDesdeCommitMs") is not None,
                   f"{ref}: no se observó la recepción docente")
            solicitudes = operacion["solicitudesHttp"]
            inicio = min(s["inicioMonotonoMs"] for s in solicitudes if s["metodo"] == "POST")
            detalle = next(s for s in solicitudes if s["muestra"] == visible["detalleMuestra"] and s["estado"] == 200)
            cota_llegada = detalle["finMonotonoMs"] - inicio
            exigir(cota_llegada >= visible["deteccionMs"], f"{ref}: origen temporal incompatible con el acuse")
            visibilidades[ref] = {"desde_acuse_ms": visible["deteccionMs"],
                                  "cota_desde_commit_ms": visible["cotaRecepcionPositivaDesdeCommitMs"],
                                  "cota_desde_primera_llegada_ms": cota_llegada}
    exigir(Counter(clases.values()) == CONTEOS, "Distribución incorrecta de ofertas")

    datos = destino / "datos"
    pruebas = destino / "pruebas"
    datos.mkdir(exist_ok=True)
    pruebas.mkdir(exist_ok=True)
    for nombre in ("metricas.csv", "oferta-fijada.json"):
        ruta = datos / nombre
        with ruta.open("xb") as archivo, (origen / nombre).open("rb") as origen_archivo:
            shutil.copyfileobj(origen_archivo, archivo)
    guardar(pruebas / "resultados.json", {
        "tarea": "T090", "revision": fijacion["revision"], "resultado": "aprobado",
        "modo": "preflight" if args.preflight else "serie_integral",
        "confirmadas": len(filas), "entrevistas_utiles": 72, "entregas_visibles": visibilidades,
        "llamadas_doble": dict(llamadas), "observabilidad": obs,
        "alcance": observar["alcanceMetricas"], "validez": observar["validez"],
        "intervalo_cgroup_observado": observar["recursosServicio"]["intervaloMonotonoMs"],
        "recursos": medicion["estadoObservadorRecursos"],
        "metricas": {k: resumen([int(f[k]) for f in filas]) for k in METRICAS},
        "por_clase": {
            clase: {k: resumen([int(f[k]) for f in filas if clases[f["referencia"]] == clase]) for k in METRICAS}
            for clase in CONTEOS
        },
        "sha256_brutos": {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(origen.iterdir()) if p.is_file()},
    })


if __name__ == "__main__":
    main()
