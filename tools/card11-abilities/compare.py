#!/usr/bin/env python3
"""Compare selected Force of Negation windows while retaining native identities."""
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

FIXTURE = ROOT / "fixtures/card11-abilities/windows.json"
TOOLS = Path(__file__).resolve().parent
FEATURED = ROOT / "fixtures/matches/featured-izzet-mirror.json"
PINS = ROOT / "data/reference-engines.json"
FORCE = "Force of Negation"
CUTTER = "Cori-Steel Cutter"
TALENT = "Stormchaser's Talent"
ENGINES = ("forge", "xmage")


def load(path):
    return json.loads(path.read_text())


def variant(value):
    return next(iter(value.items())) if isinstance(value, dict) else (value, {})


def project_rust(recording, evidence):
    decisions = recording["case"]["decisions"]
    active = recording["case"]["setup"]["active"]
    caster = "Two" if active == "One" else "One"
    roles = {active: "active", caster: "caster"}
    order = (0, 1) if active == "One" else (1, 0)
    checkpoints = {}
    steps = dict(evidence["checkpoints"])
    for label, index in steps.items():
        views = recording["checkpoints"][index]["observations"]
        view, other = views
        state = view["state"]
        assert view["resolving"] == other["resolving"] is None
        for field in ("stack", "mana", "turn", "creatures"):
            assert view[field] == other[field], (label, field)
        for field in ("public_objects", "life", "hand_sizes"):
            assert state[field] == other["state"][field], (label, field)
        for seat in order:
            for card in views[seat]["state"]["own_hand"]:
                assert str(card["id"]) not in views[1 - seat]["characteristics"]
        public = {row["id"]: row for row in state["public_objects"]}
        stack_ids = {row["object"] for row in view["stack"]}
        stack = []
        for item in view["stack"]:
            kind, details = variant(item["kind"])
            row = {"id": item["object"], "controller": roles[item["controller"]], "targets": []}
            if "source" in details:
                row.update(kind="triggered" if "Trigger" in kind else "activated",
                           card=details["source_card"], card_id=details["source"])
            else:
                object_id = item["object"]
                source = public[object_id]
                assert not source.get("spell_copy") and source["zone"] == "Stack"
                types = view["characteristics"][str(object_id)]["types"]
                assert types == other["characteristics"][str(object_id)]["types"]
                row.update(kind="spell", card=source["card"], card_id=object_id,
                           owner=roles[source["owner"]], types=types)
            if target := details.get("target"):
                if "Player" in target:
                    row["targets"].append({"player": roles[target["Player"]]})
                else:
                    object_id = target["Object"]
                    row["targets"].append({"stack" if object_id in stack_ids else "zone": object_id})
            stack.append(row)

        zones = []
        objects = [obj for obj in public.values() if obj["zone"] != "Stack"]
        objects.extend(card for seat in order for card in views[seat]["state"]["own_hand"])
        for obj in objects:
            row = {field: obj[field] for field in ("id", "zone", "card")}
            row["owner"] = roles[obj["owner"]]
            if obj["zone"] == "Battlefield":
                row.update(controller=roles[obj["controller"]], tapped=obj["tapped"])
                chars = view["characteristics"][str(obj["id"])]
                assert chars == other["characteristics"][str(obj["id"])]
                if chars["stats"] is not None:
                    row["stats"] = chars["stats"]
                if obj["card"] == TALENT:
                    row["level"] = obj["class_level"]
                if obj["attached_to"] is not None:
                    row["attached_to"] = obj["attached_to"]
                if obj["token"]:
                    [subtype] = chars["subtypes"]
                    row.update(token=True, colors=chars["colors"], token_subtype=subtype)
            zones.append(row)
        checkpoints[label] = {
            "stack": stack, "zones": zones,
            "mana": [view["mana"][seat] for seat in order],
            "life": [state["life"][seat] for seat in order],
            "spells_cast": [view["turn"]["spells_cast"][seat] for seat in order],
        }

    probes = {}
    for name, prompt in evidence["force_probes"].items():
        view = recording["checkpoints"][steps[name]]["observations"][order[1]]
        assert prompt["actor"] == view["state"]["priority"] == caster
        assert prompt["cost"] == {"required": [0, 2, 0, 0, 0, 0], "generic": 1}
        assert prompt["alternative"]["ExileCard"]["life"] == 0
        probes[name] = {
            "printed_cost": "{1}{U}{U}",
            "targets": [target["Object"] for target in prompt["targets"]],
            "pitch_candidates": prompt["alternative"]["ExileCard"]["candidates"],
        }

    payments = {}
    for label, index in evidence["payments"].items():
        decision = decisions[index]
        action, detail = variant(decision["action"])
        if action == "PayWithManaAbilities":
            action, detail = variant(detail["action"])
        seat = 0 if decision["actor"] == "One" else 1
        life = [recording["checkpoints"][i]["observations"][seat]["state"]["life"][seat]
                for i in (index, index + 1)]
        payment = {"mana_spent": detail.get("payment", [0] * 6), "life_paid": life[0] - life[1]}
        if action == "CastAlternative":
            key, cost = variant(detail["alternative"])
            if key == "ExileCard":
                payment["exile_card"] = cost["card"]
            elif key == "ReturnLand":
                payment["returned_land"] = cost["land"]
            else:
                raise ValueError(f"unexpected alternative cost {key}")
        payments[label] = payment

    result = {
        "setup_ids": list(range(1, len(recording["case"]["setup"]["objects"]) + 1)),
        "checkpoints": checkpoints, "force_probes": probes, "payments": payments,
    }
    if prompt := evidence["attach"]:
        index = steps["flurry-resolved"] - 1
        assert recording["checkpoints"][index]["resolution_prompt"] == prompt
        action = decisions[index]["action"]["Resolve"]["choice"]["Attach"]
        result["attach"] = {"actor": roles[prompt["Attach"]["actor"]], "accept": action["attach"]}
    if prompt := evidence["return_target"]:
        index = steps["return-trigger"] - 2
        assert recording["checkpoints"][index]["trigger_target_prompt"] == prompt
        result["return_targets"] = [target["Object"] for target in prompt["targets"]]
    return result


