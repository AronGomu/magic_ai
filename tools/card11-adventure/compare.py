#!/usr/bin/env python3
"""Compare printed Adventure casting and resolution in both Rust seats and pinned engines."""

import argparse
import gzip
import hashlib
import json
from pathlib import Path
import xml.etree.ElementTree as ET


ROOT = Path(__file__).resolve().parents[2]
FIXTURE = ROOT / "fixtures/card11-adventure/windows.json"
ORACLE = ROOT / "data/oracle/oracle-cards-20261114220204.jsonl.gz"
KNIGHT = "Foulmire Knight"
ADVENTURE = "Profane Insight"
FORCE = "Force of Negation"
ZERO = [0] * 6
BLACK = [0, 0, 1, 0, 0, 0]
THREE_BLACK = [0, 0, 3, 0, 0, 0]


def load(path):
    return json.loads(path.read_text())


def only(iterable):
    [value] = iterable
    return value


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def recorded_sha(path):
    return path.read_text().split()[0]


def rust_point(record, index, active_index):
    checkpoint = record["checkpoints"][index]
    active, responder = (checkpoint["observations"][i] for i in (active_index, 1 - active_index))
    active_player, responder_player = (view["state"]["actor"] for view in (active, responder))
    for key in ("stack", "turn", "mana", "adventure_fronts", "adventure_permissions"):
        assert active.get(key) == responder.get(key), (index, key)
    for key in ("public_objects", "life", "hand_sizes", "library_sizes"):
        assert active["state"][key] == responder["state"][key], (index, key)
    public = active["state"]["public_objects"]
    for card in public:
        key = str(card["id"])
        assert active["characteristics"][key] == responder["characteristics"][key]
        assert active["mana_values"][key] == responder["mana_values"][key]
    for player, other in ((active, responder), (responder, active)):
        assert all(str(card["id"]) not in other["characteristics"] for card in player["state"]["own_hand"])
    card = only(c for c in public + active["state"]["own_hand"] if c["card"] in (KNIGHT, ADVENTURE))
    assert card["owner"] == active_player
    card_id = str(card["id"])
    current = active["characteristics"][card_id]
    assert current["name"] == card["card"]
    stack_names = {c["id"]: c["card"] for c in public if c["zone"] == "Stack"}
    assert active["mana"] == [ZERO, ZERO]

    def collect(zone, owner):
        return sorted(c["card"] for c in public if c["zone"] == zone and c["owner"] == owner)

    row = {
        "knight": {
            "name": current["name"],
            "zone": card["zone"],
            "mana_value": active["mana_values"][card_id],
            "black": "Black" in current["colors"],
            "creature": "Creature" in current["types"],
            "instant": "Instant" in current["types"],
            "subtypes": current["subtypes"],
        },
        "stack": [stack_names[item["object"]] for item in active["stack"]],
        "life": [active["state"]["life"][i] for i in (active_index, 1 - active_index)],
        "library_sizes": [active["state"]["library_sizes"][i] for i in (active_index, 1 - active_index)],
        "swamps_tapped": sum(c["zone"] == "Battlefield" and c["card"] == "Swamp" and c["tapped"] for c in public),
        "hands": [sorted(c["card"] for c in view["state"]["own_hand"]) for view in (active, responder)],
        "exile": [collect("Exile", owner) for owner in (active_player, responder_player)],
        "graveyards": [collect("Graveyard", owner) for owner in (active_player, responder_player)],
    }
    return row, card["id"], checkpoint, active


