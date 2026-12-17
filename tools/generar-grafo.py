"""Genera el grafo local de SIRCLE con Graphify y referencias al despliegue."""

import fcntl
import json
import os
import re
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

import yaml


RAIZ = Path(__file__).resolve().parent.parent
SALIDA = RAIZ / "graphify-out"
GRAPHIFY = Path(sys.executable).with_name("graphify")
COMPOSE = "compose.yaml"
ENTRADA = "backend/src/bin/sircle.rs"
API = "backend/src/app/router.rs"
CLIENTE = "frontend/src/app/api.ts"
PROXY_WEB = "frontend/servidor.conf"
PROXY_IA = "inferencia/servidor.conf"
ARRANQUE_IA = "inferencia/preparar.sh"
CLIENTE_IA = "backend/src/modules/entrevista/ollama.rs"
SQLITE = "backend/src/sqlite.rs"
SUPERVISOR = "backend/src/agentes/supervisor.rs"
TRABAJADORES = "backend/src/app/trabajadores.rs"
DISEÑO = "docs/modulo-01/diseno.md"
FUENTES = "datos/medsp1000/README.md"
CATALOGO = "dataset/README.md"
RECURSOS = "recursos-audiovisuales/README.md"
ESPECIFICACION = "specs/001-simulacion-clinica/spec.md"


def leer(ruta):
    return (RAIZ / ruta).read_text(encoding="utf-8")


def ubicacion(ruta, texto, desde=1):
    for numero, linea in enumerate(leer(ruta).splitlines(), start=1):
        if numero >= desde and texto in linea:
            return f"L{numero}"
    raise ValueError(f"Actualizar la referencia del grafo: {ruta} no contiene {texto!r}")


class Arquitectura:
    def __init__(self, grafo):
        self.grafo = grafo
        self.archivos = {
            nodo["source_file"]: nodo["id"]
            for nodo in grafo["nodes"]
            if nodo.get("source_file") and nodo["label"] == Path(nodo["source_file"]).name
        }

    def nodo(self, clave, titulo, ruta, linea="L1", tipo="code"):
        identificador = f"sircle:{clave}"
        self.grafo["nodes"].append({
            "id": identificador, "label": titulo, "norm_label": titulo.casefold(),
            "source_file": ruta, "source_location": linea, "file_type": tipo,
            "_origin": "sircle_architecture",
        })
        return identificador

    def archivo(self, ruta, titulo=None):
        if ruta not in self.archivos:
            self.archivos[ruta] = self.nodo(ruta, titulo or Path(ruta).name, ruta)
        return self.archivos[ruta]

    def enlace(self, origen, destino, relacion, ruta, texto=None, *, desde=1):
        self.grafo["links"].append({
            "source": origen, "target": destino, "relation": relacion,
            "source_file": ruta, "source_location": ubicacion(ruta, texto, desde) if texto else "L1",
            "confidence": "EXTRACTED", "confidence_score": 1.0, "weight": 1.0,
            "context": "sircle_architecture", "_origin": "sircle_architecture",
        })

    def documento(self, ruta, titulo=None):
        if ruta not in self.archivos:
            encabezado = re.search(r"^#{1,3}\s+(.+)$", leer(ruta), re.MULTILINE)
            nombre = titulo or (encabezado[1] if encabezado else Path(ruta).stem)
            linea = ubicacion(ruta, encabezado[0]) if encabezado else "L1"
            self.archivos[ruta] = self.nodo(ruta, nombre, ruta, linea, "document")
        return self.archivos[ruta]


