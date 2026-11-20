#!/usr/bin/env python3
"""Join verified Rust Session recordings with freshly executed pinned native projections."""

import argparse
import json
from pathlib import Path
import re
import sys
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
from compare_damage_scenarios import differences, sha

FIXTURES = ROOT / "fixtures/card07"
ENGINES = ("xmage", "forge")
SEATS = ("One", "Two")
ZERO = [0] * 6
BLUE = [0, 1, 0, 0, 0, 0]
COLOR_SYMBOLS = dict(zip(("White", "Blue", "Black", "Red", "Green"), "WUBRG"))


def load(path):
    return json.loads(path.read_text())


def checkpoint(record, index):
    observations = record["checkpoints"][index]["observations"]
    payer = record["case"]["setup"]["active"]
    order = (SEATS.index(payer), 1 - SEATS.index(payer))
    view = observations[0]
    state = view["state"]
    assert observations[1]["stack"] == view["stack"]
    assert observations[1]["state"]["public_objects"] == state["public_objects"]
    assert observations[1]["mana"] == view["mana"]
    cards = {o["id"]: o["card"] for o in state["public_objects"]}
    return {
        "stack": [cards[spell["object"]] for spell in view["stack"]],
        "life": [state["life"][i] for i in order],
        "blue_mana": [view["mana"][i][1] for i in order],
        "hand": [sorted(o["card"] for o in observations[i]["state"]["own_hand"]) for i in order],
        "graveyard": [
            sorted(o["card"] for o in state["public_objects"] if o["zone"] == "Graveyard" and o["owner"] == SEATS[i])
            for i in order
        ],
        "battlefield": [
            sorted(
                o["card"] + "|" + str(o["tapped"]).lower()
                for o in state["public_objects"]
                if o["zone"] == "Battlefield" and o["controller"] == SEATS[i]
            )
            for i in order
        ],
    }


def project_tax(record, index, target, pay):
    payer = record["case"]["setup"]["active"]
    row = record["checkpoints"][index]
    prompt = row["resolution_prompt"]["PayMana"]
    assert prompt["actor"] == payer and prompt["available"] == ZERO
    assert prompt["target"] == target
    view = row["observations"][SEATS.index(payer)]
    (taxed,) = [o for o in view["state"]["public_objects"] if o["id"] == target]
    assert taxed["controller"] == payer
    (source,) = prompt["mana_sources"]
    assert source["actor"] == payer and source["choices"] == ["Blue"]
    assert record["case"]["setup"]["objects"][source["source"] - 1]["card"] == "Island"
    decision = record["case"]["decisions"][index]
    assert decision["actor"] == payer
    action = decision["action"]
    if pay:
        funding = action["PayWithManaAbilities"]
        assert funding["abilities"] == [{"source": source["source"], "mana": "Blue"}]
        action = funding["action"]
    assert action == {"Resolve": {"choice": {"PayMana": {"payment": BLUE if pay else None}}}}
    return {
        "actor": "payer",
        "target": taxed["card"],
        "generic": prompt["cost"]["generic"],
        "protected": payer in view.get("uncounterable_players", []),
        "paid": pay,
    }


