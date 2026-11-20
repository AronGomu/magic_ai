#!/usr/bin/env python3
"""Compare CARD11 cost/zone checkpoints and retain the unnormalized evidence."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import re
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[2]
TOOLS = Path(__file__).resolve().parent
FIXTURE = ROOT / "fixtures/card11-cost-exile/windows.json"
ORACLE = ROOT / "data/oracle/oracle-cards-20261114220204.jsonl.gz"
PINS = ROOT / "data/reference-engines.json"
FORCE = "Force of Negation"
BOLT = "Lightning Bolt"
PONDER = "Ponder"
FAMILIAR = "Stonebinder's Familiar"
NATIVE = ("forge", "xmage")
RUST_LOGS = ("build", "card-tests", "clippy", "core-tests", "fmt",
             "replay-tests", "runner-tests", "verify")


def load(path):
    return json.loads(path.read_bytes())


def sha(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def recorded_sha(path):
    return path.read_text().split()[0]


def variant(value):
    return next(iter(value.items())) if isinstance(value, dict) else (value, {})


def cost_text(cost):
    generic = cost["generic"]
    return (f"{{{generic}}}" if generic else "") + "".join(
        f"{{{symbol}}}" * count for symbol, count in zip("WUBRGC", cost["required"], strict=True)
    ) or "{0}"


def rust_probe(record, steps, caster, order):
    prompt = steps["cast"]
    index = dict(steps["checkpoints"])["before-answer"]
    view = record["checkpoints"][index]["observations"][order[1]]
    assert prompt["actor"] == view["state"]["priority"] == caster
    probe = {
        "printed_total": cost_text(prompt["cost"]),
        "targets": [target["Object"] for target in prompt["targets"]],
    }
    selected = prompt["cost"]
    if alternative := prompt["alternative"]:
        assert alternative["ExileCard"]["life"] == 0
        alternative_mana = prompt.get("alternative_mana", {"generic": 0, "required": [0] * 6})
        probe["pitch_total"] = cost_text(alternative_mana)
        probe["pitch_candidates"] = alternative["ExileCard"]["candidates"]
        payment = record["case"]["decisions"][steps["payments"]["answer"]]["action"]
        if "CastPaid" in payment["PayWithManaAbilities"]["action"]:
            selected = alternative_mana
    assert steps["funding"]["cost"] == selected
    probe["locked_mana"] = cost_text(steps["funding"]["cost"])
    return probe


def rust_checkpoints(record, steps, order, roles):
    points = {}
    for label, index in steps["checkpoints"]:
        views = record["checkpoints"][index]["observations"]
        view, other = views
        assert view["resolving"] is other["resolving"] is None
        for key in ("stack", "mana", "turn"):
            assert view[key] == other[key], (label, key)
        state = view["state"]
        for key in ("public_objects", "life", "hand_sizes"):
            assert state[key] == other["state"][key], (label, key)
        for seat in order:
            for card in views[seat]["state"]["own_hand"]:
                assert str(card["id"]) not in views[1 - seat]["characteristics"]
        objects = {object["id"]: object for object in state["public_objects"]}
        stack = []
        for item in view["stack"]:
            kind, content = variant(item["kind"])
            source_id = content["source"] if "Trigger" in kind else item["object"]
            source = objects[source_id]
            row = {
                "id": item["object"], "card_id": source_id, "card": source["card"],
                "owner": roles[source["owner"]], "controller": roles[item["controller"]],
                "kind": "triggered" if "Trigger" in kind else "spell", "targets": [],
            }
            if target := content.get("target"):
                key, value = variant(target)
                row["targets"].append({"player": roles[value]} if key == "Player" else {"stack": value})
            stack.append(row)
        zones = []
        visible = [obj for obj in objects.values() if obj["zone"] != "Stack"]
        visible.extend(card for seat in order for card in views[seat]["state"]["own_hand"])
        for card in visible:
            row = {k: card[k] for k in ("id", "card", "zone")}
            counters = card.get("counters", {})
            row.update(owner=roles[card["owner"]], void=counters.get("Void", 0),
                       plus_one=counters.get("PlusOnePlusOne", 0))
            if card["zone"] == "Battlefield":
                row.update(controller=roles[card["controller"]], tapped=card["tapped"])
                chars = view["characteristics"][str(card["id"])]
                assert chars == other["characteristics"][str(card["id"])]
                if chars["stats"] is not None:
                    row["stats"] = chars["stats"]
            zones.append(row)
        points[label] = dict(stack=stack, zones=zones,
                             mana=[view["mana"][seat] for seat in order],
                             life=[state["life"][seat] for seat in order])
    return points


def rust_trace(record, steps, seat):
    other = "Two" if seat == "One" else "One"
    order = (0, 1) if seat == "One" else (1, 0)
    assert record["case"]["setup"]["active"] == seat
    roles = {seat: "active", other: "caster"}
    points = rust_checkpoints(record, steps, order, roles)
    payments = {}
    for name, index in steps["payments"].items():
        decision = record["case"]["decisions"][index]
        outer, staged = variant(decision["action"])
        assert outer == "PayWithManaAbilities"
        action, detail = variant(staged["action"])
        payer = 0 if roles[decision["actor"]] == "active" else 1
        lives = [record["checkpoints"][i]["observations"][order[payer]]["state"]["life"][order[payer]]
                 for i in (index, index + 1)]
        payment = {"life_paid": lives[0] - lives[1]}
        if action == "CastPaid":
            extra = detail["payment"]["AlternativeAndMana"]
            payment.update(mana_spent=extra["payment"], pitch_card=extra["alternative"]["ExileCard"]["card"])
        else:
            payment["mana_spent"] = detail["payment"]
        payments[name] = payment
    return {"checkpoints": points, "probe": rust_probe(record, steps, other, order), "payments": payments}


def normalize(trace, labels):
    def description(row):
        return f'{row["owner"]}/{row["card"]}'

    points, stack_ids, zone_ids = {}, {}, {}
    seen_stack, last_stack = set(), set()
    for label in labels:
        point = trace["checkpoints"][label]
        stack, zones = [], []
        current = {item["id"] for item in point["stack"]}
        assert not ((seen_stack - last_stack) & current), label
        seen_stack.update(current)
        last_stack = current
        for row in point["stack"]:
            name = f'{row["kind"]}/{description(row)}'
            assert stack_ids.setdefault(row["id"], name) == name
        for row in point["zones"]:
            local = {k: v for k, v in row.items() if k not in ("id", "physical_id")}
            if row["zone"] == "Hand":
                zone_ids[row["id"]] = description(row)
            zones.append(local)
        for row in point["stack"]:
            targets = [{"stack": stack_ids[target["stack"]]} if "stack" in target else target
                       for target in row["targets"]]
            if row["kind"] == "triggered":
                [source] = [card for card in point["zones"] if card["id"] == row["card_id"]]
                assert source["zone"] == "Battlefield" and description(source) == description(row)
            stack.append(dict(source=stack_ids[row["id"]], controller=row["controller"], targets=targets))
        points[label] = dict(stack=stack, zones=sorted(zones, key=lambda row: json.dumps(row, sort_keys=True)),
                             mana=point["mana"], life=point["life"])
    probe = {k: v for k, v in trace["probe"].items() if k not in ("cost_menu", "locked_mana")}
    probe["targets"] = [stack_ids[id] for id in probe["targets"]]
    if "pitch_candidates" in probe:
        probe["pitch_candidates"] = [zone_ids[id] for id in probe["pitch_candidates"]]
    paid = {}
    for key, payment in trace["payments"].items():
        value = payment.copy()
        if "pitch_card" in value:
            value["pitch_card"] = zone_ids[value["pitch_card"]]
        paid[key] = value
    return dict(checkpoints=points, probe=probe, payments=paid)


def transfers(spec, trace):
    points = trace["checkpoints"]

    def select(label, zone, card, owner):
        if zone == "Stack":
            candidates = [row for row in points[label]["stack"] if row["kind"] == "spell"]
        else:
            candidates = [row for row in points[label]["zones"] if row["zone"] == zone]
        row, = [row for row in candidates if row["card"] == card and row["owner"] == owner]
        return row

    answer = spec["answer"]
    answer_zone = "Exile" if spec["name"] == "force-overlap" else "Graveyard"
    moves = [
        (BOLT, "active", "setup", "Hand", "before-answer", "Stack"),
        (BOLT, "active", "before-answer", "Stack", "after-counter", "Exile"),
        (answer, "caster", "setup", "Hand", "after-answer", "Stack"),
        (answer, "caster", "after-answer", "Stack", "after-counter", answer_zone),
    ]
    if spec["pitch"]:
        moves.extend([
            (FAMILIAR, "active", "setup", "Hand", "familiar-resolved", "Battlefield"),
            (PONDER, "caster", "setup", "Hand", "after-answer", "Exile"),
        ])
    result = {}
    for card, owner, start, origin, end, destination in moves:
        before, after = select(start, origin, card, owner), select(end, destination, card, owner)
        old_id = before.get("card_id", before["id"])
        new_id = after.get("card_id", after["id"])
        row = {"from": origin, "to": destination, "before_id": old_id, "after_id": new_id,
               "owner": owner, "zone_id_changed": old_id != new_id}
        if "physical_id" in before:
            assert before["physical_id"] == after["physical_id"], (spec["name"], card, origin, destination)
            row["physical_id"] = before["physical_id"]
        if destination == "Stack":
            row["stack_id"] = after["id"]
        result[f"{card} {origin} to {destination}"] = row
    return result


def compare(spec, normalized):
    baseline = normalized["rust-One"]
    differences = {}
    for engine, trace in normalized.items():
        fields = {}
        for label, point in baseline["checkpoints"].items():
            changed = {key: {"rust-One": value, engine: trace["checkpoints"][label][key]}
                       for key, value in point.items() if value != trace["checkpoints"][label][key]}
            if changed:
                fields[label] = changed
        for section in ("probe", "payments"):
            if baseline[section] != trace[section]:
                fields[section] = {"rust-One": baseline[section], engine: trace[section]}
        if fields:
            differences[engine] = fields
    expected_locked = baseline["probe"]["pitch_total" if spec["pitch"] else "printed_total"]
    return differences, expected_locked


def read_receipt(runs, specs):
    source_commit, = {(path / "project.revision").read_text().strip() for path in runs.values()}
    sources = [
        FIXTURE, ORACLE, PINS, ROOT / "data/rules/MagicCompRules-20261106.txt",
        ROOT / "Cargo.lock", ROOT / "crates/mtg-cards/src/negation_companions.rs",
        ROOT / "crates/mtg-runner/src/session/q02_negation_cost_exile.rs",
        ROOT / "crates/mtg-runner/examples/verify_card11_cost_exile.rs",
        *sorted(path for path in TOOLS.rglob("*") if path.suffix in (".sh", ".java")),
    ]
    names = {card for spec in specs for card, _, _ in spec["objects"]}
    with gzip.open(ORACLE, "rt") as file:
        identities = {row["name"]: row["oracle_id"] for row in map(json.loads, file)
                      if row["name"] in names}
    assert identities.keys() == names
    receipt = {
        "source_commit": source_commit, "oracle_identities": identities,
        "sources_sha256": {str(path.relative_to(ROOT)): sha(path) for path in sources},
        "comparator_sha256": sha(Path(__file__)),
        "isolation": "Exclusive Git-common BUILD lock. Headless offline build trees. "
                     "Desktop sockets unset and only in-process decisions.",
        "runs": {},
    }
    reports = {}
    expected = sorted(f"{spec['name']}-{seat}-human-play.json" for spec in specs for seat in ("One", "Two"))
    pins = load(PINS)
    for engine, run in runs.items():
        assert (run / "exit").read_text().strip() == "0", engine
        assert sha(run / "input.json") == sha(FIXTURE), engine
        lock = (run / "build-lock.log").read_text().splitlines()
        assert len(lock) == 2 and lock[0].startswith("Acquired:") and lock[1].startswith("Released:")
        row = {"build_lock": lock, "exit": 0}
        receipt["runs"][engine] = row
        if engine == "rust":
            files = sorted(path.name for path in (run / "recordings").glob("*.json"))
            assert files == expected
            verified = (run / "verify.log").read_text().splitlines()
            assert len(verified) == len(files)
            assert all(line.startswith(f"{Path(name).stem} verified across ")
                       for line, name in zip(verified, files, strict=True))
            records = [load(run / "recordings" / name) for name in files]
            [(schema, fingerprint, content)] = {
                (r["schema"], r["engine_source_hash"], r["content_hash"]) for r in records
            }
            reports[engine] = {key: (run / f"{key}.log").read_text() for key in RUST_LOGS}
            row.update(schema=schema, rules_engine_fingerprint=fingerprint, definitions_hash=content,
                       rustc=(run / "rustc.version").read_text(), cargo=(run / "cargo.version").read_text(),
                       verifier_sha256=recorded_sha(run / "verifier.sha256"),
                       recordings={name: sha(run / "recordings" / name) for name in files},
                       steps={name: sha(run / "steps" / name)
                              for name in sorted(path.name for path in (run / "steps").glob("*.json"))},
                       test_counts={key: sum(map(int, re.findall(r"test result: ok\. (\d+) passed;", log)))
                                    for key, log in reports[engine].items() if key.endswith("tests")})
        else:
            assert (run / "revision").read_text().strip() == pins[engine]["revision"]
            report = (run / "junit.xml").read_text()
            junit = ET.fromstring(report)
            counts = {key: int(junit.attrib[key]) for key in ("tests", "failures", "errors", "skipped")}
            assert counts == {"tests": len(specs), "failures": 0, "errors": 0, "skipped": 0}, (engine, counts)
            adapter = TOOLS / engine / "MagicAiNegationCostExileTest.java"
            assert recorded_sha(run / "adapter.sha256") == sha(adapter)
            reports[engine] = dict(junit=report, source_check=(run / "card-sources-check.log").read_text())
            row.update(revision=pins[engine]["revision"], counts=counts,
                       java=(run / "java.version").read_text(), maven=(run / "maven.version").read_text(),
                       archive_sha256=recorded_sha(run / "archive.sha256"),
                       card_sources=(run / "card-sources.sha256").read_text().splitlines(),
                       compiled_adapter=(run / "classes.sha256").read_text().splitlines(),
                       projections={spec["name"]: sha(run / "projection" / f"{spec['name']}.json")
                                    for spec in specs},
                       junit_sha256=sha(run / "junit.xml"), maven_log_sha256=sha(run / "maven.log"))
    return receipt, reports


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("rust", *NATIVE, "out"):
        parser.add_argument(key, type=Path)
    args = parser.parse_args()
    specs = load(FIXTURE)
    runs = {engine: getattr(args, engine) for engine in ("rust", *NATIVE)}
    receipt, reports = read_receipt(runs, specs)
    results, raw_cases = {}, {}
    for spec in specs:
        name = spec["name"]
        native = {engine: load(runs[engine] / "projection" / f"{name}.json") for engine in NATIVE}
        rust = {}
        traces = native.copy()
        for seat in ("One", "Two"):
            replay = (runs["rust"] / "recordings" / f"{name}-{seat}-human-play.json").read_text()
            steps = load(runs["rust"] / "steps" / f"{name}-{seat}.json")
            rust[seat] = {"recording_json": replay, "steps": steps}
            traces[f"rust-{seat}"] = rust_trace(json.loads(replay), steps, seat)
        raw_cases[name] = {"rust": rust, **native}
        labels = list(traces["rust-One"]["checkpoints"])
        assert all(set(trace["checkpoints"]) == set(labels) for trace in traces.values())
        normalized = {engine: normalize(trace, labels) for engine, trace in traces.items()}
        differences, locked = compare(spec, normalized)
        for engine in ("rust-One", "rust-Two", "xmage"):
            actual = traces[engine]["probe"]["locked_mana"].replace(" ", "")
            if locked != actual:
                differences.setdefault(engine, {})["locked_mana"] = {"expected": locked, "actual": actual}
        move_ids = {engine: transfers(spec, trace) for engine, trace in traces.items()}
        for engine, moves in move_ids.items():
            for move, row in moves.items():
                expected = engine != "forge" or row["to"] != "Stack"
                if row["zone_id_changed"] != expected:
                    differences.setdefault(engine, {}).setdefault("zone_identity", {})[move] = row
        results[name] = {
            "differences": differences, "shared_projection": normalized["rust-One"],
            "zone_transfers": move_ids, "locked_answer_mana": locked,
            "rust_void_choice": {seat: evidence["steps"]["void_choice"] for seat, evidence in rust.items()},
        }
        print(f"{name}: {len(labels)} checkpoints, {len(differences)} engine differences")

    args.out.mkdir()
    (args.out / "comparison.json").write_text(json.dumps(results, indent=2) + "\n")
    with (args.out / "raw.json.gz").open("wb") as file:
        with gzip.GzipFile(filename="", mode="wb", fileobj=file, mtime=0) as compressed:
            compressed.write(json.dumps({"cases": raw_cases, "reports": reports}, separators=(",", ":")).encode())
    receipt["evidence_sha256"] = {name: sha(args.out / name) for name in ("raw.json.gz", "comparison.json")}
    (args.out / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    return int(any(result["differences"] for result in results.values()))


if __name__ == "__main__":
    raise SystemExit(main())
