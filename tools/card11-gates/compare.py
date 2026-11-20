#!/usr/bin/env python3
"""Compare ordinary CARD11 choices and raw identity traces from three engines."""

import argparse
from collections import Counter
import gzip
import json
from pathlib import Path
import re
import sys
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
from compare_damage_scenarios import differences, sha

FIXTURE = ROOT / "fixtures/card11/negation-gates.json"
ENGINES = ("xmage", "forge")
NEGATION = "Force of Negation"


def load(path):
    return json.loads(path.read_text())


def project_rust(recording, evidence, active, caster):
    rows = recording["checkpoints"]
    roles = {active: "active", caster: "caster"}
    order = (0, 1) if active == "One" else (1, 0)
    checkpoints = {}
    steps = evidence["checkpoints"]
    for name, index in sorted(steps.items(), key=lambda item: item[1]):
        views = rows[index]["observations"]
        view, other = views
        state = view["state"]
        for field in ("stack", "mana", "turn", "resolving"):
            assert view[field] == other[field], (name, field)
        assert view["resolving"] is None
        for field in ("public_objects", "life", "library_sizes", "hand_sizes"):
            assert state[field] == other["state"][field], (name, field)
        for seat in order:
            for card in views[seat]["state"]["own_hand"]:
                assert card["id"] not in state_ids(views[1 - seat]["state"]["own_hand"])
                assert str(card["id"]) not in views[1 - seat]["characteristics"]
        public = {obj["id"]: obj for obj in state["public_objects"]}
        stack_ids = {item["object"] for item in view["stack"]}
        stack = []
        for item in view["stack"]:
            object_id = item["object"]
            kind = item["kind"]
            variant, details = next(iter(kind.items())) if isinstance(kind, dict) else (kind, {})
            row = {"id": object_id, "controller": roles[item["controller"]], "targets": []}
            if variant in ("TriggeredAbility", "TargetedAbility"):
                row.update({
                    "kind": "triggered" if variant == "TriggeredAbility" else "activated",
                    "card": details["source_card"], "source_id": details["source"],
                })
            else:
                obj = public[object_id]
                types = view["characteristics"][str(object_id)]["types"]
                assert types == other["characteristics"][str(object_id)]["types"]
                row.update({
                    "kind": "copy" if obj.get("spell_copy") else "spell",
                    "card": obj["card"], "owner": roles[obj["owner"]], "card_id": object_id, "types": types,
                })
            if target := details.get("target"):
                if "Player" in target:
                    row["targets"].append({"player": roles[target["Player"]]})
                else:
                    target_id = target["Object"]
                    row["targets"].append({"stack" if target_id in stack_ids else "zone": target_id})
            stack.append(row)

        zones = []
        cards = [obj for obj in public.values() if obj["zone"] != "Stack"]
        cards.extend(card for seat in order for card in views[seat]["state"]["own_hand"])
        for obj in cards:
            row = {field: obj[field] for field in ("id", "card", "zone")}
            row.update(owner=roles[obj["owner"]], copy=obj.get("spell_copy", False))
            if obj["zone"] == "Battlefield":
                row.update(controller=roles[obj["controller"]], tapped=obj["tapped"])
            zones.append(row)
        checkpoints[name] = {
            "stack": stack, "zones": zones,
            "life": [state["life"][seat] for seat in order],
            "mana": [view["mana"][seat] for seat in order],
            "library_sizes": [state["library_sizes"][seat] for seat in order],
        }

    prompt = evidence["cast"]
    index = steps["before_cast"]
    decision = recording["case"]["decisions"][index]
    assert prompt["actor"] == decision["actor"] == caster
    assert rows[index]["observations"][order[1]]["state"]["priority"] == caster
    assert prompt["cost"] == {"required": [0, 2, 0, 0, 0, 0], "generic": 1}
    targets = sorted(target["Object"] for target in prompt["targets"])
    pitch = (prompt["alternative"] or {}).get("ExileCard")
    if pitch is not None:
        assert prompt in rows[index]["cast_prompts"]
        assert pitch["life"] == 0
    action = decision["action"]
    answer = rows[steps["after_cast"]]["observations"][order[1]]["stack"][-1]
    if "CastAlternative" in action:
        announced = action["CastAlternative"]
        paid = answer["cost_choice"]["Alternative"]
        assert announced["alternative"] == paid["payment"]
        mode, spent, life_paid = "pitch", [0] * 6, paid["life_paid"]
        pitched_card = paid["payment"]["ExileCard"]["card"]
        assert pitched_card in pitch["candidates"]
    else:
        announced = action["PayWithManaAbilities"]["action"]["Cast"]
        mode, spent, life_paid, pitched_card = "mana", announced["payment"], 0, None
        assert "cost_choice" not in answer
    assert prompt["spell"] == announced["spell"]
    target = announced["target"]["Object"]
    assert target in targets
    assert answer["kind"]["Targeted"]["target"] == announced["target"]
    return {
        "checkpoints": checkpoints,
        "choices": {
            "printed_cost": "{1}{U}{U}", "targets": targets,
            "pitch_candidates": pitch["candidates"] if pitch is not None else [],
        },
        "payment": {"mode": mode, "mana_spent": spent, "life_paid": life_paid,
                    "target": target, "pitched_card": pitched_card},
    }


