#!/usr/bin/env python3
"""Cola y evidencias locales para la entrega funcional de M02."""
import argparse
import csv
import hashlib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from datetime import datetime, timezone
from pathlib import Path

MODULO = Path("specs/002-optimizacion-recursos")
HOJA = MODULO / "evidencias/I4/20261219-validacion-fuera-de-c/revision-ciega.csv"
REVISION_CIEGA = "9b25529f520fb4c98dbb1b911edcf5f8c4fdc769"
VALORACIONES = ("seleccion", "pertinencia", "claridad", "voz", "evidencia", "tiempo", "polaridad")
ID = r"T\d{3}"


@dataclass(frozen=True)
class Tarea:
    marcada: bool
    opcional: bool
    deps: tuple[str, ...]
    criterio: str


def git(raiz, *args):
    return subprocess.check_output(["git", "-C", raiz, *args], text=True, encoding="utf-8").strip()


def huella(datos):
    return hashlib.sha256(datos).hexdigest()


def hora():
    return datetime.now(timezone.utc).isoformat()


def escribir(path, contenido):
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as local:
        local.write(contenido)
        temp = Path(local.name)
    try:
        temp.replace(path)
    finally:
        temp.unlink(missing_ok=True)


def guardar(path, datos):
    escribir(path, (json.dumps(datos, ensure_ascii=False, indent=2) + "\n").encode())


def cargar_tareas(texto):
    tareas = {}
    for marca, clave, criterio in re.findall(rf"(?m)^- \[([ xX])\] ({ID}) (.*)$", texto):
        if clave in tareas:
            raise ValueError(f"ID repetido: {clave}")
        fragmento = criterio.partition("**Dep.**")[2].split(".", 1)[0]
        deps = set()
        for desde, hasta in re.findall(rf"({ID})(?:[–-]({ID}))?", fragmento):
            deps.update(f"T{i:03}" for i in range(int(desde[1:]), int((hasta or desde)[1:]) + 1))
        tareas[clave] = Tarea(marca.lower() == "x", "Hito futuro opcional." in criterio,
                              tuple(sorted(deps)), criterio)
    return tareas


def ancestros(tareas, clave):
    cola = list(tareas[clave].deps)
    total = set()
    while cola:
        otra = cola.pop()
        if otra == clave:
            raise ValueError(f"Ciclo en {clave}")
        if otra not in tareas:
            raise ValueError(f"{clave} requiere un ID inexistente: {otra}")
        if otra not in total:
            total.add(otra)
            cola.extend(tareas[otra].deps)
    return total


def auditar(tareas):
    funcionales = {k for k, t in tareas.items() if not t.opcional}
    if set(tareas) != {f"T{i:03}" for i in range(1, 147)} or len(funcionales) != 129:
        raise ValueError("El alcance debe conservar los 146 IDs y 129 tareas funcionales")
    grafo = {k: ancestros(tareas, k) for k in tareas}
    if grafo["T146"] | {"T146"} != funcionales:
        raise ValueError("T146 debe alcanzar todas las tareas funcionales y solo esas tareas")
    return grafo


def leer_csv(texto):
    lector = csv.DictReader(io.StringIO(texto), strict=True)
    filas = list(lector)
    if any(None in fila or None in fila.values() for fila in filas):
        raise ValueError("El CSV contiene filas con un número incorrecto de columnas")
    return lector.fieldnames, filas


def validar_revision(original, completada):
    encabezado, base = leer_csv(original)
    campos, filas = leer_csv(completada)
    if campos != encabezado or len(filas) != 17:
        raise ValueError("La hoja debe conservar el encabezado y los 17 registros")
    fijos = set(encabezado) - set(VALORACIONES) - {"motivo"}
    por_id = {fila["caso"]: fila for fila in base}
    if sorted(fila["caso"] for fila in filas) != sorted(por_id):
        raise ValueError("La hoja debe conservar los 17 IDs únicos")
    for fila in filas:
        caso = fila["caso"]
        if any(fila[c] != por_id[caso][c] for c in fijos):
            raise ValueError(f"{caso}: cambió una columna de la hoja ciega")
        faltan = [c for c in VALORACIONES if fila[c].strip().casefold() not in {"sí", "si", "no", "no aplica"}]
        if faltan or not fila["motivo"].strip():
            raise ValueError(f"{caso}: completar las siete valoraciones (sí, no, no aplica) y el motivo")


