#!/usr/bin/env python3
import csv
import hashlib
import json
import re
import subprocess
from collections import Counter
from pathlib import Path


PAQUETE = Path(__file__).resolve().parent
RAIZ = PAQUETE.parents[4]
FEATURE = RAIZ / "specs/002-optimizacion-recursos"
MATRIZ = FEATURE / "evidencias/matriz.csv"
TAREAS = FEATURE / "tasks.md"
CROSSWALK = FEATURE / "evidencias/I1/20261217T124202Z-I1-1501dea0/pruebas/correspondencias.csv"
RESPONSABILIDADES = FEATURE / "evidencias/I1/20261217T124202Z-I1-1501dea0/pruebas/responsabilidades.csv"
SALIDA = PAQUETE / "controles.csv"


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def leer_csv(path: Path) -> list[dict[str, str]]:
    with path.open(newline="", encoding="utf-8-sig") as archivo:
        return list(csv.DictReader(archivo))


def campos_tareas(path: Path) -> dict[str, tuple[bool, bool]]:
    resultado: dict[str, tuple[bool, bool]] = {}
    for marca, identificador, texto in re.findall(
        r"(?m)^- \[([ xX])\] (T\d{3}) (.*)$", path.read_text(encoding="utf-8")
    ):
        opcional = "Hito futuro opcional." in texto
        resultado[identificador] = (marca.lower() == "x", opcional)
    return resultado


def textos_tareas(path: Path) -> dict[str, str]:
    return {
        identificador: texto
        for _, identificador, texto in re.findall(
            r"(?m)^- \[([ xX])\] (T\d{3}) (.*)$", path.read_text(encoding="utf-8")
        )
    }


def tokens_de_control(texto: str) -> set[str]:
    tokens = set(re.findall(r"\b(?:A\d{2}|E\d{2}|T\d{3})\b", texto))
    for inicio, fin in re.findall(r"\b(T\d{3})-(T\d{3})\b", texto):
        a, b = int(inicio[1:]), int(fin[1:])
        tokens.update(f"T{n:03d}" for n in range(min(a, b), max(a, b) + 1))
    return tokens


def fila_menciona(fila: dict[str, str], identificador: str) -> bool:
    return identificador in tokens_de_control(" ".join(fila.values()))


def comandos_en(evidencias: list[dict[str, str]]) -> list[str]:
    comandos: list[str] = []
    for evidencia in evidencias:
        path = FEATURE / "evidencias" / evidencia["ruta"]
        if path.suffix != ".json":
            continue
        try:
            contenido = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            continue
        if isinstance(contenido, dict):
            if isinstance(contenido.get("pruebas"), list):
                comandos.extend(
                    prueba["comando"]
                    for prueba in contenido["pruebas"]
                    if isinstance(prueba, dict) and prueba.get("comando")
                )
            if contenido.get("comando"):
                comandos.append(str(contenido["comando"]))
    return list(dict.fromkeys(comandos))[:4]


def harnesses(tareas_previstas: list[str], textos: dict[str, str]) -> list[dict[str, str]]:
    resultado: list[dict[str, str]] = []
    vistos: set[str] = set()
    comilla_codigo = chr(96)
    patron = comilla_codigo + r"([^" + comilla_codigo + r"]+\.(?:rs|mjs|ts|sh))" + comilla_codigo
    for tarea in reversed(tareas_previstas):
        for ruta in re.findall(patron, textos.get(tarea, "")):
            path = RAIZ / ruta
            if path.is_file() and ruta not in vistos:
                vistos.add(ruta)
                resultado.append({"ruta": ruta, "sha256": sha256(path)})
                if len(resultado) == 4:
                    return resultado
    return resultado


def oraculo(fila: dict[str, str]) -> str:
    referencia = fila["referencia"]
    coincidencia = re.fullmatch(r"(.+?)#L(\d+)", referencia)
    if coincidencia:
        ruta = RAIZ / coincidencia.group(1)
        numero = int(coincidencia.group(2))
        if ruta.is_file():
            lineas = ruta.read_text(encoding="utf-8").splitlines()
            if 1 <= numero <= len(lineas):
                return f"{referencia}: {lineas[numero - 1].strip()}"
        return f"{referencia}: fuente indicada no disponible"
    return f"{referencia}: referencia externa; el documento R4 no está en el workspace"


