#!/usr/bin/env python3
"""Compare CARD11 Session choices and checkpoints against the pinned native runs."""

import argparse
import json
from pathlib import Path
import re
import sys
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
from compare_damage_scenarios import differences, sha

FIXTURE = ROOT / "fixtures/card11/negation-windows.json"
SEATS = ("One", "Two")
ENGINES = ("xmage", "forge")
ZERO = [0] * 6
PRINTED_PAYMENT = [0, 2, 0, 1, 0, 0]


def load(path):
    return json.loads(path.read_text())


def checkpoint(record, index, active):
    observations = record["checkpoints"][index]["observations"]
    view, other = observations
    state = view["state"]
    public = state["public_objects"]
    for field in ("stack", "mana", "turn", "uncounterable_players"):
        assert view.get(field) == other.get(field), (index, field)
    for field in ("life", "library_sizes", "public_objects"):
        assert state[field] == other["state"][field], (index, field)
    cards = {card["id"]: card["card"] for card in public}
    order = (0, 1) if active == "One" else (1, 0)
    return {
        "stack": [cards[spell["object"]] for spell in view["stack"]],
        "life": [state["life"][seat] for seat in order],
        "mana": [view["mana"][seat] for seat in order],
        "hand": [sorted(card["card"] for card in observations[seat]["state"]["own_hand"]) for seat in order],
        **{
            zone.lower(): [
                sorted(card["card"] for card in public if card["zone"] == zone and card["owner"] == SEATS[seat])
                for seat in order
            ]
            for zone in ("Graveyard", "Exile")
        },
        "battlefield": [
            sorted(f"{card['card']}|{str(card['tapped']).lower()}" for card in public
                   if card["zone"] == "Battlefield" and card["controller"] == SEATS[seat])
            for seat in order
        ],
        "library_sizes": [state["library_sizes"][seat] for seat in order],
    }


def project_rust(record, choices, spec, active, caster):
    rows = record["checkpoints"]
    decisions = record["case"]["decisions"]
    index, prompt, funding = (choices[field] for field in ("checkpoint", "cast", "funding"))
    assert prompt in rows[index]["cast_prompts"]
    before = rows[index]["observations"][SEATS.index(caster)]
    hand = {card["id"]: card["card"] for card in before["state"]["own_hand"]}
    assert before["turn"]["active"] == active
    assert before["state"]["priority"] == prompt["actor"] == funding["actor"] == decisions[index]["actor"] == caster
    assert prompt["available"] == ZERO and not prompt["mana_payable"]
    cost = funding["cost"]
    assert cost == prompt["cost"] == {"generic": 1, "required": [0, 2, 0, 0, 0, 0]}
    assert funding["available"] == PRINTED_PAYMENT
    printed_cost = f"{{{cost['generic']}}}" + "{U}" * cost["required"][1]
    pitch = prompt["alternative"]["ExileCard"]
    assert pitch["life"] == 0 and "alternative_mana" not in prompt
    stack = {card["id"]: card["card"] for card in before["state"]["public_objects"] if card["zone"] == "Stack"}
    targets = sorted(stack[target["Object"]] for target in prompt["targets"])
    protected = active in before.get("uncounterable_players", [])
    assert protected == spec["veil"]

    action = decisions[index]["action"]
    spell = rows[index + 1]["observations"][SEATS.index(caster)]["stack"][-1]
    assert spell["controller"] == caster
    if "CastAlternative" in action:
        announced = action["CastAlternative"]
        assert spell["cost_choice"]["Alternative"]["payment"] == announced["alternative"]
        pitch_id = announced["alternative"]["ExileCard"]["card"]
        assert pitch_id in pitch["candidates"]
        mode, spent, pitched_card = "pitch", ZERO, hand[pitch_id]
        life_paid = spell["cost_choice"]["Alternative"]["life_paid"]
    else:
        announced = action["PayWithManaAbilities"]["action"]["Cast"]
        assert spell.get("cost_choice") is None
        mode, spent, pitched_card = "mana", announced["payment"], None
        assert spent == PRINTED_PAYMENT
        life_paid = 0
    assert mode == spec["payment"]
    assert prompt["spell"] == announced["spell"] and hand[prompt["spell"]] == "Force of Negation"
    target = spell["kind"]["Targeted"]["target"]
    assert target == announced["target"] and target in prompt["targets"]
    after_negation = index + 3
    final = after_negation + 2 if protected else after_negation
    assert all(row["action"] == "Pass" for row in decisions[index + 1:final])
    assert all(row["resolution_prompt"] is None for row in rows[index:final + 1])
    return {
        "before_cast": checkpoint(record, index, active),
        "choices": {
            "printed_cost": printed_cost,
            "modes": ["mana", "pitch"],
            "pitch_candidates": sorted(hand[card] for card in pitch["candidates"]),
            "targets": targets,
            "protected": protected,
        },
        "payment": {
            "mode": mode, "mana_spent": spent, "life_paid": life_paid,
            "target": stack[target["Object"]], "pitched_card": pitched_card,
        },
        "after_cast": checkpoint(record, index + 1, active),
        "after_negation": checkpoint(record, after_negation, active),
        "final": checkpoint(record, final, active),
    }