def custodiar_revision(raiz, entrada, destino):
    original = git(raiz, "show", f"{REVISION_CIEGA}:{HOJA.as_posix()}")
    datos = entrada.read_bytes()
    validar_revision(original, datos.decode("utf-8-sig"))
    sha = huella(datos)
    archivo = destino / f"{sha}.csv"
    if archivo.exists():
        if archivo.read_bytes() != datos:
            raise ValueError(f"Instantánea dañada: {archivo}")
    else:
        escribir(archivo, datos)
    guardar(destino / "revision.json", {"archivo": archivo.name, "sha256": sha, "utc": hora()})
    return archivo


def revision_vigente(destino, entrada):
    registro = destino / "revision.json"
    if not registro.is_file():
        return False
    data = json.loads(registro.read_text(encoding="utf-8"))
    archivo = destino / data["archivo"]
    return archivo.is_file() and huella(archivo.read_bytes()) == data["sha256"] == huella(entrada.read_bytes())


def cola(tareas, grafo, bloqueos, revision, dictamen):
    # Las marcas son la autoridad de cierre. El diario solo recuerda controles.
    pausas = dict(bloqueos)
    if not revision and "T068" in tareas:
        pausas["T068"] = "Custodiar la revisión ciega de Joaquín"
    if not dictamen and "T146" in tareas and not tareas["T146"].marcada:
        pausas["T146"] = "Incorporar el dictamen de Joaquín para el candidato"
    salida = {"listas": [], "bloqueadas": {}, "marcadas_con_dependencias_abiertas": {},
              "marcadas_con_evidencia_invalida": {}}
    if "T146" in tareas and tareas["T146"].marcada and not dictamen:
        salida["marcadas_con_evidencia_invalida"]["T146"] = (
            "Dictamen ausente, no aprobado o no vigente para el SHA y la huella de evidencia actuales"
        )
    for clave, tarea in sorted(tareas.items()):
        pendientes = sorted(d for d in grafo[clave] if not tareas[d].marcada or d in pausas)
        if tarea.opcional:
            continue
        if tarea.marcada:
            if pendientes:
                salida["marcadas_con_dependencias_abiertas"][clave] = pendientes
        elif pendientes or clave in pausas:
            salida["bloqueadas"][clave] = {
                "dependencias_abiertas": pendientes,
                "causas": {d: pausas[d] for d in [clave, *pendientes] if d in pausas},
            }
        else:
            salida["listas"].append(clave)
    return salida


def leer_dictamen(path):
    if not path.is_file():
        return None
    d = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(d, dict) or any(not isinstance(d.get(k), str) or not d[k].strip()
                                      for k in ("responsable", "candidato", "evidencia", "desviaciones", "decision")):
        raise ValueError("Dictamen incompleto: responsable, candidato, evidencia, desviaciones y decisión")
    if d["responsable"] != "Joaquín Arriagada" or d["decision"] not in {"aprobar", "corregir"}:
        raise ValueError("El dictamen debe registrar la decisión de Joaquín: aprobar o corregir")
    if not re.fullmatch(r"[a-f0-9]{40}", d["candidato"]):
        raise ValueError("Indicar el SHA completo del candidato")
    return d


def dictamen_vigente(path, raiz, candidato):
    d = leer_dictamen(path)
    if not d or d["candidato"] != candidato or d["decision"] != "aprobar":
        return False
    evidencia = raiz / d["evidencia"]
    return evidencia.is_file() and huella(evidencia.read_bytes()) == d.get("evidencia_sha256")


def ejecutar(raiz, destino, args, tarea, revision, sha):
    try:
        import fcntl
    except ImportError as error:
        raise RuntimeError("Los controles requieren bloqueo flock y herencia de descriptores; ejecútalos en un entorno POSIX.") from error
    comando = args.comando
    if comando and comando[0] == "--":
        comando = comando[1:]
    if not comando:
        raise ValueError("Indicar un comando después de --")
    limpia = not git(raiz, "status", "--porcelain", "--untracked-files=all")
    entradas = {str(p): huella((raiz / p).read_bytes()) for p in args.entrada}
    entorno = {k: os.environ.get(k) for k in ("PATH", "SIRCLE_CHROMIUM", "SIRCLE_MODULO", "SIRCLE_MODO_IA")}
    firma = {
        "id": args.id, "control": args.control, "comando": comando, "oraculo": args.oraculo,
        "modo": "preparacion" if args.preparacion else "cierre", "sha": sha,
        "dependencias": tarea.deps, "criterio": tarea.criterio, "entradas": entradas,
        "entorno_sha256": huella(json.dumps(entorno, sort_keys=True).encode()),
        "hoja_sha256": revision,
    }
    # Serializar la compilación y otros recursos compartidos de una misma pasada.
    with (destino / ".lock").open("a") as bloqueo:
        fcntl.flock(bloqueo, fcntl.LOCK_EX)
        if git(raiz, "rev-parse", "HEAD") != sha:
            raise ValueError("La revisión cambió mientras se esperaba un recurso. Recalcular la cola.")
        limpia = limpia and not git(raiz, "status", "--porcelain", "--untracked-files=all")
        return registrar_control(raiz, destino, firma, limpia, args.repetir, bloqueo.fileno())