class Identities:
    """Label local identities by first appearance, preserving continuity across points."""

    def __init__(self):
        self.labels = {}
        self.counts = Counter()

    def remember(self, raw_id, *parts):
        if raw_id not in self.labels:
            prefix = "/".join(parts)
            self.counts[prefix] += 1
            self.labels[raw_id] = f"{prefix}#{self.counts[prefix]}"


def card_name(name):
    return {"Monk": "Monk Token", "Otter": "Otter Token"}.get(name, name)


def normalize(trace, steps):
    zone_ids, stack_ids = Identities(), Identities()
    zone_refs = {}
    points = trace["checkpoints"]
    result = {"checkpoints": {}}
    setup = {row.get("physical_id", row["id"]): row for row in points["setup"]["zones"]}
    assert set(setup) == set(trace["setup_ids"])
    for raw in trace["setup_ids"]:
        row = setup[raw]
        zone_ids.remember((row["zone"], row["id"]), row["owner"], row["zone"], card_name(row["card"]))

    for step in [*steps, *sorted(points.keys() - set(steps))]:
        if step not in points:
            continue
        point = points[step]
        local_zones = {}
        for obj in point["zones"]:
            key = (obj["zone"], obj["id"])
            zone_ids.remember(key, obj["owner"], obj["zone"], card_name(obj["card"]))
            local_zones[obj["id"]] = zone_ids.labels[key]
            zone_refs.setdefault(obj["id"], zone_ids.labels[key])
        for item in point["stack"]:
            name = card_name(item["card"])
            stack_ids.remember(item["id"], item["controller"], item["kind"], name)
            if item["kind"] == "spell":
                zone_ids.remember(("Stack", item["card_id"]), item["owner"], "Stack", name)
        stack = []
        for item in point["stack"]:
            row = {key: item[key] for key in ("controller", "kind")}
            row.update(id=stack_ids.labels[item["id"]], card=card_name(item["card"]))
            if item["kind"] == "spell":
                row.update(owner=item["owner"], types=sorted(t.lower() for t in item["types"]),
                           source=zone_ids.labels["Stack", item["card_id"]])
            else:
                row["source"] = local_zones[item["card_id"]]
            row["targets"] = [
                {"stack": stack_ids.labels[target["stack"]]} if "stack" in target else
                {"zone": local_zones[target["zone"]]} if "zone" in target else target
                for target in item["targets"]
            ]
            stack.append(row)

        zones = []
        for obj in point["zones"]:
            row = {key: value for key, value in obj.items() if key not in
                   ("id", "physical_id", "prowess")}
            row.update(id=local_zones[obj["id"]], card=card_name(obj["card"]))
            if "attached_to" in row:
                row["attached_to"] = local_zones[row["attached_to"]]
            if "colors" in row:
                row["colors"] = sorted(color.lower() for color in row["colors"])
            zones.append(row)
        result["checkpoints"][step] = {
            "stack": stack, "zones": sorted(zones, key=lambda row: row["id"]),
            **{key: point[key] for key in ("mana", "life", "spells_cast")},
        }

    result["force_probes"] = {
        label: {"printed_cost": prompt["printed_cost"],
                "targets": sorted(stack_ids.labels[raw] for raw in prompt["targets"]),
                "pitch_candidates": sorted(zone_refs[raw] for raw in prompt["pitch_candidates"])}
        for label, prompt in trace["force_probes"].items()
    }
    if "force_pitch_at_payment" in trace:
        result["force_pitch_at_payment"] = sorted(zone_refs[raw] for raw in trace["force_pitch_at_payment"])
    if "force_targets_at_announcement" in trace:
        final_probe = next(reversed(trace["force_probes"].values()))
        announced = sorted(stack_ids.labels[raw] for raw in trace["force_targets_at_announcement"])
        if announced != sorted(stack_ids.labels[raw] for raw in final_probe["targets"]):
            result["force_targets_at_announcement"] = announced
    result["payments"] = {
        label: {key: zone_refs[value] if key in ("exile_card", "returned_land") else value
                for key, value in payment.items()}
        for label, payment in trace["payments"].items()
    }
    if "return_targets" in trace:
        result["return_targets"] = sorted(zone_refs[raw] for raw in trace["return_targets"])
    if "attach" in trace:
        result["attach"] = trace["attach"]
    return result


