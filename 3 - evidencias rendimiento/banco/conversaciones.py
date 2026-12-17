#!/usr/bin/env python3
"""Completa conversaciones individuales de hasta 50 turnos de Nannu y Dan."""
import argparse
from pathlib import Path
import threading
from campana import Lab

SPECIAL = {
    1: {
        5: ("Al tomar aire profundo, ¿en qué parte del pecho sientes dolor y con qué se relaciona?", "p02-dolor", None),
        10: ("Volviendo a lo que dijiste de tu dolor de pecho, ¿te duele cuando respiras?", "p02-dolor", None),
        20: ("Como acompañante, ¿has visto que Nannu tosa o expulse flema?", "p02-tos-productiva", "Acompañante"),
        30: ("Me habías comentado que observaste tos. ¿Has visto que Nannu tosa con flema?", "p02-tos-productiva", "Acompañante"),
        50: ("En relación con tu respuesta anterior, ¿en qué lado del pecho te duele al respirar?", "p02-dolor", None),
    },
    2: {
        5: ("Cuando dejó de trabajar por falta de aire, ¿qué estaba haciendo al empezar el síntoma?", "p03-inicio", None),
        10: ("Con respecto a la falta de aire de la que hablábamos, ¿cuándo comenzó?", "p03-inicio", None),
        20: ("¿Qué actividad hacía cuando empezó a faltarle el aire y cuántas horas han pasado?", "p03-inicio", None),
        30: ("Retomando lo que habló del jardín, ¿desde cuándo comenzó la falta de aire?", "p03-inicio", None),
        50: ("Para precisar la cronología anterior, ¿cuándo y mientras hacía qué empezó a faltarle el aire?", "p03-inicio", None),
    },
}

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("project")
    parser.add_argument("output", type=Path)
    parser.add_argument("--turns", type=int, default=50, choices=(5, 10, 20, 30, 50))
    args = parser.parse_args()
    lab = Lab(args.project, args.output)
    lab.wait()
    lab.seed(25)
    lab.teacher_session()
    lab.inspect("antes")
    monitor = threading.Thread(target=lab.monitor, daemon=True)
    monitor.start()
    try:
        for actor in (1, 2):
            if lab.safety.is_set():
                break
            user = lab.user(20 + actor, actor)
            lab.phase = f"E01-extendida-{actor}"
            rows = []
            for index in range(1, args.turns + 1):
                question, expected, target = SPECIAL[actor].get(index, (None, None, None))
                if lab.safety.is_set():
                    break
                rows.append(lab.turn(user, lab.phase, index, question, expected, target=target))
                if index in (1, 5, 10, 20, 30, 50):
                    lab.summary(f"{lab.phase}-corte-{index}", rows)
                if len(rows) >= 2 and all(r and r["status"] not in (200, 201) for r in rows[-2:]):
                    break
            lab.summary(lab.phase, rows)
    finally:
        lab.stop.set()
        monitor.join(timeout=15)
        lab.inspect("despues")
        lab.verify()
        lab.save_logs()
        if lab.safety.is_set():
            raise SystemExit("Intervención de la guardia en el motor")


if __name__ == "__main__":
    main()
