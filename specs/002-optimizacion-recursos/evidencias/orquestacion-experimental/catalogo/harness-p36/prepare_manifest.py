#!/usr/bin/env python3
"""Build a non-secret, read-only manifest for the 36 exact P context probes."""

import csv
import json
from pathlib import Path


ROOT = Path(__file__).resolve().parents[6]
CATALOG = ROOT / "specs/002-optimizacion-recursos/evidencias/orquestacion-experimental/catalogo"
OUT = Path(__file__).with_name("manifest-p36.json")

ARMS = {
    "A0": {"revision": "ee733de7a03083c3c1492aba041c21ed16ab37de", "tree": "f32678e424dd6db4214c362efc59dbc6eff1bb55"},
    "A": {"revision": "e20c4849baab36fd9a84e668872d854b7a6c315c", "tree": "78b4a438f1e4e521818ff4c40ee561d44994a856"},
    "B": {"revision": "e1a233bddfdba77163c3f9fc501b329845bdeb68", "tree": "8778f6dcf9154daac7a7cb7ab1e0b46a083d582c"},
}


def main() -> None:
    contexts = json.loads((CATALOG / "contextuales-P.json").read_text(encoding="utf-8"))
    seeds = json.loads((CATALOG / "estado-inicial-P.json").read_text(encoding="utf-8"))
    by_actor = {row["actor"]: row for row in seeds["turnos_confirmados_antecedentes"]}
    probes = {actor: {**value, **by_actor[actor]} for actor, value in contexts.items()}

    cases = []
    with (CATALOG / "calendario-P-provisional.csv").open(encoding="utf-8", newline="") as source:
        for row in csv.DictReader(source, delimiter="\t"):
            if row["clase"] != "contextual":
                continue
            item = probes[row["actor"]]
            assert row["pregunta_id"] == item["id"]
            assert row["pregunta_texto"] == item["text"]
            assert row["oraculo_hecho"] == item["oracle"] == item["fact_id"]
            cases.append({
                "slot_id": f"P-CTX-C{int(row['ciclo']):02d}-{row['actor'].upper().replace(' ', '-')}",
                "cycle": int(row["ciclo"]),
                "offset_ms": int(row["t_relativo_ms"]),
                "actor": row["actor"],
                "case": item["case"],
                "speaker": item["actor"],
                "query_id": item["id"],
                "question": item["text"],
                "logical_seed_turn_id": item["logical_turn_id"],
                "seed_question": item["prompt"],
                "seed_response": item["response"],
                "fact_id": item["fact_id"],
                "oracle_response": item["oracle"],
                "source": item["source"],
                "source_fixture": item["source_fixture"],
                "source_sha256": item["source_sha256"],
                "isolated_attempt_key": f"{row['ciclo']:>02}-{row['actor'].lower().replace(' ', '-')}",
            })

    assert len(cases) == 36, len(cases)
    assert {actor: sum(case["actor"] == actor for case in cases) for actor in probes} == {
        "LR": 12, "Nannu": 12, "Dan Sparks": 12,
    }
    expanded = [
        {"arm": arm, **ARMS[arm], **case,
         "attempt_key": f"{arm}-{case['isolated_attempt_key']}"}
        for arm in ARMS for case in cases
    ]
    output = {
        "purpose": "focal product-path coreference harness plan; not executed",
        "source_calendar": "../calendario-P-provisional.csv",
        "calendar_is_frozen": False,
        "physical_measurement": False,
        "arms": ARMS,
        "case_count_per_arm": 36,
        "isolated_attempt_count": len(expanded),
        "case_count_by_actor_per_arm": {actor: 12 for actor in probes},
        "fresh_database_or_snapshot_per_attempt": True,
        "mock_limit": "A local HTTP double can validate request projection, selected ID and application persistence only. It cannot establish that Qwen resolves these references correctly.",
        "cases": expanded,
    }
    OUT.write_text(json.dumps(output, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"wrote {len(expanded)} isolated attempt plans to {OUT}")


if __name__ == "__main__":
    main()
