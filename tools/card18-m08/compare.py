#!/usr/bin/env python3
"""Check the common Bauble timing and retain exact checkpoint differences."""

import argparse
import gzip
import json
from pathlib import Path

BAUBLE = "Mishra's Bauble"
LOOK = {"source": BAUBLE, "controller": "One", "kind": "look", "target": "One"}
DRAW = {"source": BAUBLE, "controller": "One", "kind": "draw"}
HAZE = {"source": "Paradox Haze", "controller": "One", "kind": "trigger"}
SEATS = ("One", "Two")
TURN_BRANCHES = ("extra-turn", "skipped-turn")
BRANCHES = ("extra-upkeep", "skipped-upkeep", *TURN_BRANCHES)
ACTIVATION = {
    "extra-upkeep": (2, "Two", "Upkeep", 1),
    "skipped-upkeep": (1, "One", "PrecombatMain", 0),
    "extra-turn": (1, "One", "PrecombatMain", 1),
    "skipped-turn": (1, "One", "PrecombatMain", 1),
}


def load(root, name):
    path = root / (name + ".json")
    if path.exists():
        return json.loads(path.read_text())
    with gzip.open(f"{path}.gz", "rt") as stream:
        return json.load(stream)


def check(condition, message):
    if not condition:
        raise ValueError(message)


def assert_draw(before, after, seat):
    for i, (old, new) in enumerate(zip(before["players"], after["players"], strict=True)):
        drawn = int(i == seat)
        check(len(old["library"]) >= drawn, "expected a nonempty library for the draw")
        check(new["library"] == old["library"][drawn:], "wrong draw from ordered library")
        check(new["hand"] == sorted(old["hand"] + old["library"][:drawn]), "wrong card drawn")