def agregar_despliegue(mapa):
    configuracion = yaml.safe_load(leer(COMPOSE))
    compose = mapa.archivo(COMPOSE)
    declaraciones = {
        linea.strip()[:-1]: numero
        for numero, linea in enumerate(leer(COMPOSE).splitlines(), start=1)
        if re.fullmatch(r"  [\w-]+:", linea)
    }
    servicios = {
        nombre: mapa.nodo(f"servicio/{nombre}", f"Docker Compose · {nombre}", COMPOSE,
                          f"L{declaraciones[nombre]}")
        for nombre in configuracion["services"]
    }
    volumenes = {
        nombre: mapa.nodo(f"volumen/{nombre}", f"Volumen {nombre}", COMPOSE,
                          f"L{declaraciones[nombre]}")
        for nombre in configuracion["volumes"]
    }
    for nombre, servicio in configuracion["services"].items():
        nodo = servicios[nombre]
        declaracion = declaraciones[nombre]
        mapa.enlace(compose, nodo, "declara_servicio", COMPOSE, f"  {nombre}:", desde=declaracion)
        if "build" in servicio:
            dockerfile = servicio["build"]["dockerfile"]
            mapa.enlace(nodo, mapa.archivo(dockerfile, dockerfile), "construye_con", COMPOSE, dockerfile)
        for dependencia, condicion in servicio.get("depends_on", {}).items():
            mapa.enlace(nodo, servicios[dependencia], condicion["condition"], COMPOSE,
                        f"      {dependencia}:", desde=declaracion)
        for montaje in servicio.get("volumes", []):
            volumen = montaje.split(":", 1)[0]
            mapa.enlace(nodo, volumenes[volumen], "monta_volumen", COMPOSE, montaje, desde=declaracion)

    frontend = mapa.archivo("frontend/Dockerfile", "frontend/Dockerfile")
    backend = mapa.archivo("backend/Dockerfile", "backend/Dockerfile")
    inferencia = mapa.archivo("inferencia/Dockerfile", "inferencia/Dockerfile")
    proxy_web = mapa.archivo(PROXY_WEB, "Nginx · proxy del frontend")
    proxy_ia = mapa.archivo(PROXY_IA, "Nginx · proxy de inferencia")
    cli = mapa.archivo(ENTRADA)
    router = mapa.archivo(API, "API HTTP · router de Axum")
    sqlite = mapa.archivo(SQLITE)
    fuentes = mapa.documento(FUENTES, "Fuentes activas de MedSP1000")

    mapa.enlace(frontend, mapa.archivo("frontend/package.json"), "compila_frontend", "frontend/Dockerfile", "COPY frontend/package.json")
    mapa.enlace(frontend, proxy_web, "instala_configuracion", "frontend/Dockerfile", PROXY_WEB)
    recursos_web = mapa.nodo("recursos-web", "Recursos de Semana 5 del frontend", "frontend/Dockerfile",
                             ubicacion("frontend/Dockerfile", "COPY frontend/recursos/semana5"))
    mapa.enlace(frontend, recursos_web, "empaqueta_recursos", "frontend/Dockerfile", "COPY frontend/recursos/semana5")
    mapa.enlace(mapa.archivo(CLIENTE), proxy_web, "envia_peticion_api", CLIENTE, 'fetch("/api"')
    mapa.enlace(proxy_web, servicios["backend"], "reenvia_api_http", PROXY_WEB, "backend:8081")
    mapa.enlace(backend, cli, "ejecuta_binario", "backend/Dockerfile", 'ENTRYPOINT ["sircle"]')
    mapa.enlace(servicios["backend"], cli, "ejecuta_servir", COMPOSE, '["servir"')
    mapa.enlace(servicios["sqlite-init"], cli, "ejecuta_preparar", COMPOSE, '["preparar"')
    mapa.enlace(cli, router, "sirve_api_http", ENTRADA, "router::router")
    mapa.enlace(cli, sqlite, "abre_sqlite", ENTRADA, "sqlite::abrir_existente")
    mapa.enlace(volumenes["sircle-datos"], sqlite, "persiste_base", COMPOSE, "/var/lib/sircle/sircle.sqlite")
    mapa.enlace(backend, fuentes, "empaqueta_escenarios", "backend/Dockerfile", "COPY datos/medsp1000/")
    for migracion in re.findall(r'include_str!\("\.\./migrations/([^"]+)"\)', leer(SQLITE)):
        destino = mapa.archivo(f"backend/migrations/{migracion}")
        mapa.enlace(sqlite, destino, "aplica_migracion", SQLITE, migracion)

    servicio_ia = servicios["inferencia"]
    cliente = mapa.archivo(CLIENTE_IA)
    arranque = mapa.archivo(ARRANQUE_IA)
    modelo = re.search(r"^modelo=(\S+)$", leer(ARRANQUE_IA), re.MULTILINE)[1]
    nodo_modelo = mapa.nodo("modelo-ia", modelo, ARRANQUE_IA, ubicacion(ARRANQUE_IA, f"modelo={modelo}"))
    mapa.enlace(servicios["backend"], servicio_ia, "configura_ollama_url", COMPOSE, "OLLAMA_URL:")
    mapa.enlace(cliente, servicio_ia, "invoca_api_chat", CLIENTE_IA, 'join("/api/chat")')
    mapa.enlace(inferencia, arranque, "instala_arranque", "inferencia/Dockerfile", ARRANQUE_IA)
    mapa.enlace(inferencia, proxy_ia, "instala_configuracion", "inferencia/Dockerfile", PROXY_IA)
    mapa.enlace(proxy_ia, arranque, "proxy_hacia_ollama", PROXY_IA, "proxy_pass http://127.0.0.1:11435")
    mapa.enlace(arranque, nodo_modelo, "prepara_y_verifica_modelo", ARRANQUE_IA, "/api/generate")
    mapa.enlace(cliente, nodo_modelo, "fija_modelo", CLIENTE_IA, f'MODELO: &str = "{modelo}"')
    mapa.enlace(volumenes["sircle-pesos"], nodo_modelo, "persiste_pesos", COMPOSE, "sircle-pesos:/root/.ollama")
    mapa.enlace(cli, mapa.archivo(SUPERVISOR), "inicia_supervisor", ENTRADA, "trabajadores::iniciar")
    mapa.enlace(mapa.archivo(SUPERVISOR), mapa.archivo(TRABAJADORES), "lanza_trabajadores", SUPERVISOR, 'arg("trabajador")')
    mapa.enlace(mapa.archivo(TRABAJADORES), cliente, "crea_cliente_ollama", TRABAJADORES, "Ollama::nueva")
    for agente, tarea, archivo in (
        ("LR", "entrevista", "lr/entrevista.rs"),
        ("Nannu", "entrevista", "nannu/entrevista.rs"),
        ("Dan Sparks", "entrevista", "dan_sparks/entrevista.rs"),
        ("Evaluador", "evaluación", "evaluador/inferencia.rs"),
    ):
        ruta = f"backend/src/agentes/{archivo}"
        trabajador = mapa.nodo(f"agente/{archivo.split('/')[0]}", f"Agente {agente} · {tarea}", ruta)
        mapa.enlace(mapa.archivo(TRABAJADORES), trabajador, "procesa_peticion", TRABAJADORES,
                    "Peticion::Evaluar" if agente == "Evaluador" else "Peticion::Entrevistar")
        mapa.enlace(trabajador, mapa.archivo(ruta), "implementa_agente", ruta)