def project(record, spec):
    case = record["case"]
    decisions = case["decisions"]
    checkpoints = record["checkpoints"]
    payer = case["setup"]["active"]
    caster = SEATS[1 - SEATS.index(payer)]
    response = spec["response"]
    pay = spec["pay"]

    alternative = decisions[3]["action"]["CastAlternative"]
    assert decisions[3]["actor"] == caster
    land_id = alternative["alternative"]["ReturnLand"]["land"]
    assert decisions[2]["action"] == {"TapLand": {"source": land_id, "mana": "Blue"}}
    (prompt,) = [p for p in checkpoints[3]["cast_prompts"] if p["spell"] == alternative["spell"]]
    assert prompt["actor"] == caster and prompt["targets"] == [alternative["target"]]
    land = case["setup"]["objects"][land_id - 1]
    assert land["card"] == spec["land"] and land["owner"] == caster
    view = checkpoints[4]["observations"][SEATS.index(caster)]
    (returned,) = [o for o in view["state"]["own_hand"] if o["card"] == land["card"]]
    assert returned["id"] != land_id
    result = {
        "before_cast": checkpoint(record, 3),
        "eligible_return": [
            case["setup"]["objects"][i - 1]["card"] for i in prompt["alternative"]["ReturnLand"]["candidates"]
        ],
        "new_hand_identity": True,
        "after_cast": checkpoint(record, 4),
    }
    index = 4
    if response is not None:
        result["response"] = checkpoint(record, 6)
        result["after_response"] = checkpoint(record, 8)
        index = 8
    if response != "counter-daze":
        assert all(d["action"] == "Pass" for d in decisions[index:index + 2])
        index += 2

    windows = [i for i, c in enumerate(checkpoints) if c["resolution_prompt"]]
    if pay is not None:
        assert windows == [index]
        result["tax"] = project_tax(record, index, alternative["target"]["Object"], pay)
        index += 1
    else:
        assert not windows
    result["after_daze"] = checkpoint(record, index)
    if result["after_daze"]["stack"]:
        assert result["after_daze"]["stack"] == ["Lightning Bolt"]
        assert all(d["action"] == "Pass" for d in decisions[index:index + 2])
        index += 2
    result["final"] = checkpoint(record, index)
    return result


def gate_cast(record, choices, spell):
    index = choices["checkpoint"]
    prompt = choices["cast"]
    decision = record["case"]["decisions"][index]
    cast = decision["action"]["PayWithManaAbilities"]["action"]["Cast"]
    assert prompt["actor"] == decision["actor"] and prompt["spell"] == cast["spell"]
    assert record["case"]["setup"]["objects"][cast["spell"] - 1]["card"] == spell
    assert cast["target"] in prompt["targets"]
    return index, cast


def project_consign(record, choices):
    index, cast = gate_cast(record, choices, "Consign to Memory")
    rows = record["checkpoints"]
    view = rows[index]["observations"][0]
    stack_cards = {o["id"]: o["card"] for o in view["state"]["public_objects"] if o["zone"] == "Stack"}
    daze = view["stack"][-1]
    assert stack_cards[daze["object"]] == "Daze"
    target = rows[index + 1]["observations"][0]["stack"][-1]["kind"]["ReplicatedTargeted"]
    assert target["target"] == cast["target"] and target["replicate_count"] == 0
    assert all(d["action"] == "Pass" for d in record["case"]["decisions"][index + 1:index + 5])
    return {
        "before_consign": checkpoint(record, index),
        "stack_colors": {
            name: "".join(COLOR_SYMBOLS[c] for c in view["characteristics"][str(id_)]["colors"])
            for id_, name in stack_cards.items()
        },
        "daze_target": stack_cards[daze["kind"]["Targeted"]["target"]["Object"]],
        "consign_targets": sorted(stack_cards[t["Object"]] for t in choices["cast"]["targets"]),
        "daze_legal": {"Object": daze["object"]} in choices["cast"]["targets"],
        "consign_target": stack_cards[target["target"]["Object"]],
        "after_consign_cast": checkpoint(record, index + 1),
        "after_consign": checkpoint(record, index + 3),
        "tax_offered": any(row["resolution_prompt"] for row in rows[index + 1:index + 6]),
        "final": checkpoint(record, index + 5),
    }


def project_printed(record, choices, spec):
    index, cast = gate_cast(record, choices, "Daze")
    prompt = choices["cast"]
    funding = choices["funding"]
    assert funding["actor"] == prompt["actor"]
    assert funding["available"] == cast["payment"] and prompt["available"] == ZERO
    assert not prompt["mana_payable"]
    cost = funding["cost"]
    assert cost == prompt["cost"] and set(cost) == {"generic", "required"}
    locked_cost = f"{{{cost['generic']}}}" + "".join(
        f"{{{symbol}}}" * count for symbol, count in zip("WUBRGC", cost["required"])
    )
    view = record["checkpoints"][index + 1]["observations"][0]
    spell = view["stack"][-1]
    target = spell["kind"]["Targeted"]["target"]
    assert spell.get("cost_choice") is None and target == cast["target"]
    (target_card,) = [o["card"] for o in view["state"]["public_objects"] if o["id"] == target["Object"]]
    assert all(d["action"] == "Pass" for d in record["case"]["decisions"][index + 1:index + 3])
    return {
        "before_cast": checkpoint(record, index),
        "eligible_return": [
            record["case"]["setup"]["objects"][i - 1]["card"]
            for i in prompt["alternative"]["ReturnLand"]["candidates"]
        ],
        "locked_cost": locked_cost,
        "spent": cast["payment"],
        "daze_target": target_card,
        "after_cast": checkpoint(record, index + 1),
        "tax": project_tax(record, index + 3, target["Object"], spec["pay"]),
        "after_daze": checkpoint(record, index + 4),
        "final": checkpoint(record, index + 4),
    }