def rust_window(record, sidecar, active_index, countered):
    points = {}
    ids = {}
    captures = {}
    active_player = record["case"]["setup"]["active"]
    assert active_player == ("One", "Two")[active_index]
    assert record["checkpoints"][-1]["observations"][0]["progress"] != "Active"
    for label, index in sidecar["checkpoints"].items():
        if label == "adventure-funded":
            checkpoint = record["checkpoints"][index]
            prompt = only(checkpoint["adventure_cast_prompts"])
            assert prompt["adventure"] == ADVENTURE
            assert prompt["cost"] == {"required": BLACK, "generic": 2}
            continue
        points[label], ids[label], checkpoint, view = rust_point(record, index, active_index)
        captures[label] = (checkpoint, view)
    assert len({ids[label] for label in ("setup", "adventure-on-stack", "adventure-departed")}) == 3
    assert captures["adventure-on-stack"][1]["adventure_fronts"] == {
        str(ids["adventure-on-stack"]): KNIGHT
    }
    assert captures["adventure-departed"][1].get("adventure_permissions", {}) == (
        {} if countered else {str(ids["adventure-departed"]): active_player}
    )
    assert sidecar["exile_cast_choices"] == [not countered, False]

    prompt = only(captures["adventure-on-stack"][0]["cast_prompts"])
    assert prompt["targets"] == [{"Object": ids["adventure-on-stack"]}]
    assert len(prompt["alternative"]["ExileCard"]["candidates"]) == 1
    actions = [decision["action"] for decision in record["case"]["decisions"]]
    adventure = only(action["CastSpell"] for action in actions if "CastSpell" in action)
    assert adventure["spell"] == ids["setup"] and adventure["payment"] == THREE_BLACK
    result = {
        "points": points,
        "exile_cast_choices": sidecar["exile_cast_choices"],
        "payments": {"adventure": adventure["payment"]},
        "force_targets_adventure": True,
    }
    if countered:
        force = only(action["CastAlternative"] for action in actions if "CastAlternative" in action)
        assert force["target"] == {"Object": ids["adventure-on-stack"]}
        pitch = force["alternative"]["ExileCard"]["card"]
        assert prompt["alternative"] == {"ExileCard": {"life": 0, "candidates": [pitch]}}
        announced = captures["force-on-stack"][1]["stack"][-1]
        assert announced["cost_choice"] == {"Alternative": {"payment": force["alternative"], "life_paid": 0}}
        result["payments"]["force"] = ZERO
    else:
        funded = only(action["PayWithManaAbilities"] for action in actions if "PayWithManaAbilities" in action)
        knight = funded["action"]["CastCreature"]
        assert knight["spell"] == ids["adventure-departed"] and knight["payment"] == BLACK
        assert len(funded["abilities"]) == 1 and funded["abilities"][0]["mana"] == "Black"
        assert not captures["knight-on-stack"][0].get("cast_prompts")
        assert not captures["knight-on-stack"][1].get("adventure_permissions")
        assert len({ids[label] for label in ("adventure-departed", "knight-on-stack", "final")}) == 3
        result["payments"]["knight"] = knight["payment"]
        result["force_targets_knight"] = False
    return result


def normalize_native(trace):
    normal = {**trace, "points": {}}
    prep = trace["points"]["setup"]["knight"]
    departed = trace["points"]["adventure-departed"]["knight"]
    assert prep["id"] != departed["id"]
    for label, point in trace["points"].items():
        card = point["knight"]
        assert card["physical_id"] == prep["physical_id"]
        if card["zone"] == "Stack":
            assert "stack_instance" in card
        normal["points"][label] = {**point, "knight": {
            key: val for key, val in card.items() if key not in ("id", "physical_id", "stack_instance")
        }}
    return normal


def write_json(path, data):
    path.write_text(json.dumps(data, sort_keys=True, indent=2) + "\n")


def junit(path):
    suite = ET.parse(path).getroot()
    names = {child.attrib["name"] for child in suite.findall("testcase")}
    assert int(suite.attrib.get("failures", 0)) == int(suite.attrib.get("errors", 0)) == 0
    assert int(suite.attrib.get("skipped", 0)) == 0
    return {"tests": int(suite.attrib["tests"]), "names": sorted(names)}