def registrar_control(raiz, destino, firma, limpia, repetir, lock_fd):
    firma = json.loads(json.dumps(firma))
    ruta = destino / "controles" / (firma["id"] + "-" + firma["control"])
    ruta.mkdir(parents=True, exist_ok=True)
    registro = ruta / "ultimo.json"
    anterior = json.loads(registro.read_text(encoding="utf-8")) if registro.is_file() else {}
    artefacto = ruta / anterior.get("artefacto", "sin-artefacto")
    if (not repetir and limpia and anterior.get("reutilizable") and anterior.get("resultado") == 0
            and anterior.get("firma") == firma and artefacto.is_file()
            and huella(artefacto.read_bytes()) == anterior.get("artefacto_sha256")):
        print(f"Reutilizado: {artefacto}")
        return 0

    with tempfile.NamedTemporaryFile(prefix="salida-", suffix=".log", dir=ruta, delete=False) as salida:
        log = Path(salida.name)
        datos = {"firma": firma, "artefacto": log.name, "inicio": hora(), "estado": "ejecutando",
                 "resultado": None, "reutilizable": False}
        intento = log.with_suffix(".json")
        guardar(intento, datos)
        guardar(registro, datos)
        try:
            # El proceso de prueba conserva el bloqueo aunque muera el coordinador.
            retorno = subprocess.run(firma["comando"], cwd=raiz, stdout=salida,
                                     stderr=subprocess.STDOUT, pass_fds=(lock_fd,)).returncode
        except KeyboardInterrupt:
            datos.update(estado="interrumpido", fin=hora())
            guardar(intento, datos)
            guardar(registro, datos)
            raise
        except OSError as error:
            salida.write((str(error) + "\n").encode())
            retorno = 127
    datos.update(resultado=retorno, estado="terminado", fin=hora(),
                 artefacto_sha256=huella(log.read_bytes()),
                 reutilizable=limpia and not git(raiz, "status", "--porcelain", "--untracked-files=all")
                 and git(raiz, "rev-parse", "HEAD") == firma["sha"])
    guardar(intento, datos)
    guardar(registro, datos)
    print(f"Resultado {retorno}: {log}")
    return retorno if retorno >= 0 else 128 - retorno


def comprobar_entorno():
    navegador = os.environ.get("SIRCLE_CHROMIUM", "")
    programas = {
        "node": ["node", "--version"], "npm": ["npm", "--version"],
        "cargo": ["cargo", "--version"], "compose": ["docker", "compose", "version"],
        "sqlite3": ["sqlite3", "--version"], "jq": ["jq", "--version"],
        "chromium": [navegador, "--version"],
    }
    errores = []
    resultados = {}
    for nombre, comando in programas.items():
        ejecutable = shutil.which(comando[0])
        if not ejecutable or (nombre == "chromium" and not Path(navegador).is_absolute()):
            errores.append(f"{nombre}: configurar SIRCLE_CHROMIUM" if nombre == "chromium" else f"{nombre}: ausente")
            continue
        try:
            version = subprocess.check_output(comando, text=True, stderr=subprocess.STDOUT, timeout=10).strip()
        except (OSError, subprocess.CalledProcessError, subprocess.TimeoutExpired):
            errores.append(f"{nombre}: no se pudo comprobar la versión")
            continue
        resultados[nombre] = {"ejecutable": ejecutable, "version": version}
        if nombre == "node" and not version.startswith("v24."):
            errores.append("node: activar Node 24 en PATH")
    print(json.dumps({"herramientas": resultados, "pendientes": errores}, ensure_ascii=False, indent=2))
    return 2 if errores else 0


