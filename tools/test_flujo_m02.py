import csv
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

import flujo_m02 as flujo

RAIZ = Path(__file__).resolve().parents[1]


class Grafo(unittest.TestCase):
    def test_alcance_y_predecesoras_del_modulo(self):
        tareas = flujo.cargar_tareas((RAIZ / flujo.MODULO / "tasks.md").read_text())
        grafo = flujo.auditar(tareas)
        estado = flujo.cola(tareas, grafo, {}, False, False)
        if not tareas["T068"].marcada:
            self.assertIn("T068", estado["bloqueadas"])
        self.assertIn("T068", grafo["T069"])
        self.assertIn("T069", grafo["T140"])
        self.assertIn("T116", grafo["T146"])
        for clave in ("T117", "T118", "T137"):
            self.assertNotIn("T068", grafo[clave])
        pendientes = {k for k, t in tareas.items() if t.marcada and not t.opcional
                      and any(not tareas[d].marcada for d in grafo[k])}
        self.assertTrue(pendientes.issubset(estado["marcadas_con_dependencias_abiertas"]))

    def test_fallo_local_y_compuertas_humanas(self):
        tareas = {
            "T068": flujo.Tarea(False, False, (), "revisión"),
            "T069": flujo.Tarea(False, False, ("T068",), "validar"),
            "T070": flujo.Tarea(False, False, ("T069",), "depende de la puerta"),
            "T117": flujo.Tarea(False, False, (), "independiente"),
            "T146": flujo.Tarea(False, False, ("T070", "T117"), "dictaminar"),
        }
        grafo = {k: flujo.ancestros(tareas, k) for k in tareas}
        estado = flujo.cola(tareas, grafo, {}, False, False)
        self.assertEqual(estado["listas"], ["T117"])
        self.assertIn("T068", estado["bloqueadas"]["T070"]["causas"])
        estado = flujo.cola(tareas, grafo, {"T069": "reparar el fixture"}, True, False)
        self.assertEqual(estado["listas"], ["T068", "T117"])
        self.assertIn("T069", estado["bloqueadas"]["T070"]["causas"])

        for id in ["T068", "T069", "T070", "T117"]:
            t = tareas[id]
            tareas[id] = flujo.Tarea(True, False, t.deps, t.criterio)
        sin_revision = flujo.cola(tareas, grafo, {}, False, True)
        self.assertIn("T068", sin_revision["bloqueadas"]["T146"]["causas"])
        self.assertNotIn("T146", flujo.cola(tareas, grafo, {}, True, False)["listas"])
        self.assertIn("T146", flujo.cola(tareas, grafo, {}, True, True)["listas"])


class Custodia(unittest.TestCase):
    def test_hoja_completa_y_detecta_datos_modificados(self):
        original = flujo.git(RAIZ, "show", f"{flujo.REVISION_CIEGA}:{flujo.HOJA}")
        nombres, filas = flujo.leer_csv(original)
        for fila in filas:
            fila.update(dict.fromkeys(flujo.VALORACIONES, "sí"), motivo="Valoración ficticia para la prueba.")

        def serializar():
            b = io.StringIO()
            w = csv.DictWriter(b, fieldnames=nombres)
            w.writeheader()
            w.writerows(filas)
            return b.getvalue()

        with tempfile.TemporaryDirectory() as tmp:
            entrada = Path(tmp) / "entregada.csv"
            registro = Path(tmp) / "custodia"
            entrada.write_bytes(serializar().encode())
            copia = flujo.custodiar_revision(RAIZ, entrada, registro)
            self.assertEqual(copia.read_bytes(), entrada.read_bytes())
            self.assertTrue(flujo.revision_vigente(registro, entrada))
            filas[0]["motivo"] = ""
            entrada.write_bytes(serializar().encode())
            self.assertFalse(flujo.revision_vigente(registro, entrada))
            with self.assertRaisesRegex(ValueError, "motivo"):
                flujo.custodiar_revision(RAIZ, entrada, registro)
            filas[0]["pregunta"] = "Alterada"
            with self.assertRaisesRegex(ValueError, "cambió"):
                flujo.validar_revision(original, serializar())
            filas[0]["caso"] = filas[1]["caso"]
            with self.assertRaisesRegex(ValueError, "IDs"):
                flujo.validar_revision(original, serializar())

    def test_dictamen_vence_si_cambia_el_candidato_o_el_expediente(self):
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp)
            archivo = raiz / "informe"
            archivo.write_text("Expediente original")
            dictamen = raiz / "dictamen.json"
            sha = "a" * 40
            flujo.guardar(dictamen, {"responsable": "Joaquín Arriagada", "candidato": sha,
                                   "evidencia": "informe", "desviaciones": "ninguna", "decision": "aprobar",
                                   "evidencia_sha256": flujo.huella(archivo.read_bytes())})
            self.assertTrue(flujo.dictamen_vigente(dictamen, raiz, sha))
            self.assertFalse(flujo.dictamen_vigente(dictamen, raiz, "b" * 40))
            archivo.write_text("Cambiado")
            self.assertFalse(flujo.dictamen_vigente(dictamen, raiz, sha))

    def test_marca_t146_exige_dictamen_vigente(self):
        tareas = {"T146": flujo.Tarea(True, False, (), "dictaminar")}
        grafo = {"T146": set()}
        for vigente in (False, True):
            estado = flujo.cola(tareas, grafo, {}, True, vigente)
            self.assertEqual("T146" in estado["marcadas_con_evidencia_invalida"], not vigente)