def agregar_referencias(mapa):
    raiz = mapa.documento("README.md")
    catalogo = mapa.documento(CATALOGO)
    activos = mapa.documento(FUENTES, "Fuentes activas de MedSP1000")
    diseño = mapa.documento(DISEÑO)
    especificacion = mapa.documento(ESPECIFICACION)
    for documento in (DISEÑO, CATALOGO, FUENTES, RECURSOS):
        mapa.enlace(raiz, mapa.documento(documento), "documenta_proyecto", "README.md", str(Path(documento).parent) + "/")
    mapa.enlace(diseño, mapa.archivo(COMPOSE), "describe_despliegue", DISEÑO, "Compose")
    mapa.enlace(raiz, especificacion, "referencia_especificacion", "README.md", "specs/001-simulacion-clinica/")
    mapa.enlace(catalogo, activos, "identifica_casos_seleccionados", CATALOGO, "14 documentos")
    indice = "dataset/medsp1000/scenario_index.json"
    cantidad = len(json.loads(leer(indice)))
    mapa.enlace(catalogo, mapa.archivo(indice, f"Índice MedSP1000 · {cantidad} escenarios"), "enlaza_indice", CATALOGO, indice.removeprefix("dataset/"))
    mapa.enlace(catalogo, mapa.documento("dataset/medsp1000/README.md", "Ficha original de MedSP1000"),
                "atribuye_catalogo", CATALOGO, "medsp1000/README.md")
    adaptacion = "datos/adaptaciones/lr/entrevista-lr.json"
    mapa.enlace(activos, mapa.archivo(adaptacion, "Adaptación de la entrevista de LR"),
                "incluye_adaptacion", "datos/adaptaciones/lr/procedencia.md")
    for patron, padre, relacion in (
        ("docs/**/*.md", diseño, "incluye_documentacion"),
        ("specs/*/*.md", especificacion, "incluye_especificacion"),
        ("specs/*/contracts/*.md", especificacion, "incluye_contrato"),
        ("datos/adaptaciones/**/*.md", activos, "documenta_adaptacion"),
        ("backend/src/agentes/*/*/README.md", mapa.archivo(SUPERVISOR), "documenta_agentes"),
    ):
        for archivo in sorted(RAIZ.glob(patron)):
            ruta = archivo.relative_to(RAIZ).as_posix()
            titulo = f"{archivo.parents[1].name} · {archivo.parent.name}" if ruta.startswith("backend/src/agentes/") else None
            documento = mapa.documento(ruta, titulo)
            if documento != padre:
                mapa.enlace(padre, documento, relacion, ruta)
    for archivo in sorted(RAIZ.glob("datos/medsp1000/*/scenario*/*/*.md")):
        ruta = archivo.relative_to(RAIZ).as_posix()
        titulo = f"{archivo.stem} · {archivo.parent.name}"
        mapa.enlace(activos, mapa.documento(ruta, titulo), "incluye_material_clinico", ruta)