def evidencia_matriz(filas: list[dict[str, str]], identificador: str, tareas: list[str]) -> list[dict[str, str]]:
    directas = [f for f in filas if fila_menciona(f, identificador)]
    seleccion = directas
    if not seleccion:
        seleccion = [
            f for f in filas
            if tokens_de_control(" ".join(f.values())) & set(tareas)
        ]
    resultado: list[dict[str, str]] = []
    vistos: set[str] = set()
    for fila in reversed(seleccion):
        for campo in ("informe", "archivo"):
            relativo = fila.get(campo, "").strip()
            path = FEATURE / "evidencias" / relativo if relativo else None
            if path and path.is_file() and relativo not in vistos:
                vistos.add(relativo)
                resultado.append({
                    "ruta": relativo,
                    "sha256": sha256(path),
                    "campana": fila.get("campana", ""),
                    "estado": fila.get("estado", ""),
                    "replica": fila.get("replica", ""),
                })
        if len(resultado) >= 6:
            break
    return resultado


def evidencia_tareas(tareas_previstas: list[str], textos: dict[str, str]) -> list[dict[str, str]]:
    resultado: list[dict[str, str]] = []
    vistos: set[str] = set()
    for tarea in reversed(tareas_previstas):
        for _, destino in re.findall(r"\[([^\]]+)\]\(([^)]+)\)", textos.get(tarea, "")):
            limpio = destino.split("#", 1)[0]
            if not limpio:
                continue
            candidato = FEATURE / limpio
            if not candidato.is_file() and limpio.startswith("specs/"):
                candidato = RAIZ / limpio
            if candidato.is_file() and candidato.resolve().is_relative_to(FEATURE / "evidencias"):
                relativo = str(candidato.resolve().relative_to(FEATURE / "evidencias"))
                if relativo not in vistos:
                    vistos.add(relativo)
                    resultado.append({
                        "ruta": relativo,
                        "sha256": sha256(candidato),
                        "campana": tarea,
                        "estado": "enlace de tarea",
                        "replica": "",
                    })
        if len(resultado) >= 8:
            break
    return resultado