def transfers(case, trace):
    """Retain transient card IDs and native physical lineage across a zone move."""
    if case == "cutter-equip":
        return {}
    moves = [(FORCE, "caster", "setup", "Hand", "force-cast", "Stack"),
             (FORCE, "caster", "force-cast", "Stack", "force-resolved", "Graveyard")]
    if case != "talent-spell":
        moves.append(("Ponder", "caster", "setup", "Hand", "force-cast", "Exile"))
    if case in ("talent-spell", "talent-levels"):
        moves.append((TALENT, "active", "setup", "Hand", "talent-spell", "Stack"))
    moves.extend({
        "cutter-flurry": [
            (CUTTER, "active", "setup", "Hand", "cutter-and-flurry", "Stack"),
            (CUTTER, "active", "cutter-and-flurry", "Stack", "force-resolved", "Exile"),
        ],
        "talent-spell": [(TALENT, "active", "talent-spell", "Stack", "force-resolved", "Exile")],
        "talent-levels": [
            (TALENT, "active", "talent-spell", "Stack", "entry-trigger", "Battlefield"),
            ("Daze", "active", "return-trigger", "Graveyard", "return-resolved", "Hand"),
            ("Daze", "active", "return-resolved", "Hand", "daze-and-triggers", "Stack"),
            ("Daze", "active", "daze-and-triggers", "Stack", "force-resolved", "Exile"),
            ("Island", "active", "bolt-cast", "Battlefield", "daze-and-triggers", "Hand"),
        ],
    }[case])

    def obj(label, zone, card, owner):
        point = trace["checkpoints"].get(label, {})
        if zone == "Stack":
            matches = [r for r in point.get("stack", []) if r["kind"] == "spell"]
        else:
            matches = [r for r in point.get("zones", []) if r["zone"] == zone]
        return [r for r in matches if r["card"] == card and r["owner"] == owner]

    result = {}
    for card, owner, start, origin, end, destination in moves:
        before = obj(start, origin, card, owner)
        after = obj(end, destination, card, owner)
        key = f"{card} {origin} to {destination}"
        if len(before) != 1 or len(after) != 1:
            result[key] = {"before_count": len(before), "after_count": len(after)}
            continue
        before, after = before[0], after[0]
        old, new = before.get("card_id", before["id"]), after.get("card_id", after["id"])
        row = {"before_id": old, "after_id": new, "zone_id_changed": old != new,
               "start": start, "end": end}
        if "physical_id" in before:
            row["physical_id_unchanged"] = before["physical_id"] == after["physical_id"]
        if destination == "Stack":
            row["stack_id"] = after["id"]
        result[key] = row
    return result