def state_ids(cards):
    return {card["id"] for card in cards}


class Identities:
    """Match first sightings, then keep every exact identity for the rest of the case."""

    def __init__(self):
        self.labels = {}
        self.counts = Counter()

    def remember(self, raw_id, *label_parts):
        if raw_id not in self.labels:
            prefix = "/".join(label_parts)
            self.counts[prefix] += 1
            self.labels[raw_id] = f"{prefix}#{self.counts[prefix]}"

    def label(self, raw_id):
        return self.labels[raw_id]


def normalize(trace):
    stack_ids, zone_ids = Identities(), Identities()
    result = {"checkpoints": {}}
    for step, checkpoint in trace["checkpoints"].items():
        for obj in checkpoint["zones"]:
            zone_ids.remember(obj["id"], obj["owner"], obj["zone"], obj["card"])
        for item in checkpoint["stack"]:
            stack_ids.remember(item["id"], item["controller"], item["kind"], item["card"])
            if "card_id" in item:
                zone_ids.remember(item["card_id"], item["owner"], "Stack", item["card"])

        stack = []
        for item in checkpoint["stack"]:
            row = {field: item[field] for field in ("card", "controller", "kind")}
            row["id"] = stack_ids.label(item["id"])
            if "card_id" in item:
                row.update(owner=item["owner"], card_id=zone_ids.label(item["card_id"]),
                           types=sorted(t.lower() for t in item["types"]))
            row["targets"] = [
                {"stack": stack_ids.label(t["stack"])} if "stack" in t else
                {"zone": zone_ids.label(t["zone"])} if "zone" in t else t
                for t in item["targets"]
            ]
            stack.append(row)

        zones = []
        for obj in checkpoint["zones"]:
            row = {field: value for field, value in obj.items() if field not in ("id", "physical_id")}
            row["id"] = zone_ids.label(obj["id"])
            zones.append(row)
        result["checkpoints"][step] = {
            "stack": stack, "zones": sorted(zones, key=lambda obj: obj["id"]),
            **{field: checkpoint[field] for field in ("life", "mana", "library_sizes")},
        }

    choices = trace["choices"]
    result["choices"] = {
        "printed_cost": choices["printed_cost"],
        "targets": sorted(stack_ids.label(target) for target in choices["targets"]),
        "pitch_candidates": sorted(zone_ids.label(card) for card in choices["pitch_candidates"]),
    }
    if "targets_at_announcement" in choices:
        announced = sorted(stack_ids.label(t) for t in choices["targets_at_announcement"])
        if announced != result["choices"]["targets"]:
            result["choices"]["targets_at_announcement"] = announced
    if "payment" in trace:
        payment = trace["payment"]
        result["payment"] = {
            **payment,
            "target": stack_ids.label(payment["target"]),
            "pitched_card": zone_ids.label(payment["pitched_card"]) if payment["pitched_card"] is not None else None,
        }
    if "blocked" in trace:
        result["blocked"] = trace["blocked"]
    return result