def control_row(
    fila: dict[str, str],
    marcas: dict[str, tuple[bool, bool]],
    textos: dict[str, str],
    matriz: list[dict[str, str]],
    sha_candidato: str,
) -> dict[str, str]:
    identificador = fila["control"]
    previstas = re.findall(r"T\d{3}", fila["tareas_previstas"])
    marcadas = [t for t in previstas if marcas.get(t, (False, False))[0]]
    opcionales = [t for t in previstas if marcas.get(t, (False, False))[1]]
    opcionales_abiertas = [t for t in opcionales if not marcas.get(t, (False, False))[0]]
    directas = [f for f in matriz if fila_menciona(f, identificador)]
    evidencias = evidencia_matriz(matriz, identificador, previstas)
    adicionales = evidencia_tareas(previstas, textos)
    vistas = {e["ruta"] for e in evidencias}
    evidencias.extend(e for e in adicionales if e["ruta"] not in vistas)
    evidencias = evidencias[:10]
    pruebas = harnesses(previstas, textos)
    if directas:
        observado = " | ".join(
            f"{f.get('control','')}: {f.get('estado','')} / {f.get('replica','')}"
            for f in directas[-3:]
        )
        if fila["origen"] == "R4":
            estado = "no comparable"
            motivo = "La referencia R4 indicada por T003 no está disponible localmente; las menciones funcionales no sustituyen el texto normativo."
        elif opcionales_abiertas:
            estado = "pendiente campaña"
            motivo = "Hay evidencia focal funcional, pero siguen abiertas tareas de campaña asociadas al control."
        elif identificador in {"E12", "E22"}:
            estado = "pasa funcional con doble"
            motivo = "El resultado actual satisface el oráculo funcional con doble; motor real queda separado."
        else:
            estado = "parcial"
            motivo = "La mención directa de matriz no equivale a cierre íntegro del oráculo."
    else:
        observado = (
            f"Sin resultado individual asociado a {identificador}; "
            f"{len(marcadas)}/{len(previstas)} tareas previstas marcadas. "
            "El estado de tarea no prueba por sí solo este oráculo."
        )
        if fila["origen"] == "R4":
            estado = "no comparable"
        elif opcionales_abiertas:
            estado = "pendiente campaña"
        elif marcadas:
            estado = "parcial"
        else:
            estado = "ausente"
        if opcionales_abiertas:
            motivo = "T003 conserva el control pendiente por build y las tareas opcionales aún están abiertas."
        elif not marcadas:
            motivo = "No hay resultado individual ni tarea prevista cerrada para este control."
        else:
            motivo = "Hay avances por tareas, pero falta una observación individual comparada con el oráculo."
    alcance = "funcional y/o pruebas focales; consultar alcance de cada evidencia"
    if opcionales_abiertas:
        alcance += f"; hitos opcionales abiertos: {','.join(opcionales_abiertas)}"
    if identificador in {"E12", "E22"}:
        alcance += "; evidencia actual con dobles, no Qwen real"
    reanudacion = "Ejecutar y registrar el oráculo individual por build, con comando, resultado y artefacto hasheado."
    if opcionales_abiertas:
        reanudacion = f"Al activar la campaña y cumplir sus precondiciones, ejecutar {','.join(opcionales_abiertas)}; conservar pares ausentes."
    if fila["origen"] == "R4":
        reanudacion += " El texto normativo R4 no está disponible localmente; mantener la cita de T003 hasta obtener la fuente."
    comandos = comandos_en(evidencias)
    if not comandos:
        comandos = ["Sin comando individual registrado en T003/matriz; no inferir ejecución a partir de la marca."]
    return {
        "tipo": "control",
        "control": identificador,
        "oraculo_referencia": fila["referencia"],
        "oraculo_texto": oraculo(fila),
        "tareas_previstas": ";".join(previstas),
        "tareas_marcadas": ";".join(marcadas),
        "tareas_marcadas_sobre_total": f"{len(marcadas)}/{len(previstas)}",
        "resultado_por_build_T003": fila["resultado_por_build"],
        "observado": observado,
        "estado_evidencia": estado,
        "alcance": alcance,
        "revision_producto": sha_candidato,
        "revision_prueba_harness": (
            ";".join(f"{p['ruta']}@sha256:{p['sha256']}" for p in pruebas)
            if pruebas else "no identificada en tareas previstas"
        ),
        "comando_fecha": "; ".join(comandos) + " | fecha de auditoría 2026-12-22",
        "motivo_ausencia_o_limite": motivo,
        "condicion_reanudacion": reanudacion,
        "evidencia": ";".join(e["ruta"] for e in evidencias) if evidencias else "no disponible",
        "sha256_artefacto": ";".join(e["sha256"] for e in evidencias) if evidencias else "no disponible",
    }


def responsabilidad_row(
    fila: dict[str, str], sha_candidato: str, sha_origen: str, suite_path: str
) -> dict[str, str]:
    identificador = f"{fila['agente']}/{fila['responsabilidad']}"
    prueba = fila["prueba"]
    prueba_path = RAIZ / prueba
    sha_prueba = sha256(prueba_path) if prueba_path.is_file() else ""
    if fila["resultado_dirigido_a0"].startswith("prueba dirigida en verde"):
        observado = (
            "T003 registra prueba dirigida verde en A0; los campos A y B siguen pendientes. "
            "La suite actual 214/214 no se atribuye a esta fila sin resultado individual."
        )
        estado = "parcial"
        motivo = "Solo consta el control dirigido histórico A0; A/B no tienen resultado por responsabilidad."
    else:
        observado = (
            "T003 deja pendiente el control explícito en A0; A y B también siguen pendientes."
        )
        estado = "ausente"
        motivo = "T003 identifica un control explícito pendiente; no se encontró resultado individual actual."
    return {
        "tipo": "responsabilidad",
        "control": identificador,
        "oraculo_referencia": prueba,
        "oraculo_texto": (
            f"{fila['caso']} ({fila['escenarios']}); "
            f"prueba dirigida esperada: {fila['resultado_dirigido_a0']}"
        ),
        "tareas_previstas": "",
        "tareas_marcadas": "",
        "tareas_marcadas_sobre_total": "",
        "resultado_por_build_T003": (
            f"A0={fila['resultado_dirigido_a0']}; A={fila['a']}; B={fila['b']}"
        ),
        "observado": observado,
        "estado_evidencia": estado,
        "alcance": "no extrapolar A0 a A/B; ensayo de motor real no consta",
        "revision_producto": sha_candidato,
        "revision_prueba_harness": f"{prueba}@sha256:{sha_prueba}" if sha_prueba else "fuente de prueba no disponible",
        "comando_fecha": "Suite Rust del candidato 39 suites/214 aprobadas (no dictamen individual); auditoría 2026-12-22",
        "motivo_ausencia_o_limite": motivo,
        "condicion_reanudacion": "Ejecutar la responsabilidad por perfil/build A y B con su oráculo; no extrapolar A0 ni la suite agregada.",
        "evidencia": f"{RESPONSABILIDADES.relative_to(RAIZ)};{prueba};{suite_path}",
        "sha256_artefacto": f"{sha_origen};{sha_prueba};{sha256(FEATURE / suite_path)}",
    }


