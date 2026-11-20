#!/usr/bin/env python3
"""Compare live colors, legal pitch payments and resulting zones across CARD11 runs."""

import argparse
from collections import Counter
import gzip
import hashlib
import json
from pathlib import Path
import re
import xml.etree.ElementTree as ET


ROOT = Path(__file__).resolve().parents[2]
TOOLS = Path(__file__).resolve().parent
FIXTURE = ROOT / "fixtures/card11-pitch-color/windows.json"
ORACLE = ROOT / "data/oracle/oracle-cards-20261114220204.jsonl.gz"
PINS = ROOT / "data/reference-engines.json"
ENGINES = ("rust", "forge", "xmage")
SEATS = ("One", "Two")
FORCE = "Force of Negation"
PAINTER = "Painter's Servant"
BOLT = "Lightning Bolt"
ZERO = [0] * 6


def load(path):
    return json.loads(path.read_text())


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def only(values):
    [value] = values
    return value


def cost_text(cost):
    symbols = "".join(f"{{{letter}}}" * amount for letter, amount in zip("WUBRGC", cost["required"], strict=True))
    generic = f"{{{cost['generic']}}}" if cost["generic"] else ""
    return (generic + symbols) or "{0}"


def rust_points(record, steps, seats, roles):
    points = {}
    for label, index in steps["checkpoints"]:
        active, caster = (record["checkpoints"][index]["observations"][seat] for seat in seats)
        assert active["resolving"] is caster["resolving"] is None
        for key in ("stack", "mana", "turn"):
            assert active[key] == caster[key], (label, key)
        for key in ("public_objects", "life", "hand_sizes"):
            assert active["state"][key] == caster["state"][key], (label, key)

        def project(card, chars):
            row = {key: card[key] for key in ("id", "card", "zone")}
            row.update(owner=roles[card["owner"]], colors=chars["colors"])
            if row["zone"] == "Battlefield":
                row.update(controller=roles[card["controller"]], tapped=card["tapped"])
            return row

        objects = {}
        for card in active["state"]["public_objects"]:
            key = str(card["id"])
            assert active["characteristics"][key] == caster["characteristics"][key]
            objects[card["id"]] = project(card, active["characteristics"][key])
        for viewer, opponent in ((active, caster), (caster, active)):
            for card in viewer["state"]["own_hand"]:
                key = str(card["id"])
                assert key not in opponent["characteristics"]
                objects[card["id"]] = project(card, viewer["characteristics"][key])

        stack = []
        for spell in active["stack"]:
            id_ = spell["object"]
            row = objects[id_].copy()
            row.update(card_id=id_, controller=roles[spell["controller"]], targets=[])
            if target := only(spell["kind"].values()).get("target"):
                if "Player" in target:
                    row["targets"].append({"player": roles[target["Player"]]})
                else:
                    id_ = target["Object"]
                    key = "stack" if objects[id_]["zone"] == "Stack" else "object"
                    row["targets"].append({key: id_})
            stack.append(row)
        zones = [row for row in objects.values() if row["zone"] != "Stack"]
        points[label] = dict(stack=stack, zones=zones, life=[active["state"]["life"][i] for i in seats],
                             mana=[active["mana"][i] for i in seats])
    return points


def rust_trace(record, steps, seat):
    assert record["case"]["setup"]["active"] == seat
    seats = (0, 1) if seat == "One" else (1, 0)
    roles = {SEATS[seats[0]]: "active", SEATS[seats[1]]: "caster"}
    points = rust_points(record, steps, seats, roles)
    probes = {}
    for label, prompt in steps["casts"].items():
        assert roles[prompt["actor"]] == "caster" and prompt["available"] == ZERO
        alternative = prompt["alternative"]
        candidates = alternative["ExileCard"]["candidates"] if alternative else []
        assert not alternative or alternative["ExileCard"]["life"] == 0
        probes[label] = dict(
            targets=[target["Object"] for target in prompt["targets"]],
            candidates=candidates, pitch_payable=bool(candidates), printed_total=cost_text(prompt["cost"]),
            defined_pitch_total=cost_text(prompt.get("alternative_mana", {"required": ZERO, "generic": 0})),
        )
    payments = {}
    for label, index in steps["payments"].items():
        decision = record["case"]["decisions"][index]
        actor = SEATS.index(decision["actor"])
        action = decision["action"]
        if staged := action.get("PayWithManaAbilities"):
            action = staged["action"]
        before, after = (record["checkpoints"][i]["observations"][actor]["state"]["life"][actor]
                         for i in (index, index + 1))
        row = dict(life_paid=before - after)
        data = only(action.values())
        if "CastAlternative" in action:
            row.update(mana_spent=ZERO, pitch_card=data["alternative"]["ExileCard"]["card"])
        else:
            row["mana_spent"] = data["payment"]
        payments[label] = row
    return dict(points=points, probes=probes, payments=payments)