def inspect_transfers(trace, case):
    """Verify new zone identities and native physical lineage where the engine exposes it."""
    checks = [
        (NEGATION, "caster", "initial", "Hand", "after_cast", "Stack"),
        (NEGATION, "caster", "after_cast", "Stack", "after_negation", "Graveyard"),
    ]
    checks.extend({
        "copy-cessation": [
            ("Hydroblast", "caster", "initial", "Hand", "after_cast", "Exile"),
            ("Mishra's Bauble", "active", "before_cast", "Stack", "after_original", "Graveyard"),
            ("Consign to Memory", "caster", "before_cast", "Stack", "after_original", "Graveyard"),
        ],
        "excluded-targets": [
            ("Mishra's Bauble", "active", "initial", "Battlefield", "before_cast", "Graveyard"),
            ("Ponder", "caster", "initial", "Hand", "after_cast", "Exile"),
            ("Lightning Bolt", "active", "before_cast", "Stack", "after_negation", "Exile"),
        ],
        "live-stack-type": [
            ("Stack Lens", "caster", "initial", "Battlefield", "after_type_change", "Graveyard"),
            ("Abrade", "active", "after_reply", "Stack", "after_type_change", "Graveyard"),
        ],
    }[case])
    checkpoints = trace["checkpoints"]

    def objects(step, zone, card, owner):
        if step not in checkpoints:
            return []
        if zone == "Stack":
            return [o for o in checkpoints[step]["stack"]
                    if o["kind"] == "spell" and o["card"] == card and o["owner"] == owner]
        return [o for o in checkpoints[step]["zones"]
                if o["zone"] == zone and o["card"] == card and o["owner"] == owner and not o["copy"]]

    transfers = {}
    for card, owner, start, origin, end, destination in checks:
        source, moved = objects(start, origin, card, owner), objects(end, destination, card, owner)
        key = f"{card} {origin} to {destination}"
        if len(source) != 1 or len(moved) != 1:
            transfers[key] = False
        else:
            first, second = source[0], moved[0]
            transfers[key] = (first.get("card_id", first["id"]) != second.get("card_id", second["id"])
                              and first.get("physical_id") == second.get("physical_id"))
    return transfers