def opciones():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--estado", type=Path, help="Directorio privado persistente. Por defecto, bajo .git.")
    sub = cli.add_subparsers(dest="accion", required=True)
    sub.add_parser("estado", help="Auditar el grafo y mostrar la cola")
    sub.add_parser("entorno", help="Comprobar las herramientas y versiones sin arrancar servicios")
    revision = sub.add_parser("sellar-revision", help="Validar y custodiar la hoja completada")
    revision.add_argument("csv", type=Path)
    sub.add_parser("preparar-dictamen", help="Imprimir un borrador para decisión humana")
    dictamen = sub.add_parser("registrar-dictamen", help="Registrar la decisión humana suministrada")
    dictamen.add_argument("archivo", type=Path)
    pausa = sub.add_parser("bloquear", help="Registrar un impedimento que afecta a una tarea y sus sucesoras")
    pausa.add_argument("id")
    pausa.add_argument("motivo", help="Causa concreta y condición para reanudar")
    reanudar = sub.add_parser("reanudar")
    reanudar.add_argument("id")
    control = sub.add_parser("control", help="Ejecutar o recuperar un control reproducible")
    control.add_argument("id")
    control.add_argument("--control", required=True)
    control.add_argument("--oraculo", required=True)
    control.add_argument("--entrada", type=Path, action="append", default=[], help="Archivo adicional que afecta al resultado")
    control.add_argument("--preparacion", action="store_true")
    control.add_argument("--repetir", action="store_true")
    return cli


def main():
    cli = opciones()
    pos = sys.argv.index("--") if "--" in sys.argv else len(sys.argv)
    args = cli.parse_args(sys.argv[1:pos])
    args.comando = sys.argv[pos + 1:]
    if args.accion == "entorno":
        return comprobar_entorno()
    raiz = Path(git(".", "rev-parse", "--show-toplevel"))
    registro = args.estado or Path(git(raiz, "rev-parse", "--absolute-git-dir")) / "flujo-m02"
    registro.mkdir(parents=True, exist_ok=True, mode=0o700)
    revision_dir = registro / "revision-ciega"
    dictamen = registro / "dictamen.json"

    if args.accion == "sellar-revision":
        print(custodiar_revision(raiz, args.csv, revision_dir))
        return 0

    tareas = cargar_tareas((raiz / MODULO / "tasks.md").read_text(encoding="utf-8"))
    grafo = auditar(tareas)
    sha = git(raiz, "rev-parse", "HEAD")
    pausas = registro / "bloqueos.json"
    bloqueos = json.loads(pausas.read_text(encoding="utf-8")) if pausas.exists() else {}

    if args.accion in {"bloquear", "reanudar"}:
        if args.id not in tareas:
            raise ValueError(f"ID desconocido: {args.id}")
        if args.accion == "bloquear":
            bloqueos[args.id] = args.motivo
        else:
            bloqueos.pop(args.id, None)
        guardar(pausas, bloqueos)
        return 0

    if args.accion == "preparar-dictamen":
        print(json.dumps({"candidato": sha, "responsable": "", "evidencia": "",
                          "desviaciones": "", "decision": ""}, ensure_ascii=False, indent=2))
        return 0

    if args.accion == "registrar-dictamen":
        if not revision_vigente(revision_dir, raiz / HOJA) or any(not tareas[k].marcada for k in grafo["T146"]):
            raise ValueError("T146 requiere predecesoras cerradas y revisión ciega custodiada")
        d = leer_dictamen(args.archivo)
        if not d or d["candidato"] != sha or git(raiz, "status", "--porcelain", "--untracked-files=all"):
            raise ValueError("El dictamen requiere un candidato limpio y su SHA actual")
        d["evidencia_sha256"] = huella((raiz / d["evidencia"]).read_bytes())
        guardar(dictamen, d)
        return 0

    revision = revision_vigente(revision_dir, raiz / HOJA)
    estado = cola(tareas, grafo, bloqueos, revision, dictamen_vigente(dictamen, raiz, sha))
    if args.accion == "estado":
        estado.update(sha=sha, ids=len(tareas), funcionales=129, opcionales=17,
                      funcionales_marcadas=sum(t.marcada and not t.opcional for t in tareas.values()),
                      revision_ciega_custodiada=revision,
                      puertas={k: sorted(grafo[k]) for k in ("T068", "T069", "T089", "T104", "T116", "T146")})
        print(json.dumps(estado, ensure_ascii=False, indent=2))
        return 0

    if args.id not in tareas or tareas[args.id].opcional:
        raise ValueError("El control requiere un ID funcional válido")
    if not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,59}", args.control):
        raise ValueError("El nombre de control admite minúsculas, dígitos y guiones")
    if not args.preparacion and args.id in estado["bloqueadas"]:
        raise ValueError(f"{args.id}: {estado['bloqueadas'][args.id]}. Para una prueba aislada, usa --preparacion")
    revision_sha = huella((raiz / HOJA).read_bytes()) if revision else None
    return ejecutar(raiz, registro, args, tareas[args.id], revision_sha, sha)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (ValueError, OSError, subprocess.CalledProcessError, csv.Error) as error:
        sys.exit(str(error))
    except KeyboardInterrupt:
        sys.exit(130)