def normalize(trace, labels):
    def identity(row):
        return f'{row["owner"]}/{row["card"]}'

    def projection(row):
        result = {key: value for key, value in row.items()
                  if key not in ("id", "card_id", "physical_id", "targets")}
        result["colors"] = sorted(result["colors"])
        return result

    points, probes, hand_ids, seen_stack = {}, {}, {}, {}
    for label in labels:
        point = trace["points"][label]
        stack_ids = {row["id"]: identity(row) for row in point["stack"]}
        zone_ids = {row["id"]: identity(row) for row in point["zones"]}
        hand_ids.update({row["id"]: identity(row) for row in point["zones"] if row["zone"] == "Hand"})
        stack = []
        for row in point["stack"]:
            name = identity(row)
            assert seen_stack.setdefault(name, row["id"]) == row["id"], (label, name)
            item = projection(row)
            item["targets"] = [
                target if "player" in target else
                {"stack": stack_ids[target["stack"]]} if "stack" in target else
                {"object": zone_ids[target["object"]]}
                for target in row["targets"]
            ]
            stack.append(item)
        zones = sorted(map(projection, point["zones"]), key=lambda row: json.dumps(row, sort_keys=True))
        points[label] = {**point, "stack": stack, "zones": zones}
        if label in trace["probes"]:
            probe = trace["probes"][label]
            probes[label] = dict(
                targets=[stack_ids[id_] for id_ in probe["targets"]],
                candidates=sorted(hand_ids[id_] for id_ in probe["candidates"]),
                pitch_payable=probe["pitch_payable"],
                printed_total=probe["printed_total"].replace(" ", ""),
                defined_pitch_total=probe["defined_pitch_total"].replace(" ", ""),
            )
    payments = {label: payment.copy() for label, payment in trace["payments"].items()}
    for payment in payments.values():
        if "pitch_card" in payment:
            payment["pitch_card"] = hand_ids[payment["pitch_card"]]
    return dict(points=points, probes=probes, payments=payments)


def transfers(spec, trace):
    points = trace["points"]
    moves = [
        (BOLT, "active", "setup", "Hand", "before-answer", "Stack"),
        (BOLT, "active", "before-answer", "Stack", "final", "Exile"),
        (FORCE, "caster", "before-answer", "Hand", "after-answer", "Stack"),
        (FORCE, "caster", "after-answer", "Stack", "final", "Graveyard"),
    ]
    if pitch := spec["pitch"]:
        moves.append((pitch, "caster", "before-answer", "Hand", "after-answer", "Exile"))
    if "painter-resolved" in points:
        moves.append((PAINTER, "active", "setup", "Hand", "painter-resolved", "Battlefield"))
    if spec.get("remove_painter"):
        moves.append((PAINTER, "active", "removal-on-stack", "Battlefield", "painter-left", "Graveyard"))

    def locate(label, zone, name, owner):
        key = "stack" if zone == "Stack" else "zones"
        return only(row for row in points[label][key] if (row["zone"], row["card"], row["owner"]) == (zone, name, owner))

    result = {}
    for name, owner, start, origin, end, destination in moves:
        before, after = locate(start, origin, name, owner), locate(end, destination, name, owner)
        old = before.get("card_id", before["id"])
        new = after.get("card_id", after["id"])
        row = dict(owner=owner, origin=origin, destination=destination, before=old, after=new, changed=old != new)
        if "physical_id" in before:
            assert before["physical_id"] == after["physical_id"], (spec["name"], row)
            row["physical_id"] = before["physical_id"]
        if origin == "Stack" or destination == "Stack":
            row["stack_id"] = before["id"] if origin == "Stack" else after["id"]
        result[f"{name} {origin} to {destination}"] = row
    return result