def ejecutar_graphify(salida, *argumentos):
    entorno = {**os.environ, "GRAPHIFY_BACKEND": "none", "GRAPHIFY_OUT": str(salida)}
    subprocess.run([GRAPHIFY, *argumentos], cwd=RAIZ, env=entorno, check=True)


def generar(temporal):
    ast = SALIDA / "ast"
    ejecutar_graphify(ast, "extract", ".", "--code-only", "--cargo", "--max-workers", "4")
    grafo = json.loads((ast / "graph.json").read_text(encoding="utf-8"))
    mapa = Arquitectura(grafo)
    agregar_despliegue(mapa)
    agregar_referencias(mapa)
    temporal.mkdir()
    (temporal / "graph.json").write_text(json.dumps(grafo, ensure_ascii=False), encoding="utf-8")
    ejecutar_graphify(temporal, "cluster-only", ".")
    informe = temporal / "GRAPH_REPORT.md"
    informe.write_text(informe.read_text(encoding="utf-8").replace(
        "`graphify update .`", "`.graphify-venv/bin/python tools/generar-grafo.py`",
    ), encoding="utf-8")
    archivos = ["graph.html", "graph.json", "GRAPH_REPORT.md", ".graphify_analysis.json"]
    for nombre in archivos:
        if not (temporal / nombre).is_file():
            raise FileNotFoundError(f"Graphify no produjo {nombre}")
    for nombre in archivos:
        (temporal / nombre).replace(SALIDA / nombre)
    (SALIDA / ".graphify_root").write_text(f"{RAIZ}\n", encoding="utf-8")


def main():
    SALIDA.mkdir(exist_ok=True)
    with (SALIDA / ".sircle.lock").open("a") as bloqueo:
        fcntl.flock(bloqueo, fcntl.LOCK_EX)
        with TemporaryDirectory(dir=SALIDA) as directorio:
            generar(Path(directorio) / "graphify-out")


if __name__ == "__main__":
    main()