def validate(case, engine, trace, *, corrected=False):
    points = trace["points"]
    activation, resolved = (points[key] for key in ("activation", "look_resolved"))
    for point in (activation, resolved):
        location = tuple(point[key] for key in ("turn", "active", "step", "upkeeps"))
        check(location == ACTIVATION[case], f"wrong activation window: {location}")
    check(activation["stack"] == [LOOK] and resolved["stack"] == [], "wrong look stack")
    check(activation["players"] == resolved["players"], "the look changed zones or life")
    caster = activation["players"][0]
    check(caster["graveyard"].count(BAUBLE) == 1, "Bauble was not sacrificed before priority")
    check(not any(name.startswith(BAUBLE + "|") for name in caster["battlefield"]), "Bauble stayed in play")
    check(trace["look"] == {"actor": "One", "card": caster["library"][0]}, "wrong private look")
    if engine != "forge":
        check(not activation["pending_bauble"] and resolved["pending_bauble"], "wrong scheduling boundary")

    upkeeps = {
        "extra-upkeep": [1, 2, 1, 1 if engine == "rust" else 2],
        "skipped-upkeep": [0, 0, 1, 1],
        "extra-turn": [1, 1, 1, 1],
        "skipped-turn": [1, 1, 1, 1],
    }[case]
    actives = ["One", "Two", "One", "Two"] if case.endswith("upkeep") else ["One", "One", "Two", "One"]
    fire = {
        "extra-upkeep": "turn_3_upkeep_1_begin",
        "skipped-upkeep": "turn_3_upkeep_1_begin",
        "extra-turn": "turn_2_upkeep_1_begin",
        "skipped-turn": "turn_2_upkeep_1_begin",
    }[case]
    if not corrected and (case, engine) == ("extra-upkeep", "xmage"):
        fire = "turn_2_upkeep_2_begin"
    if not corrected and (case, engine) == ("skipped-upkeep", "forge"):
        fire = None
    expected_keys = {"activation", "look_resolved"}
    for turn, (count, active) in enumerate(zip(upkeeps, actives, strict=True), 1):
        prefix = f"turn_{turn}_"
        previous = None
        for n in range(1, count + 1):
            key = prefix + f"upkeep_{n}"
            begin, end = (points[key + suffix] for suffix in ("_begin", "_end"))
            expected_keys.update((key + "_begin", key + "_end"))
            check(begin["step"] == end["step"] == "Upkeep", f"wrong step at {key}")
            check(begin["upkeeps"] == end["upkeeps"] == n, f"wrong ordinal at {key}")
            is_firing = key + "_begin" == fire
            if is_firing:
                check(begin["stack"] == [DRAW], f"missing untargeted Bauble draw at {key}")
                assert_draw(begin, end, 0)
                if engine != "forge":
                    check(not begin["pending_bauble"], f"Bauble remained delayed after stacking at {key}")
            else:
                haze = case == "extra-upkeep" and engine != "rust" and turn in (2, 4) and n == 1
                check(begin["stack"] == ([HAZE] if haze else []), f"unexpected upkeep stack at {key}")
                check([p["library"] for p in begin["players"]] == [p["library"] for p in end["players"]],
                      f"unexpected library change at {key}")
            check(end["stack"] == [], f"unresolved ability at {key}")
            previous = end
        if turn > 1:
            key = prefix + "draw"
            expected_keys.add(key)
            if previous is None:
                previous = points[f"turn_{turn - 1}_end"]
            check(points[key]["step"] == "Draw", f"wrong step at {key}")
            assert_draw(previous, points[key], SEATS.index(active))
        expected_keys.add(prefix + "main")
        if turn < 4:
            expected_keys.add(prefix + "end")
            check(points[prefix + "end"]["step"] == "End", f"wrong end step in turn {turn}")
        check(points[prefix + "main"]["step"] == "PrecombatMain", f"wrong main in turn {turn}")
        for key, point in points.items():
            if key.startswith(prefix):
                check(point["turn"] == turn and point["active"] == active, f"wrong active turn at {key}")
                check(point["extra_turn"] == (case == "extra-turn" and turn == 2), f"wrong extra turn flag at {key}")
                if "_upkeep_" not in key:
                    check(point["upkeeps"] == count, f"wrong upkeep count at {key}")
    check(set(points) == expected_keys, f"unexpected checkpoint keys: {sorted(set(points) ^ expected_keys)}")
    if engine == "rust" and case == "extra-upkeep":
        check(points["turn_2_upkeep_2_begin"]["pending_bauble"], "Bauble lost its pending draw")
    if engine != "forge" and case == "skipped-upkeep":
        check(points["turn_2_draw"]["pending_bauble"], "Bauble lost its pending draw")
    if engine != "rust" and case == "skipped-upkeep":
        two_main = points["turn_2_main"]["players"]
        check("Eon Hub|false" in points["turn_2_draw"]["players"][0]["battlefield"]
              and "Eon Hub" in two_main[0]["graveyard"] and "Disenchant" in two_main[1]["graveyard"],
              "Eon Hub removal was not observed after the skipped upkeep")
    if case == "extra-turn":
        check("Time Walk" in points["turn_1_main"]["players"][0]["graveyard"], "Time Walk did not resolve")
    if case == "skipped-turn":
        two_main = points["turn_1_main"]["players"][1]
        two_end = points["turn_1_end"]["players"][1]
        check(two_main["hand"] == ["Meditate"] and "Meditate" in two_end["graveyard"],
              "Meditate did not resolve")
        check(len(two_main["library"]) >= 4
              and two_end["hand"] == sorted(two_main["library"][:4])
              and two_end["library"] == two_main["library"][4:],
              "Meditate did not draw the first four cards")
    draws = [key for key, point in points.items() if DRAW in point["stack"]]
    check(draws == ([fire] if fire else []), f"wrong Bauble trigger locations: {draws}")
    return {
        "upkeeps_by_turn": upkeeps,
        "bauble_trigger": fire,
        "bauble_card": None if fire is None else points[fire]["players"][0]["library"][0],
        "final_caster_hand": points["turn_4_main"]["players"][0]["hand"],
    }