def compare_runs(runs):
    specs = load(FIXTURE)
    names = {spec["name"] for spec in specs}
    assert len(specs) == len(names) == 2
    (base,) = (runs["rust"] / "project.revision").read_text().splitlines()
    sources = [
        FIXTURE, ROOT / "data/reference-engines.json", ROOT / "Cargo.lock",
        *sorted(path for path in (ROOT / "tools/card11").rglob("*")
                if path.suffix in (".py", ".sh", ".java")),
        *(ROOT / "crates/mtg-runner/src/session" / f"q02_{name}.rs" for name in ("counter_tests", "negation_windows")),
    ]
    receipt = {
        "scope": "CARD11 printed payment on the opponent's turn and pitch against a spell protected by Veil",
        "checkout_commit_at_execution": base,
        "sources_sha256": {str(path.relative_to(ROOT)): sha(path) for path in sources},
        "oracle_id": "ac2173f9-f223-440a-9231-fd98762bdc6f",
        "oracle_snapshot_sha256": sha(ROOT / "data/oracle/oracle-cards-20261114220204.jsonl.gz"),
        "rules_snapshot_sha256": sha(ROOT / "data/rules/MagicCompRules-20261106.txt"),
        "isolation": "Git-common exclusive serial BUILD lock, isolated offline build trees, headless AWT and no host display or input",
        "runs": {},
    }
    pins = load(ROOT / "data/reference-engines.json")
    for engine, run in runs.items():
        assert (run / "exit").read_text().strip() == "0", engine
        assert (run / "project.revision").read_text().strip() == base, engine
        assert sha(run / "input.json") == sha(FIXTURE), engine
        acquired, released = (run / "build-lock.log").read_text().splitlines()
        assert acquired.startswith("Acquired:") and released.startswith("Released:"), engine
        row = {
            "artifact_directory": str(run.resolve()),
            "build_lock": [acquired, released],
            "log_sha256": {path.name: sha(path) for path in sorted(run.glob("*.log"))},
        }
        receipt["runs"][engine] = row
        if engine == "rust":
            for line in (run / "sources.sha256").read_text().splitlines():
                digest, path = line.split("  ")
                assert receipt["sources_sha256"][path] == digest, path
            row["rustc"] = (run / "rustc.version").read_text().splitlines()
            row["cargo"] = (run / "cargo.version").read_text().strip()
            row["runner_sha256"] = (run / "runner.sha256").read_text().strip()
            row["tests_passed"] = {}
            for suite in ("runner", "card", "replay"):
                log = (run / f"{suite}-tests.log").read_text()
                counts = re.findall(r"test result: ok\. (\d+) passed; 0 failed;", log)
                assert counts, suite
                row["tests_passed"][suite] = sum(map(int, counts))
            assert "printed_negation_opponent_turn_windows ... ok" in (run / "runner-tests.log").read_text()
            recordings = sorted(f"card11-{name}-{seat}-human-play.json" for name in names for seat in SEATS)
            assert (run / "verify.log").read_text().splitlines() == [
                line for name in recordings for line in (f"Verifying {name}", "Rules replay verified")
            ]
            row["recordings"] = {}
        else:
            assert (run / "revision").read_text().strip() == pins[engine]["revision"], engine
            adapter = ROOT / f"tools/card11/{engine}/MagicAiNegationWindowsTest.java"
            assert (run / "adapter.sha256").read_text().strip() == sha(adapter), engine
            junit = ET.parse(run / "junit.xml").getroot()
            totals = {field: int(junit.attrib[field]) for field in ("tests", "failures", "errors", "skipped")}
            assert totals == {"tests": len(specs), "failures": 0, "errors": 0, "skipped": 0}, (engine, totals)
            assert junit.find("./properties/property[@name='java.awt.headless']").get("value") == "true", engine
            assert {path.stem for path in (run / "projection").glob("*.json")} == names, engine
            row.update({
                "revision": pins[engine]["revision"],
                "java": (run / "java.version").read_text().splitlines(),
                "maven": (run / "maven.version").read_text().splitlines()[0],
                "source_archive_sha256": (run / "archive.sha256").read_text().strip(),
                "card_sources_sha256": (run / "card-sources.sha256").read_text().splitlines(),
                "adapter_classes_sha256": (run / "classes.sha256").read_text().splitlines(),
                "junit": totals,
                "junit_sha256": sha(run / "junit.xml"),
                "projections_sha256": {name: sha(run / "projection" / f"{name}.json") for name in sorted(names)},
            })

    comparison = {}
    rust = runs["rust"]
    for spec in specs:
        name = spec["name"]
        projections = {}
        for active, caster in (SEATS, SEATS[::-1]):
            stem = f"card11-{name}-{active}"
            path = rust / "recordings" / f"{stem}-human-play.json"
            choices = rust / "choices" / f"{stem}.json"
            record = load(path)
            assert record["case"]["setup"]["active"] == active and record["case"]["name"] == path.stem
            assert record["case"]["source"]["engine"] == "Magic_AI development human/bot session"
            projections[f"rust-{caster}"] = project_rust(record, load(choices), spec, active, caster)
            receipt["runs"]["rust"]["recordings"][path.name] = {
                "sha256": sha(path), "choices_sha256": sha(choices), "negation_seat": caster,
                **{field: record[field] for field in ("schema", "engine_source_hash", "content_hash")},
                "checkpoints": len(record["checkpoints"]),
            }
        projections.update({engine: load(runs[engine] / "projection" / f"{name}.json") for engine in ENGINES})
        expected = projections.pop("rust-One")
        comparison[name] = {
            "projection": expected,
            "differences": {engine: differences(actual, expected) for engine, actual in projections.items()},
        }
    return comparison, receipt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("rust", *ENGINES, "output"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    comparison, receipt = compare_runs({engine: getattr(args, engine) for engine in ("rust", *ENGINES)})
    args.output.mkdir()
    projection = args.output / "comparison.json"
    projection.write_text(json.dumps(comparison, indent=2) + "\n")
    receipt["comparison_sha256"] = sha(projection)
    (args.output / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    for name, case in comparison.items():
        print(name, {engine: len(diff) for engine, diff in case["differences"].items()})
    return int(any(diff for case in comparison.values() for diff in case["differences"].values()))


if __name__ == "__main__":
    raise SystemExit(main())