def receipt_for(runs, names):
    version = (runs["rust"] / "project.revision").read_text().strip()
    sources = [
        FIXTURE, ROOT / "data/reference-engines.json", ROOT / "Cargo.lock",
        *sorted(p for p in Path(__file__).parent.rglob("*") if p.suffix in (".py", ".sh", ".java")),
        *(ROOT / "crates/mtg-runner" / p for p in (
            "src/session/q02_counter_tests.rs", "src/session/q02_negation_gates.rs",
            "tests/support/card11_stack_lens.rs", "examples/verify_card11_live_type.rs",
        )),
    ]
    receipt = {
        "scope": "CARD11 spell-copy cessation, excluded targets and live stack type revalidation",
        "checkout_commit_at_execution": version,
        "sources_sha256": {str(path.relative_to(ROOT)): sha(path) for path in sources},
        "oracle_id": "ac2173f9-f223-440a-9231-fd98762bdc6f",
        "oracle_snapshot_sha256": sha(ROOT / "data/oracle/oracle-cards-20261114220204.jsonl.gz"),
        "rules_snapshot_sha256": sha(ROOT / "data/rules/MagicCompRules-20261106.txt"),
        "isolation": "Git-common exclusive serial build lock, offline build trees and headless in-process choices",
        "runs": {},
    }
    pins = load(ROOT / "data/reference-engines.json")
    for engine, run in runs.items():
        assert (run / "exit").read_text().strip() == "0", engine
        assert (run / "project.revision").read_text().strip() == version, engine
        assert sha(run / "input.json") == sha(FIXTURE), engine
        acquired, released = (run / "build-lock.log").read_text().splitlines()
        assert acquired.startswith("Acquired:") and released.startswith("Released:"), engine
        row = {
            "artifact_directory": str(run.resolve()),
            "lock": [acquired, released],
            "files_sha256": {str(path.relative_to(run)): sha(path)
                             for path in sorted(run.rglob("*")) if path.is_file()},
        }
        receipt["runs"][engine] = row
        if engine == "rust":
            for line in (run / "sources.sha256").read_text().splitlines():
                digest, path = line.split("  ")
                assert receipt["sources_sha256"][path] == digest, path
            filenames = sorted(f"card11-{name}-{seat}-human-play.json" for name in names for seat in ("One", "Two"))
            assert (run / "verify.log").read_text().splitlines() == [
                line for name in filenames for line in (f"Verifying {name}", "Rules replay verified")
            ]
            assert sorted(path.name for path in (run / "recordings").glob("*.json")) == filenames
            row.update({
                "rustc": (run / "rustc.version").read_text().splitlines(),
                "cargo": (run / "cargo.version").read_text().strip(),
                "verifiers_sha256": (run / "verifiers.sha256").read_text().splitlines(),
                "tests_passed": {p.name: sum(map(int, re.findall(r"test result: ok\. (\d+) passed; 0 failed;",
                                                              p.read_text())))
                                 for p in sorted(run.glob("*-tests.log"))},
                "recordings": {},
            })
            assert all(row["tests_passed"].values())
        else:
            assert (run / "revision").read_text().strip() == pins[engine]["revision"], engine
            adapter = Path(__file__).parent / engine / "MagicAiNegationGatesTest.java"
            assert (run / "adapter.sha256").read_text().strip() == sha(adapter), engine
            junit = ET.parse(run / "junit.xml").getroot()
            totals = {field: int(junit.attrib[field]) for field in ("tests", "failures", "errors", "skipped")}
            assert totals == {"tests": len(names), "failures": 0, "errors": 0, "skipped": 0}, (engine, totals)
            assert junit.find("./properties/property[@name='java.awt.headless']").get("value") == "true", engine
            assert {path.stem for path in (run / "projection").glob("*.json")} == set(names), engine
            row.update({
                "revision": pins[engine]["revision"],
                "java": (run / "java.version").read_text().splitlines(),
                "maven": (run / "maven.version").read_text().splitlines()[0],
                "source_archive_sha256": (run / "archive.sha256").read_text().strip(),
                "card_sources_sha256": (run / "card-sources.sha256").read_text().splitlines(),
                "adapter_classes_sha256": (run / "classes.sha256").read_text().splitlines(),
                "junit": totals,
            })
    return receipt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("rust", *ENGINES, "output"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    names = [case["name"] for case in load(FIXTURE)]
    runs = {engine: getattr(args, engine) for engine in ("rust", *ENGINES)}
    receipt = receipt_for(runs, names)
    raw, comparison = {}, {}
    for name in names:
        traces = {}
        for active, caster in (("One", "Two"), ("Two", "One")):
            stem = f"card11-{name}-{active}"
            evidence = load(args.rust / "steps" / f"{stem}.json")
            path = args.rust / "recordings" / f"{stem}-human-play.json"
            record = load(path)
            assert record["case"]["name"] == path.stem
            assert record["case"]["setup"]["active"] == active
            assert record["case"]["source"]["engine"] == "Magic_AI development human/bot session"
            traces[f"rust-{caster}"] = project_rust(record, evidence, active, caster)
            assert all("Winner" in view["progress"] or view["progress"] == "Draw"
                       for view in record["checkpoints"][-1]["observations"])
            receipt["runs"]["rust"]["recordings"][path.name] = {
                "negation_seat": caster,
                **{field: record[field] for field in ("schema", "engine_source_hash", "content_hash")},
                "checkpoints": len(record["checkpoints"]),
                "compared_steps": evidence["checkpoints"],
            }
        traces.update({engine: load(runs[engine] / "projection" / f"{name}.json") for engine in ENGINES})
        raw[name] = traces
        projections = {engine: normalize(trace) for engine, trace in traces.items()}
        for engine, projection in projections.items():
            projection["zone_transfers"] = inspect_transfers(traces[engine], name)
        expected = projections.pop("rust-One")
        assert all(expected["zone_transfers"].values()), name
        case = {
            "choices": expected["choices"],
            "payment": expected["payment"],
            "stack_by_checkpoint": {step: [item["id"] for item in row["stack"]]
                                    for step, row in expected["checkpoints"].items()},
            "zone_transfers": expected["zone_transfers"],
            "differences": {engine: differences(actual, expected) for engine, actual in projections.items()},
        }
        if blocked := {engine: trace["blocked"] for engine, trace in traces.items() if "blocked" in trace}:
            case["blocked"] = blocked
        comparison[name] = case
        print(name, {engine: len(diff) for engine, diff in case["differences"].items()})

    args.output.mkdir()
    projection = args.output / "comparison.json"
    projection.write_text(json.dumps(comparison, indent=2) + "\n")
    raw_path = args.output / "raw.json.gz"
    raw_path.write_bytes(gzip.compress(json.dumps(raw, separators=(",", ":")).encode(), mtime=0))
    receipt["comparison_sha256"] = sha(projection)
    receipt["raw_sha256"] = sha(raw_path)
    (args.output / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    return int(any(diff for case in comparison.values() for diff in case["differences"].values()))


if __name__ == "__main__":
    raise SystemExit(main())
