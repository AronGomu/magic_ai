#!/usr/bin/env python3
"""Compare the CARD18 upkeep draw-loss traces without dropping terminal zones."""

import argparse
from itertools import combinations
import json
from pathlib import Path

from compare import check, differences, load

BAUBLE = "Mishra's Bauble"
SEATS = ("One", "Two")


def expected_points(caster, opponent):
    def board(*, library=(), battlefield=0, graveyard=0, hand=()):
        return {
            "life": 20, "library": list(library), "hand": list(hand), "exile": [],
            "battlefield": [BAUBLE + "|false"] * battlefield, "graveyard": [BAUBLE] * graveyard,
        }

    def point(own, stack, *, upkeep=False):
        return {
            "turn": 2 if upkeep else 1, "active": opponent if upkeep else caster,
            **({"step": "Upkeep", "upkeep": 1} if upkeep else {"step": "PrecombatMain"}),
            "progress": "Active", "players": {caster: own, opponent: board()}, "stack": stack,
        }

    def entry(source, kind, **kwargs):
        return {"source": source, "kind": kind, "controller": caster, **kwargs}

    initial = board(library=["Island"], battlefield=2)
    sacrificed_one = board(library=["Island"], battlefield=1, graveyard=1)
    sacrificed_two = board(library=["Island"], graveyard=2)
    drew_island = board(hand=["Island"], graveyard=2)
    return {
        "initial": point(initial, []),
        "activation_1": point(sacrificed_one, [entry(1, "look", target=opponent)]),
        "look_resolved_1": point(sacrificed_one, []),
        "activation_2": point(sacrificed_two, [entry(2, "look", target=opponent)]),
        "look_resolved_2": point(sacrificed_two, []),
        "upkeep_ordered": point(sacrificed_two, [entry(1, "draw"), entry(2, "draw")], upkeep=True),
        "after_first_draw": point(drew_island, [entry(1, "draw")], upkeep=True),
        "before_loss": point(drew_island, [], upkeep=True),
    }


def validate(engine, trace, caster, opponent):
    check(trace["caster"] == caster, "the casting seat is mislabeled")
    check(trace["ordering"] == {"actor": caster, "offered": [1, 2]}, "unexpected ordering prompt")
    passes = [{"actor": actor, "top": source} for source in (2, 1) for actor in (opponent, caster)]
    check(trace["upkeep_passes"] == passes, "missing or unexpected upkeep priority pass")
    expected = expected_points(caster, opponent)
    before_loss = expected.pop("before_loss")
    points = trace["points"]
    pre_loss = {key: value for key, value in points.items() if key != "terminal"}
    check(pre_loss == expected, f"pre-loss checkpoints changed: {differences(expected, pre_loss)}")

    diagnostics = trace["diagnostics"]
    if engine in ("forge", "xmage"):
        check(diagnostics["before_loss"] == before_loss, "post-resolution/pre-loss state changed")
        check(diagnostics["empty_looks"] == [1, 2], "the two empty looks were not observed")
    if engine == "forge":
        check(diagnostics["loss_reason"] == "Milled", "Forge did not report an empty draw loss")
        check(diagnostics["end_reason"] == "AllOpponentsLost", "unexpected Forge end reason")
    if engine == "xmage":
        check(diagnostics["loser_has_left"] is True, "XMage did not process loser departure")
        check(diagnostics["draw_attempts"] == [
            {"source": 2, "requested": 1, "drawn": 1, "empty_draw": False},
            {"source": 1, "requested": 1, "drawn": 0, "empty_draw": True},
        ], "XMage did not observe one successful draw and then one failed draw")
    if engine == "rust":
        check(diagnostics["loss_draw_flags"] == [caster == seat for seat in SEATS],
              "the empty draw was not attributed to the caster")
    if engine in ("rust", "xmage"):
        check(diagnostics["pending"] == {
            "initial": [], "activation_1": [], "look_resolved_1": [1],
            "activation_2": [1], "look_resolved_2": [1, 2], "upkeep_ordered": [],
            "after_first_draw": [], "terminal": [],
        }, "delayed triggers did not queue or expire as expected")

    terminal = {**before_loss, "progress": f"Winner:{opponent}"}
    if engine == "xmage":
        terminal["players"] = {
            **terminal["players"], caster: {**terminal["players"][caster], "hand": [], "graveyard": []},
        }
    check(points["terminal"] == terminal,
          f"terminal checkpoint changed: {differences(terminal, points['terminal'])}")
    return pre_loss, points["terminal"]


def compare(directories):
    report = {}
    for caster, opponent in (SEATS, SEATS[::-1]):
        traces = {engine: load(path, caster) for engine, path in directories.items()}
        projections = {}
        for engine, trace in traces.items():
            try:
                projections[engine] = validate(engine, trace, caster, opponent)
            except (KeyError, ValueError) as error:
                raise ValueError(f"{caster} / {engine}: {error}") from error

        pairs = {}
        for left, right in combinations(traces, 2):
            left_pre, left_terminal = projections[left]
            right_pre, right_terminal = projections[right]
            pairs[f"{left} vs {right}"] = {
                "pre_loss_differences": differences(left_pre, right_pre),
                "terminal_differences": differences(left_terminal, right_terminal),
            }
        rust_points = traces["rust"]["points"]
        report[caster] = {
            "ordering": traces["rust"]["ordering"],
            "stack_bottom_to_top": [entry["source"] for entry in rust_points["upkeep_ordered"]["stack"]],
            "upkeep_passes": traces["rust"]["upkeep_passes"],
            "common_pre_loss_checkpoints": sorted(rust_points.keys() - {"terminal"}),
            "forge_vs_xmage_after_resolution_before_loss": differences(
                traces["forge"]["diagnostics"]["before_loss"], traces["xmage"]["diagnostics"]["before_loss"],
            ),
            "terminal": {key: value for key, value in rust_points["terminal"].items() if key != "players"},
            "comparisons": pairs,
        }
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for engine in ("forge", "xmage", "rust"):
        parser.add_argument(engine, type=Path, help=f"{engine} trace directory")
    parser.add_argument("output", type=Path)
    parser.add_argument("--expected", type=Path, help="verify the exact retained comparison")
    args = parser.parse_args()
    try:
        report = compare({engine: getattr(args, engine) for engine in ("forge", "xmage", "rust")})
        args.output.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
        if args.expected:
            check(report == json.loads(args.expected.read_text()), "retained comparison changed")
    except ValueError as error:
        raise SystemExit(str(error)) from error
    for caster, result in report.items():
        print(f"{caster}: {result['terminal']['progress']} in turn 2 upkeep 1 after the second Bauble draw")


if __name__ == "__main__":
    main()