def junit_counts(xml, expected):
    suite = ET.fromstring(xml)
    counts = {key: int(suite.attrib[key]) for key in ("tests", "failures", "errors", "skipped")}
    assert counts == {"tests": expected, "failures": 0, "errors": 0, "skipped": 0}, counts
    return counts


def read_receipt(runs, specs):
    commit = only({(run / "project.revision").read_text().strip() for run in runs.values()})
    sources = [FIXTURE, ORACLE, PINS, ROOT / "data/rules/MagicCompRules-20261106.txt", ROOT / "Cargo.lock",
               ROOT / "crates/mtg-cards/src/negation_companions.rs",
               ROOT / "crates/mtg-runner/src/session/q02_negation_pitch_color.rs",
               ROOT / "crates/mtg-runner/examples/verify_card11_pitch_color.rs",
               *sorted(path for path in TOOLS.rglob("*") if path.suffix in (".java", ".py", ".sh"))]
    names = {name for spec in specs for name, _, _ in spec["objects"]}
    with gzip.open(ORACLE, "rt") as stream:
        identities = {row["name"]: row["oracle_id"] for row in map(json.loads, stream) if row["name"] in names}
    assert identities.keys() == names
    receipt = dict(source_commit=commit, oracle_identities=identities,
                   sources_sha256={str(path.relative_to(ROOT)): sha(path) for path in sources}, runs={},
                   isolation="Git-common BUILD lock, headless offline trees with desktop sockets unset, in-process choices.")
    reports = {}
    pins = load(PINS)
    for engine, run in runs.items():
        assert (run / "exit").read_text().strip() == "0", engine
        assert sha(run / "input.json") == sha(FIXTURE), engine
        acquired, released = (run / "build-lock.log").read_text().splitlines()
        assert acquired.startswith("Acquired:") and released.startswith("Released:")
        row = dict(build_lock=[acquired, released], exit=0)
        receipt["runs"][engine] = row
        if engine == "rust":
            files = sorted((run / "recordings").glob("*.json"))
            expected = {f"{case['name']}-{seat}-human-play.json" for case in specs for seat in SEATS}
            assert {file.name for file in files} == expected
            verified = (run / "verify.log").read_text().splitlines()
            assert len(verified) == len(files)
            assert all(line.startswith(f"{file.stem} verified across ") for file, line in zip(files, verified, strict=True))
            schema, engine_hash, content = only({(r["schema"], r["engine_source_hash"], r["content_hash"])
                                               for r in map(load, files)})
            test_logs = {path.stem: path.read_text() for path in sorted(run.glob("*-tests.log"))}
            row.update(schema=schema, rules_engine_fingerprint=engine_hash, definitions_hash=content,
                       rustc=(run / "rustc.version").read_text(), cargo=(run / "cargo.version").read_text(),
                       verifier_sha256=(run / "verifier.sha256").read_text().split()[0],
                       recordings={path.name: sha(path) for path in files},
                       steps={path.name: sha(path) for path in sorted((run / "steps").glob("*.json"))},
                       test_counts={key: sum(map(int, re.findall(r"test result: ok\. (\d+) passed;", log)))
                                    for key, log in test_logs.items()})
            assert all(row["test_counts"].values())
            reports[engine] = {**test_logs, "verify": "\n".join(verified),
                               "clippy": (run / "clippy.log").read_text()}
            continue
        revision = (run / "revision").read_text().strip()
        assert revision == pins[engine]["revision"]
        checksum = (run / "adapter.sha256").read_text().split()[0]
        assert checksum == sha(TOOLS / engine / "MagicAiNegationPitchColorTest.java")
        xml = (run / "junit.xml").read_text()
        reports[engine] = dict(junit=xml, source_check=(run / "card-sources-check.log").read_text())
        row.update(revision=revision, counts=junit_counts(xml, len(specs)),
                   java=(run / "java.version").read_text(), maven=(run / "maven.version").read_text(),
                   archive_sha256=(run / "archive.sha256").read_text().split()[0],
                   card_sources=(run / "card-sources.sha256").read_text().splitlines(),
                   compiled_adapter=(run / "classes.sha256").read_text().splitlines(),
                   projections={path.name: sha(path) for path in sorted((run / "projection").glob("*.json"))},
                   junit_sha256=sha(run / "junit.xml"), maven_log_sha256=sha(run / "maven.log"))
        if engine == "xmage":
            original = (run / "original.xml").read_text()
            reports[engine]["original"] = original
            row["original"] = dict(counts=junit_counts(original, 2), junit_sha256=sha(run / "original.xml"),
                                   maven_log_sha256=sha(run / "original.log"),
                                   source=(run / "original.sha256").read_text().strip())
    return receipt, reports