def oracle_receipt():
    cards = {}
    with gzip.open(ORACLE, "rt") as source:
        for line in source:
            card = json.loads(line)
            if card["name"] in (f"{KNIGHT} // {ADVENTURE}", FORCE):
                cards[card["name"]] = card["oracle_id"]
    assert len(cards) == 2
    return {"source": str(ORACLE.relative_to(ROOT)), "sha256": sha(ORACLE), "oracle_ids": cards}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("rust", "forge", "xmage", "out"):
        parser.add_argument(key, type=Path)
    args = parser.parse_args()
    runs = {engine: getattr(args, engine) for engine in ("rust", "forge", "xmage")}
    spec = load(FIXTURE)
    pins = load(ROOT / "data/reference-engines.json")
    revisions = set()
    receipt = {
        "isolation": "Offline headless runs with separate build trees and the exclusive Git-common BUILD lock.",
        "fixture": {"path": str(FIXTURE.relative_to(ROOT)), "sha256": sha(FIXTURE)},
        "oracle": oracle_receipt(),
        "runs": {},
    }
    for engine, path in runs.items():
        assert load(path / "input.json") == spec
        assert (path / "exit").read_text().strip() == "0"
        if (path / "project.status").read_text():
            assert not (path / "project-source.status").read_text()
        revisions.add((path / "project.revision").read_text().strip())
        files = {str(file.relative_to(path)): sha(file) for file in sorted(path.rglob("*")) if file.is_file()}
        entry = {"files_sha256": files, "lock": (path / "build-lock.log").read_text().splitlines()}
        if engine != "rust":
            entry["revision"] = (path / "revision").read_text().strip()
            assert entry["revision"] == pins[engine]["revision"]
            entry["archive_sha256"] = recorded_sha(path / "archive.sha256")
            entry["card_sources"] = (path / "card-sources.sha256").read_text().splitlines()
            entry["adapter_sha256"] = recorded_sha(path / "adapter.sha256")
            assert entry["adapter_sha256"] == sha(Path(__file__).parent / engine / "MagicAiNegationAdventureTest.java")
            entry["junit"] = junit(path / "junit.xml")
            assert entry["junit"]["tests"] == len(spec["windows"])
            if engine == "xmage":
                entry["original_junit"] = junit(path / "original.xml")
                assert entry["original_junit"]["tests"] == 5
        receipt["runs"][engine] = entry
    receipt["project_revision"] = only(revisions)
    rust = runs["rust"]
    verify_log = (rust / "verify.log").read_text()
    receipt["rust_verifier_sha256"] = recorded_sha(rust / "verifier.sha256")

    raw = {}
    windows = {}
    fingerprints = set()
    for window in spec["windows"]:
        name = window["name"]
        raw[name] = {}
        projections = {}
        for i, seat in enumerate(("One", "Two")):
            case = f"{name}-{seat}"
            recording_name = f"{case}-human-play"
            record = load(rust / "recordings" / f"{recording_name}.json")
            sidecar = load(rust / "steps" / f"{case}.json")
            assert f"{recording_name} verified across {len(record['checkpoints'])} checkpoints\n" in verify_log
            fingerprints.add((record["schema"], record["engine_source_hash"], record["content_hash"]))
            raw[name][f"rust_{seat}"] = {"replay": record, "steps": sidecar}
            projections[f"rust_{seat}"] = rust_window(record, sidecar, i, window["countered"])
        for engine in ("forge", "xmage"):
            raw[name][engine] = load(runs[engine] / "projection" / f"{name}.json")
            projections[engine] = normalize_native(raw[name][engine])
        agreed = projections["rust_One"]
        for engine, projection in projections.items():
            for key in agreed:
                assert projection.get(key) == agreed[key], (name, engine, key, projection.get(key), agreed[key])
        windows[name] = agreed
    schema, engine_hash, defs_hash = only(fingerprints)
    receipt["rust_recording_binding"] = {
        "schema": schema, "engine_source_hash": engine_hash, "content_hash": defs_hash
    }

    args.out.mkdir()
    comparison = {"matched_impls": ["rust_One", "rust_Two", "forge", "xmage"], "windows": windows}
    write_json(args.out / "comparison.json", comparison)
    (args.out / "raw.json.gz").write_bytes(gzip.compress(json.dumps(raw, sort_keys=True).encode(), mtime=0))
    receipt["packet_sha256"] = {name: sha(args.out / name) for name in ("comparison.json", "raw.json.gz")}
    write_json(args.out / "receipt.json", receipt)
    count = sum(len(window["points"]) for window in windows.values())
    print(f"Matched {count} checkpoints across {len(windows)} windows in all four runs")


if __name__ == "__main__":
    main()
