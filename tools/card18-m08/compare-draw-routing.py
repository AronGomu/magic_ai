#!/usr/bin/env python3
"""Compare CARD18 draw routing, including exact differences at native checkpoints."""

import argparse
from copy import deepcopy
from itertools import combinations
import json
from pathlib import Path

from compare import SEATS, check, differences, load

ENGINES = ("rust", "forge", "xmage")
FIXTURE = Path(__file__).resolve().parents[2] / "fixtures/card18-m08/draw-routing.json"
SHARED = ("looks", "replacements", "targets", "ordering")


def projection(trace, caster):
    check(trace["caster"] == caster, "wrong physical seat")
    check(not trace["diagnostics"].get("game_over", False), "unexpected terminal game")
    shared = deepcopy({key: trace[key] for key in SHARED})
    # These native option lists represent unordered offers. Stack and response order are exact.
    for prompt in shared["replacements"]:
        if "offered" in prompt:
            prompt["offered"].sort()
    for prompt in shared["targets"]:
        prompt["offered_players"].sort()
    if shared["ordering"] is not None:
        shared["ordering"]["offered"].sort()
    return shared


def draw_events(points):
    """Derive each completed draw and drawer from adjacent zone checkpoints."""
    before = points["upkeep_start"]["players"]
    events = []
    phases = [name for name in ("after_draw_1", "after_draw_2", "draw_step", "next_turn_draw")
              if name in points]
    for name in phases:
        after = points[name]["players"]
        for seat in SEATS:
            old, new = before[seat], after[seat]
            if new["hand"] == old["hand"]:
                check(new["library"] == old["library"], f"{name} changed the library without a draw")
                continue
            top = old["library"][:1]
            check(bool(top) and new["hand"] == sorted(old["hand"] + top)
                  and new["library"] == old["library"][1:], f"{name} was not a single draw from top")
            events.append({"point": name, "player": seat, "card": top[0]})
        before = after
    return events


def compare(directories):
    fixture = json.loads(FIXTURE.read_text())
    report = {}
    for case_name in fixture["cases"]:
        for caster in SEATS:
            name = f"{case_name}-{caster}"
            try:
                traces = {engine: load(path, name) for engine, path in directories.items()}
                shared = {engine: projection(trace, caster) for engine, trace in traces.items()}
                points = {engine: trace["points"] for engine, trace in traces.items()}
                exact = set.intersection(*(set(p) for p in points.values()))
                deltas = {}
                for left, right in combinations(ENGINES, 2):
                    changes = differences(shared[left], shared[right], "/choices")
                    for key in sorted(points[left].keys() | points[right].keys()):
                        point_changes = differences(
                            points[left].get(key), points[right].get(key), f"/points/{key}"
                        )
                        if point_changes:
                            exact.discard(key)
                            changes.update(point_changes)
                    if changes:
                        deltas[f"{left}/{right}"] = changes
                draws = draw_events(points["rust"])
                reported = traces["xmage"]["diagnostics"]["drawn_events"]
                xmage_draws = [{key: event[key] for key in ("player", "card")}
                               for event in draw_events(points["xmage"])]
                event_changes = differences(xmage_draws, reported, "/drawn_events")
                if event_changes:
                    deltas["xmage/checkpoints-vs-events"] = event_changes
                report[name] = {
                    "exact_checkpoints": sorted(exact),
                    "differences": deltas,
                    "draws": draws,
                    "replacements": shared["rust"]["replacements"],
                    "observer_targets": shared["rust"]["targets"],
                }
            except (KeyError, ValueError) as error:
                raise ValueError(f"{name}: {error}") from error
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for engine in ENGINES:
        parser.add_argument(engine, type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--expected", type=Path)
    args = parser.parse_args()
    try:
        report = compare({engine: getattr(args, engine) for engine in ENGINES})
        args.output.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
        differing = [name for name, row in report.items() if row["differences"]]
        if args.expected:
            check(report == json.loads(args.expected.read_text()), "retained comparison changed")
        else:
            check(not differing, f"review exact differences in {args.output}: {', '.join(differing)}")
    except (OSError, ValueError) as error:
        raise SystemExit(str(error))
    print(f"{len(report)} scenarios, {sum(len(row['exact_checkpoints']) for row in report.values())} "
          f"exact checkpoints across Rust, Forge and XMage; {len(differing)} differing scenarios")


if __name__ == "__main__":
    main()
