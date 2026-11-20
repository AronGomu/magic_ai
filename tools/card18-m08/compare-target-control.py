#!/usr/bin/env python3
"""Check the stolen Bauble and player-hexproof checkpoints across three engines."""

import argparse
from itertools import combinations
import json
from pathlib import Path

from compare import BAUBLE, SEATS, check, differences, load

ENGINES = ("rust", "forge", "xmage")
BRANCHES = {
    "unprotected": (None, "Lightning Bolt"),
    "hexproof": ("Lazotep Plating", None),
    "veil": ("Veil of Summer", "Mountain"),
}


def validate(engine, trace, scenario, caster, owner):
    response, marker = BRANCHES[scenario]
    check((trace["scenario"], trace["caster"]) == (scenario, caster), "trace is mislabeled")
    check(trace["activation_targets"] == list(SEATS), "both players must be legal at activation")
    looks = [{"actor": caster, "player": owner, "cards": [marker]}] if marker else []
    check(trace["private_looks"] == looks, "private callback or observed card differs")

    main = ["initial", "control_cast", "control_resolved", "activated"]
    if response:
        main += ["response_cast", "response_resolved"]
        offered = [caster] if scenario == "hexproof" else list(SEATS)
        check(trace["response_targets"] == offered, "wrong legal players after the response")
    else:
        check("response_targets" not in trace, "unexpected response")
    main.append("look_finished")
    upkeep = ["upkeep", "upkeep_finished"]
    points = trace["points"]
    check(set(points) == set(main + upkeep), "missing or unexpected priority checkpoint")
    for keys, location in ((main, (1, caster, "PrecombatMain")), (upkeep, (2, owner, "Upkeep"))):
        for key in keys:
            check(tuple(points[key][k] for k in ("turn", "active", "step")) == location,
                  f"wrong time at {key}")

    control_item = {"kind": "control", "controller": caster, "target": "stolen"}
    look_item = {"kind": "look", "controller": caster, "source": "stolen", "target": owner}
    draw_item = {"kind": "draw", "controller": caster, "source": "stolen"}
    stacks = dict.fromkeys(main + upkeep, [])
    stacks.update(control_cast=[control_item], activated=[look_item], upkeep=[draw_item] if marker else [])
    if response:
        stacks["response_cast"] = [look_item, {"kind": "response", "controller": owner, "card": response}]
        stacks["response_resolved"] = [look_item]
    check({key: point["stack"] for key, point in points.items()} == stacks,
          "wrong stack order, target, source or controller")

    def on_battlefield(owner, controller):
        return {"owner": owner, "controller": controller, "zone": "Battlefield", "tapped": False}

    for key, point in points.items():
        if key in ("initial", "control_cast"):
            stolen = on_battlefield(owner, owner)
        elif key == "control_resolved":
            stolen = on_battlefield(owner, caster)
        else:
            stolen = {"owner": owner, "zone": "Graveyard"}
            check(point["players"][owner]["graveyard"].count(BAUBLE) == 1, "owner did not receive sacrifice")
            check(BAUBLE not in point["players"][caster]["graveyard"], "caster received the sacrifice")
        check(point["baubles"] == {"stolen": stolen, "spare": on_battlefield(caster, caster)},
              f"wrong Bauble state at {key}")
    if engine != "rust":
        check(trace["tap_actors"] == [caster], "activator did not tap the stolen Bauble exactly once")
    if engine != "forge":
        expected = dict.fromkeys(main + upkeep, [])
        expected["look_finished"] = [caster] if marker else []
        check(trace["pending"] == expected, "wrong delayed registration or consumption")

    after_response = points["response_resolved" if response else "activated"]["players"]
    after_look = points["look_finished"]["players"]
    check(after_response == after_look, "Bauble resolution moved cards or altered life")
    check(after_look[owner]["library"] == (["Mountain"] if scenario == "veil" else ["Lightning Bolt", "Mountain"]),
          "the response changed the target library incorrectly")
    check(after_look[owner]["hand"] == (["Lightning Bolt"] if scenario == "veil" else []),
          "wrong response draw")
    before_draw, after_draw = (points[key]["players"] for key in upkeep)
    check(before_draw[owner] == after_draw[owner], "owner's zones changed during the Bauble draw window")
    check(before_draw[caster]["library"] == ["Ponder", "Island"] and before_draw[caster]["hand"] == [],
          "caster drew before the trigger")
    check(after_draw[caster]["library"] == (["Island"] if marker else ["Ponder", "Island"])
          and after_draw[caster]["hand"] == (["Ponder"] if marker else []),
          "wrong upkeep draw")
    return {key: trace[key] for key in ("points", "activation_targets", "response_targets", "private_looks")
            if key in trace}


def compare(directories):
    report = {}
    for scenario in BRANCHES:
        for caster, owner in (SEATS, SEATS[::-1]):
            name = f"{scenario}-{caster}"
            projections = {}
            for engine, path in directories.items():
                try:
                    projections[engine] = validate(engine, load(path, name), scenario, caster, owner)
                except (KeyError, ValueError) as error:
                    raise ValueError(f"{name} / {engine}: {error}") from error
            for left, right in combinations(projections, 2):
                delta = differences(projections[left], projections[right])
                check(not delta, f"{name} / {left} vs {right}: {delta}")
            rust = projections["rust"]
            report[name] = {
                "exact_checkpoints": sorted(rust["points"]),
                "response_targets": rust.get("response_targets"),
                "looked_at": BRANCHES[scenario][1],
                "draw_to": caster if rust["points"]["upkeep"]["stack"] else None,
            }
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for engine in ENGINES:
        parser.add_argument(engine, type=Path, help=f"{engine} trace directory")
    parser.add_argument("output", type=Path)
    parser.add_argument("--expected", type=Path)
    args = parser.parse_args()
    try:
        report = compare({engine: getattr(args, engine) for engine in ENGINES})
        if args.expected:
            check(report == json.loads(args.expected.read_text()), "retained comparison changed")
        args.output.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    except (OSError, ValueError) as error:
        raise SystemExit(str(error))
    for name, row in report.items():
        print(f"{name}: {len(row['exact_checkpoints'])} exact checkpoints across Rust, Forge and XMage")


if __name__ == "__main__":
    main()