def compare(spec, traces):
    labels = list(traces["rust-One"]["points"])
    baseline = normalize(traces["rust-One"], labels)
    setup = Counter((row["card"], row["owner"], row["zone"]) for row in baseline["points"]["setup"]["zones"])
    assert setup == Counter(map(tuple, spec["objects"]))
    moves, differences = {}, {}
    for engine, trace in traces.items():
        assert set(trace["points"]) == set(labels), (engine, spec["name"])
        assert set(trace["probes"]) == set(baseline["probes"]), (engine, spec["name"])
        normalized = normalize(trace, labels)
        fields = {}
        for section in ("points", "probes", "payments"):
            assert normalized[section].keys() == baseline[section].keys()
            changes = {label: {"rust-One": expected, engine: normalized[section][label]}
                       for label, expected in baseline[section].items() if expected != normalized[section][label]}
            if changes:
                fields[section] = changes
        if engine in ("forge", "xmage"):
            assert trace.get("painter_choice") == ("Blue" if "painter-resolved" in labels else None)
        if engine == "xmage" and spec["pitch"] is None:
            actual = trace["locked_answer_mana"].replace(" ", "")
            assert actual == baseline["probes"]["before-answer"]["printed_total"]
        moves[engine] = transfers(spec, trace)
        for move, transfer in moves[engine].items():
            # Forge uses stack-instance IDs alongside the unchanged host timestamp.
            expected = engine != "forge" or transfer["destination"] != "Stack"
            if transfer["changed"] != expected:
                fields.setdefault("zone_identity", {})[move] = transfer
        if fields:
            differences[engine] = fields
    return {"shared_projection": baseline, "zone_transfers": moves, "differences": differences}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for field in (*ENGINES, "out"):
        parser.add_argument(field, type=Path)
    args = parser.parse_args()
    specs = load(FIXTURE)
    runs = {engine: getattr(args, engine) for engine in ENGINES}
    receipt, reports = read_receipt(runs, specs)
    results, cases = {}, {}
    for spec in specs:
        name = spec["name"]
        native = {engine: load(runs[engine] / "projection" / f"{name}.json") for engine in ENGINES[1:]}
        rust, traces = {}, native.copy()
        for seat in SEATS:
            case = f"{name}-{seat}"
            replay = (runs["rust"] / "recordings" / f"{case}-human-play.json").read_text()
            steps = load(runs["rust"] / "steps" / f"{case}.json")
            rust[seat] = {"recording_json": replay, "steps": steps}
            traces[f"rust-{seat}"] = rust_trace(json.loads(replay), steps, seat)
        cases[name] = dict(rust=rust, **native)
        result = compare(spec, traces)
        results[name] = result
        print(f"{name}: {len(result['shared_projection']['points'])} checkpoints, {len(result['differences'])} engine differences")
    args.out.mkdir()
    (args.out / "comparison.json").write_text(json.dumps(results, indent=2) + "\n")
    raw = json.dumps(dict(cases=cases, reports=reports), separators=(",", ":")).encode()
    (args.out / "raw.json.gz").write_bytes(gzip.compress(raw, mtime=0))
    receipt["evidence_sha256"] = {name: sha(args.out / name) for name in ("comparison.json", "raw.json.gz")}
    (args.out / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    return int(any(result["differences"] for result in results.values()))


if __name__ == "__main__":
    raise SystemExit(main())