def main() -> None:
    sha_candidato = subprocess.check_output(
        ["git", "-C", str(RAIZ), "rev-parse", "HEAD"], text=True
    ).strip()
    tareas = campos_tareas(TAREAS)
    textos = textos_tareas(TAREAS)
    matriz = leer_csv(MATRIZ)
    crosswalk = leer_csv(CROSSWALK)
    responsabilidades = leer_csv(RESPONSABILIDADES)
    suite_path = "evidencias/I8/20261222-T142-candidato-7774fc8/resultados.json"
    rows = [control_row(f, tareas, textos, matriz, sha_candidato) for f in crosswalk]
    sha_responsabilidades = sha256(RESPONSABILIDADES)
    rows.extend(
        responsabilidad_row(f, sha_candidato, sha_responsabilidades, suite_path)
        for f in responsabilidades
    )
    campos = list(rows[0])
    with SALIDA.open("w", newline="", encoding="utf-8") as archivo:
        escritor = csv.DictWriter(archivo, fieldnames=campos)
        escritor.writeheader()
        escritor.writerows(rows)
    controles = [f for f in rows if f["tipo"] == "control"]
    por_estado = Counter(f["estado_evidencia"] for f in controles)
    progreso_por_familia: dict[str, dict[str, int]] = {}
    for familia in ("A", "E", "T"):
        grupo = [f for f in controles if f["control"].startswith(familia)]
        tasas = [tuple(map(int, f["tareas_marcadas_sobre_total"].split("/"))) for f in grupo]
        progreso_por_familia[{"A": "A", "E": "E", "T": "R4"}[familia]] = {
            "tareas_previstas_completas": sum(a == b for a, b in tasas),
            "tareas_previstas_parciales": sum(0 < a < b for a, b in tasas),
            "sin_tarea_prevista_marcada": sum(a == 0 for a, _ in tasas),
        }
    resumen = {
        "controles_A": sum(f["origen"] == "M02" and f["control"].startswith("A") for f in crosswalk),
        "controles_E": sum(f["origen"] == "M01" and f["control"].startswith("E") for f in crosswalk),
        "controles_R4": sum(f["origen"] == "R4" for f in crosswalk),
        "responsabilidades": len(responsabilidades),
        "responsabilidades_A0_verdes": sum(
            f["resultado_dirigido_a0"].startswith("prueba dirigida en verde") for f in responsabilidades
        ),
        "responsabilidades_A0_pendientes": sum(
            f["resultado_dirigido_a0"].startswith("pendiente") for f in responsabilidades
        ),
        "responsabilidades_A_pendientes": sum(f["a"] == "pendiente" for f in responsabilidades),
        "responsabilidades_B_pendientes": sum(f["b"] == "pendiente" for f in responsabilidades),
        "filas_generadas": len(rows),
        "candidato_sha": sha_candidato,
        "estado_evidencia_controles": dict(por_estado),
        "progreso_de_tareas_previstas_no_es_resultado_de_control": progreso_por_familia,
    }
    (PAQUETE / "conteos.json").write_text(
        json.dumps(resumen, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )


if __name__ == "__main__":
    main()