class Reanudacion(unittest.TestCase):
    def test_cli_continua_un_control_independiente_tras_fallo(self):
        with tempfile.TemporaryDirectory() as tmp:
            raiz = Path(tmp) / "repo"
            tareas = raiz / flujo.MODULO / "tasks.md"
            tareas.parent.mkdir(parents=True)
            fuente = (RAIZ / flujo.MODULO / "tasks.md").read_text()
            for tarea in ("T117", "T118", "T119"):
                fuente = fuente.replace(f"- [X] {tarea} ", f"- [ ] {tarea} ", 1)
            tareas.write_text(fuente)

            def git(*args):
                subprocess.run(["git", "-C", raiz, *args], check=True, capture_output=True)

            git("init", "-q")
            git("add", ".")
            git("-c", "user.name=Prueba", "-c", "user.email=prueba@example.invalid", "commit", "-qm", "fixture")
            destino = Path(tmp) / "estado"
            cli = [sys.executable, os.fspath(RAIZ / "tools/flujo_m02.py"), "--estado", os.fspath(destino)]

            def ejecutar(*args):
                return subprocess.run([*cli, *args], cwd=raiz, capture_output=True, text=True)

            self.assertIn("T117", json.loads(ejecutar("estado").stdout)["listas"])
            fallo = ejecutar("control", "T117", "--control", "prueba", "--oraculo", "Cero",
                            "--", sys.executable, "-c", "raise SystemExit(9)")
            self.assertEqual(fallo.returncode, 9, fallo.stderr)
            self.assertEqual(ejecutar("bloquear", "T117", "Restaurar insumo ficticio").returncode, 0)
            estado = json.loads(ejecutar("estado").stdout)
            self.assertIn("T117", estado["bloqueadas"]["T119"]["causas"])
            otro = ejecutar("control", "T118", "--control", "prueba", "--oraculo", "Cero",
                            "--", sys.executable, "-c", "print('independiente')")
            self.assertEqual(otro.returncode, 0, otro.stderr)
            self.assertEqual(ejecutar("reanudar", "T117").returncode, 0)
            self.assertIn("T117", json.loads(ejecutar("estado").stdout)["listas"])

    def test_interrupcion_no_repite_otro_control_vigente(self):
        with tempfile.TemporaryDirectory() as tmp:
            raiz, destino = Path(tmp) / "repo", Path(tmp) / "estado"
            raiz.mkdir()
            destino.mkdir()
            def git(*args):
                subprocess.run(["git", "-C", raiz, *args], check=True, capture_output=True)
            git("init", "-q")
            git("-c", "user.name=Prueba", "-c", "user.email=prueba@example.invalid", "commit", "-q",
                "--allow-empty", "-m", "fixture")
            sha = flujo.git(raiz, "rev-parse", "HEAD")
            contador = Path(tmp) / "llamadas"
            comando = [sys.executable, "-c",
                       "import sys; open(sys.argv[1], 'a').write('1')", os.fspath(contador)]
            primero = {"id": "T117", "control": "uno", "sha": sha, "comando": comando}
            segundo = {**primero, "control": "dos"}
            with (destino / ".lock").open("a") as lock:
                fd = lock.fileno()
                self.assertEqual(flujo.registrar_control(raiz, destino, primero, True, False, fd), 0)
                with patch.object(flujo.subprocess, "run", side_effect=KeyboardInterrupt):
                    with self.assertRaises(KeyboardInterrupt):
                        flujo.registrar_control(raiz, destino, segundo, True, False, fd)
                registro = destino / "controles/T117-dos/ultimo.json"
                self.assertEqual(json.loads(registro.read_text())["estado"], "interrumpido")
                self.assertEqual(flujo.registrar_control(raiz, destino, primero, True, False, fd), 0)
                self.assertEqual(contador.read_text(), "1")
                self.assertEqual(flujo.registrar_control(raiz, destino, segundo, True, False, fd), 0)
                self.assertEqual(contador.read_text(), "11")
                log = registro.parent / json.loads(registro.read_text())["artefacto"]
                log.write_text("corrupto")
                self.assertEqual(flujo.registrar_control(raiz, destino, segundo, True, False, fd), 0)
                self.assertEqual(contador.read_text(), "111")


if __name__ == "__main__":
    unittest.main()