def projection(trace, *, include_pending, timing_only=False, through_turn=4):
    points = {}
    for name, point in trace["points"].items():
        if point["turn"] > through_turn:
            continue
        visible = {key: value for key, value in point.items() if key not in {"players", "pending_bauble"}}
        if include_pending:
            visible["pending_bauble"] = point["pending_bauble"]
        players = point["players"]
        if timing_only:
            visible["stack"] = [item for item in point["stack"] if item["source"] == BAUBLE]
            # Rust uses test-local upkeep schedulers. Compare ordered libraries
            # on those branches without treating the native support cards as equivalent.
            players = [{"library": p["library"]} for p in players]
        visible["players"] = dict(zip(SEATS, players, strict=True))
        points[name] = visible
    return {"look": trace["look"], "points": points}


def differences(left, right, path=""):
    if left == right:
        return {}
    if isinstance(left, dict) and isinstance(right, dict) and left.keys() == right.keys():
        return {
            name: diff
            for key in sorted(left)
            for name, diff in differences(left[key], right[key], f"{path}/{key}").items()
        }
    return {path: {"left": left, "right": right}}


def compare(forge, xmage, rust, *, corrected=False, eon_hub=False, printed_turns=False):
    corrected = corrected or eon_hub
    cases = BRANCHES
    if eon_hub:
        cases = ("skipped-upkeep",)
    elif printed_turns:
        cases = TURN_BRANCHES
    report = {}
    for case in cases:
        try:
            rust_case = "eon-hub" if eon_hub else case
            traces = {
                "forge": load(forge, case),
                "xmage": load(xmage, case),
                "rust-One": load(rust, rust_case + "-One"),
                "rust-Two": load(rust, rust_case + "-Two"),
            }
            check(traces["rust-One"] == traces["rust-Two"], "Rust seat role projections differ")
            observed = {}
            for engine, trace in traces.items():
                try:
                    observed[engine] = validate(case, engine.split("-")[0], trace, corrected=corrected)
                except (KeyError, ValueError) as error:
                    raise ValueError(f"{engine}: {error}") from error
            pairs = {}
            engines = [("forge", "xmage"), ("forge", "rust-One"), ("xmage", "rust-One")]
            if eon_hub or printed_turns:
                engines.extend((("forge", "rust-Two"), ("xmage", "rust-Two")))
            for a, b in engines:
                timing_only = not eon_hub and b.startswith("rust") and case.endswith("upkeep")
                through = 3 if timing_only and case == "extra-upkeep" else 4
                options = dict(include_pending=a != "forge", timing_only=timing_only, through_turn=through)
                left, right = (projection(traces[k], **options) for k in (a, b))
                diff = differences(left, right)
                if corrected or case.endswith("turn") or (case == "extra-upkeep" and a == "forge" and timing_only):
                    check(not diff, f"{a} and {b} diverged: {diff}")
                pairs[f"{a} vs {b}"] = {
                    "fields": "timing, Bauble stack and libraries" if timing_only else "all common fields",
                    "through_turn": through,
                    "differences": diff,
                }
            report[case] = {"observed": observed, "comparisons": pairs}
        except (KeyError, ValueError) as error:
            raise ValueError(f"{case}: {error}") from error
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("forge", type=Path, help="Forge trace directory")
    parser.add_argument("xmage", type=Path, help="XMage trace directory")
    parser.add_argument("rust", type=Path, help="Rust trace directory")
    parser.add_argument("output", type=Path)
    parser.add_argument("--expected", type=Path, help="verify the exact retained report")
    variant = parser.add_mutually_exclusive_group()
    variant.add_argument("--corrected", action="store_true", help="require agreement at all common checkpoints")
    variant.add_argument("--eon-hub", action="store_true", help="compare printed Rust Eon Hub with the corrected skipped-upkeep traces")
    variant.add_argument("--printed-turns", action="store_true", help="compare Time Walk and Meditate in both Rust seat orientations")
    args = parser.parse_args()
    report = compare(
        args.forge, args.xmage, args.rust,
        corrected=args.corrected, eon_hub=args.eon_hub, printed_turns=args.printed_turns,
    )
    args.output.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    if args.expected:
        check(report == json.loads(args.expected.read_text()), f"comparison changed: {args.output}")
    for case, result in report.items():
        draw = {engine: row["bauble_trigger"] for engine, row in result["observed"].items()}
        print(f"{case}: {draw}")


if __name__ == "__main__":
    main()