def rule_projection(engine, projection):
    colors = projection.get("stack_colors")
    if engine != "forge" or colors is None:
        return projection
    # Forge ColorSet.C enumerates COLORLESS, which represents a set with no colors.
    return {
        **projection,
        "stack_colors": {card: "" if symbols == "C" else symbols for card, symbols in colors.items()},
    }


def recording_path(run, name, seat):
    return run / "recordings" / f"card07-{name}-{seat}-human-play.json"


def lines(path):
    return path.read_text().splitlines()


def validate_run(run, base, fixture):
    assert lines(run / "exit") == ["0"], run
    assert lines(run / "project.revision") == [base], run
    assert sha(run / "input.json") == sha(fixture), run
    lock = lines(run / "build-lock.log")
    assert len(lock) == 2 and lock[0].startswith("Acquired:") and lock[1].startswith("Released:"), run
    return lock


def summarize_tests(run, filename):
    (passed,) = re.findall(r"test result: ok\. (\d+) passed; 0 failed;", (run / filename).read_text())
    return int(passed)


def compare_runs(rust, native, suite):
    gates = suite == "gates"
    fixture = FIXTURES / f"daze-{suite}.json"
    specs = load(fixture)
    names = [spec["name"] for spec in specs]
    assert len(set(names)) == len(names)
    (base,) = lines(rust / "project.revision")
    sources = [
        fixture,
        ROOT / "Cargo.lock",
        ROOT / "crates/mtg-runner/src/session/q02_counter_tests.rs",
        ROOT / "crates/mtg-runner/src/session/q02_daze_windows.rs",
        *sorted(p for p in (ROOT / "tools/card07").glob("*") if p.is_file()),
        *(ROOT / f"tools/card07/{engine}/MagicAiDazeWindowsTest.java" for engine in ENGINES),
    ]
    receipt = {
        "scope": (
            "CARD07 Consign spell color restriction and printed Daze payment"
            if gates else "CARD07 authored tapped-dual returns and resolution windows"
        ),
        "base_commit": base,
        "base_crates_tree": lines(rust / "base-crates.tree")[0],
        "sources_sha256": {str(path.relative_to(ROOT)): sha(path) for path in sources},
        "oracle_id": "70486bee-6ee7-41ea-b834-8caf4699302b",
        "oracle_snapshot_sha256": sha(ROOT / "data/oracle/oracle-cards-20261114220204.jsonl.gz"),
        "rules_snapshot_sha256": sha(ROOT / "data/rules/MagicCompRules-20261106.txt"),
        "isolation": (
            "Exclusive Git-common serial BUILD lock. Separate offline Cargo and Maven caches and build trees. "
            "Headless AWT with desktop display sockets and input absent."
        ),
        "rust": {
            "artifact_directory": str(rust),
            "build_lock": validate_run(rust, base, fixture),
            "rustc": lines(rust / "rustc.version"),
            "cargo": lines(rust / "cargo.version")[0],
            "runner_sha256": lines(rust / "runner.sha256")[0],
            "log_sha256": {p.name: sha(p) for p in sorted(rust.glob("*.log"))},
            "tests_passed": {name: summarize_tests(rust, name + ".log") for name in ("session", "daze", "countering")},
            "recordings": {},
        },
        "native": {},
    }
    recordings = sorted(recording_path(rust, name, seat).name for name in names for seat in SEATS)
    assert lines(rust / "verify.log") == [
        line for name in recordings for line in (f"Verifying {name}", "Rules replay verified")
    ]
    if gates:
        choices_dir = rust / "choices"
        choice_paths = [choices_dir / (name.removesuffix("-human-play.json") + ".json") for name in recordings]
        assert sorted(choices_dir.glob("*.json")) == choice_paths
        receipt["rust"]["choices_sha256"] = {path.name: sha(path) for path in choice_paths}
    pins = load(ROOT / "data/reference-engines.json")
    for engine, run in native.items():
        lock = validate_run(run, base, fixture)
        revision = pins[engine]["revision"]
        assert lines(run / "revision") == [revision], engine
        assert lines(run / "adapter.sha256") == [sha(ROOT / f"tools/card07/{engine}/MagicAiDazeWindowsTest.java")]
        junit = ET.parse(run / "junit.xml").getroot()
        totals = {field: int(junit.attrib[field]) for field in ("tests", "failures", "errors", "skipped")}
        assert totals == {"tests": len(specs), "failures": 0, "errors": 0, "skipped": 0}, (engine, totals)
        assert {p.stem for p in (run / "projection").glob("*.json")} == set(names)
        receipt["native"][engine] = {
            "artifact_directory": str(run),
            "revision": revision,
            "build_lock": lock,
            "java": lines(run / "java.version"),
            "maven": lines(run / "maven.version")[:1],
            "source_archive_sha256": lines(run / "archive.sha256")[0],
            "daze_source_sha256": lines(run / "daze-source.sha256")[0],
            "adapter_classes": lines(run / "classes.sha256"),
            "junit": totals,
            "junit_sha256": sha(run / "junit.xml"),
            "log_sha256": sha(run / "maven.log"),
            "projections_sha256": {name: sha(run / "projection" / (name + ".json")) for name in names},
        }
        if gates:
            receipt["native"][engine].update({
                f"{card}_source_sha256": lines(run / f"{card}-source.sha256")[0]
                for card in ("consign", "orb")
            })

    comparison = {}
    for spec in specs:
        name = spec["name"]
        projections = {}
        for seat in SEATS:
            path = recording_path(rust, name, seat)
            record = load(path)
            assert record["case"]["setup"]["active"] == seat
            assert record["case"]["name"] == path.stem
            assert record["case"]["source"]["engine"] == "Magic_AI development human/bot session"
            assert record["case"]["source"]["license"] == "Project-owned scenario"
            if gates:
                choices = load(choices_dir / (record["case"]["name"].removesuffix("-human-play") + ".json"))
                projection = (
                    project_consign(record, choices) if name == "consign-color"
                    else project_printed(record, choices, spec)
                )
            else:
                projection = project(record, spec)
            projections["rust-" + seat] = projection
            receipt["rust"]["recordings"][path.name] = {
                "sha256": sha(path),
                "schema": record["schema"],
                "engine_source_hash": record["engine_source_hash"],
                "content_hash": record["content_hash"],
                "decisions": len(record["case"]["decisions"]),
                "checkpoints": len(record["checkpoints"]),
            }
        projections.update({engine: load(run / "projection" / (name + ".json")) for engine, run in native.items()})
        expected = projections.pop("rust-One")
        comparison[name] = {
            "projection": expected,
            "differences": {engine: differences(expected, observed) for engine, observed in projections.items()},
        }
        if gates:
            comparison[name]["rules_differences"] = {
                engine: differences(expected, rule_projection(engine, observed))
                for engine, observed in projections.items()
            }
            unequal = {engine: projections[engine] for engine, diff in comparison[name]["differences"].items() if diff}
            if unequal:
                comparison[name]["observed"] = unequal
    return comparison, receipt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("rust", *ENGINES, "output"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--suite", choices=("windows", "gates"), default="windows")
    args = parser.parse_args()
    comparison, receipt = compare_runs(args.rust, {engine: getattr(args, engine) for engine in ENGINES}, args.suite)
    args.output.mkdir()
    comparison_file = args.output / "comparison.json"
    comparison_file.write_text(json.dumps(comparison, indent=2) + "\n")
    receipt["comparison_sha256"] = sha(comparison_file)
    (args.output / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    for name, case in comparison.items():
        print(name, {engine: len(diff) for engine, diff in case["differences"].items()})
        if "rules_differences" in case:
            print("  rule differences", {engine: len(diff) for engine, diff in case["rules_differences"].items()})
    return int(any(
        diff for case in comparison.values()
        for diff in case.get("rules_differences", case["differences"]).values()
    ))


if __name__ == "__main__":
    raise SystemExit(main())