def digest_inputs(paths):
    return {str(path.relative_to(ROOT)): sha(path) for path in paths}


def read_validation(runs, specs):
    receipt = {
        "base_commit": (runs["rust"] / "project.revision").read_text().strip(),
        "sources_sha256": digest_inputs([
            FIXTURE, FEATURED, PINS, ROOT / "Cargo.lock",
            ROOT / "data/oracle/oracle-cards-20261114220204.jsonl.gz",
            ROOT / "data/rules/MagicCompRules-20261106.txt",
            ROOT / "crates/mtg-cards/src/spells_tokens_family.rs",
            ROOT / "tools/compare_damage_scenarios.py",
            *(ROOT / "crates/mtg-runner/src/session" / f"q02_{name}.rs"
              for name in ("counter_tests", "negation_abilities")),
            *sorted(path for path in TOOLS.rglob("*") if path.suffix in (".py", ".sh", ".java")),
        ]),
        "oracle_identities": {
            FORCE: "ac2173f9-f223-440a-9231-fd98762bdc6f",
            CUTTER: "46b1a169-bc32-47bf-b379-fa0c3d13878f",
            TALENT: "00c1788d-c52f-4839-9cd8-11fb86c418b6",
        },
        "runs": {},
        "isolation": "Serial offline builds under the common Git lock, headless in-process actions, desktop sockets unset",
    }
    expected = sorted(f"{spec['name']}-{seat}.json" for spec in specs for seat in ("One", "Two"))
    pins = load(PINS)
    reports = {}
    for engine, run in runs.items():
        log = (run / "build-lock.log").read_text()
        exit_code = int((run / "exit").read_text())
        assert exit_code == 0, (engine, exit_code)
        assert "Acquired:" in log and "Released:" in log, engine
        assert (run / "project.revision").read_text().strip() == receipt["base_commit"], engine
        assert sha(run / "input.json") == sha(FIXTURE), engine
        row = {"exit": exit_code, "build_lock": log.splitlines()}
        receipt["runs"][engine] = row
        if engine == "rust":
            files = sorted(p.name for p in (run / "recordings").glob("*.json"))
            assert files == expected
            verified = (run / "verify.log").read_text().splitlines()
            assert len(verified) == len(files) * 2
            assert all(verified[i:i+2] == [name, "Rules replay verified"]
                       for i, name in zip(range(0, len(verified), 2), files))
            tests = (run / "tests.log").read_text()
            records = (load(run / "recordings" / name) for name in files)
            [(schema, source, content)] = {(r["schema"], r["engine_source_hash"], r["content_hash"])
                                           for r in records}
            row.update(rust=(run / "rustc.version").read_text().strip(),
                       cargo=(run / "cargo.version").read_text().strip(),
                       runner_sha256=(run / "runner.sha256").read_text().split()[0],
                       rules_schema=schema, engine_source_hash=source, content_hash=content,
                       tests_passed=sum(int(count) for count in re.findall(r"test result: ok\. (\d+) passed;", tests)),
                       replay_files={name: sha(run / "recordings" / name) for name in files},
                       step_files={name: sha(run / "steps" / name) for name in files})
            reports[engine] = {name: (run / name).read_text() for name in ("tests.log", "verify.log", "fmt.log", "build.log")}
        else:
            junit = ET.parse(run / "junit.xml").getroot()
            counts = {key: int(junit.attrib[key]) for key in ("tests", "failures", "errors", "skipped")}
            assert counts == {"tests": len(specs), "failures": 0, "errors": 0, "skipped": 0}, (engine, counts)
            assert (run / "revision").read_text().strip() == pins[engine]["revision"], engine
            adapter = TOOLS / engine / "MagicAiNegationAbilitiesTest.java"
            assert (run / "adapter.sha256").read_text().split()[0] == sha(adapter), engine
            row.update(revision=pins[engine]["revision"],
                       archive_sha256=(run / "archive.sha256").read_text().split()[0],
                       java=(run / "java.version").read_text().splitlines()[0],
                       maven=(run / "maven.version").read_text().splitlines()[0],
                       junit=counts, junit_sha256=sha(run / "junit.xml"),
                       class_hashes=(run / "classes.sha256").read_text().splitlines(),
                       native_source_hashes=(run / "card-sources.sha256").read_text().splitlines(),
                       projection_files={p.name: sha(p) for p in sorted((run / "projection").glob("*.json"))})
            reports[engine] = {name: (run / name).read_text() for name in ("maven.log", "junit.xml", "card-sources-check.log")}
    return receipt, reports


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ("rust", "forge", "xmage", "output"):
        parser.add_argument(arg, type=Path)
    args = parser.parse_args()
    runs = {name: getattr(args, name) for name in ("rust", *ENGINES)}
    specs = load(FIXTURE)
    receipt, reports = read_validation(runs, specs)
    comparison = {"cases": {}, "shared_checkpoints": 0, "state_or_decision_mismatches": 0,
                  "native_zone_identity_mismatches": 0}
    raw = {"cases": {}, "reports": reports}
    for spec in specs:
        case = spec["name"]
        rust, stepped = {}, {}
        for seat in ("One", "Two"):
            file = f"{case}-{seat}.json"
            recording = (args.rust / "recordings" / file).read_text()
            evidence = (args.rust / "steps" / file).read_text()
            rust[seat] = {"recording_json": recording, "steps_json": evidence}
            stepped[seat] = project_rust(json.loads(recording), json.loads(evidence))
        steps = list(stepped["One"]["checkpoints"])
        baseline = normalize(stepped["One"], steps)
        assert baseline == normalize(stepped["Two"], steps), case
        rust_transfers = transfers(case, stepped["One"])
        assert all(row["zone_id_changed"] for row in rust_transfers.values()), case
        native_json = {engine: (runs[engine] / "projection" / f"{case}.json").read_text() for engine in ENGINES}
        native = {engine: json.loads(data) for engine, data in native_json.items()}
        row = {"rust_seats_agree": True, "checkpoint_order": steps, "native": {}}
        comparison["cases"][case] = row
        comparison["shared_checkpoints"] += len(set(steps).intersection(*(n["checkpoints"] for n in native.values())))
        raw["cases"][case] = {"rust": rust, "native_projection_json": native_json}
        for engine, trace in native.items():
            normalized = normalize(trace, steps)
            payment_candidates = normalized.pop("force_pitch_at_payment", None)
            state_diff = differences(normalized, baseline)
            native_moves = transfers(case, trace)
            identity_diff = {
                key: {"native": value, "rust": rust_transfers[key]}
                for key, value in native_moves.items()
                if not value.get("zone_id_changed") or not value.get("physical_id_unchanged")
            }
            engine_row = {"state_or_decision_differences": state_diff,
                          "zone_identity_differences": identity_diff, "zone_transfers": native_moves}
            row["native"][engine] = engine_row
            if payment_candidates is not None:
                cast_window = steps[steps.index("force-cast") - 1]
                offered = baseline["force_probes"][cast_window]["pitch_candidates"]
                engine_row["pitch_candidates_at_payment"] = payment_candidates
                state_diff.extend(differences(payment_candidates, offered, "/force_pitch_at_payment"))
            comparison["state_or_decision_mismatches"] += len(state_diff)
            comparison["native_zone_identity_mismatches"] += len(identity_diff)

    args.output.mkdir()
    (args.output / "comparison.json").write_text(json.dumps(comparison, indent=2) + "\n")
    packet = gzip.compress(json.dumps(raw, ensure_ascii=False).encode(), mtime=0)
    (args.output / "raw.json.gz").write_bytes(packet)
    receipt["evidence_sha256"] = {name: sha(args.output / name) for name in ("comparison.json", "raw.json.gz")}
    (args.output / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print(f"{comparison['shared_checkpoints']} shared checkpoints; "
          f"{comparison['state_or_decision_mismatches']} state/decision differences; "
          f"{comparison['native_zone_identity_mismatches']} native zone identity differences")
    return int(bool(comparison["state_or_decision_mismatches"] or comparison["native_zone_identity_mismatches"]))


if __name__ == "__main__":
    raise SystemExit(main())
