#!/usr/bin/env python3
"""Compare printed Bauble checkpoints and preserve native information delivery."""
import argparse
import json
from pathlib import Path


def read(path):
    return json.loads(path.read_text())


def compare(fixture, directories, corrected=False):
    results = {}
    state = ("legal_targets", "activation", "after_look", "upkeep", "next_upkeep_stack")
    for window in fixture["windows"]:
        target = window["target"]
        eligible = (
            fixture["activator_hand"] if target == "Activator"
            else [] if window.get("empty_opponent")
            else fixture["opponent_hand"]
        )
        for seat in ("One", "Two"):
            name = f"{window['name']}-{seat}"
            traces = {engine: read(directory / f"{name}.json")
                      for engine, directory in directories.items()}
            checkpoints = {key: traces["rust"][key] for key in state}
            for engine, trace in traces.items():
                assert {key: trace[key] for key in state} == checkpoints, (name, engine, trace)

            # Each native engine samples independently. Verify membership and
            # delivery at the observation boundary without equating PRNGs.
            delivery = {engine: trace["delivery"] for engine, trace in traces.items()}
            for engine, seen in delivery.items():
                assert len(seen["Activator"]) == min(1, len(eligible)), (name, engine, seen)
                assert all(card in eligible for card in seen["Activator"]), (name, engine, seen)
            assert delivery["rust"]["Opponent"] == [], name
            assert delivery["xmage"]["Opponent"] == [], name
            assert delivery["forge"]["Opponent"] == ([] if corrected else delivery["forge"]["Activator"]), name
            notifications = traces["xmage"]["owner_notifications"]
            assert notifications == ([target] if eligible and not corrected else []), name

            differences = []
            if delivery["forge"]["Opponent"]:
                differences.append("Forge also sends the looked-at card to the nonactivating seat")
            if notifications == ["Opponent"]:
                differences.append("XMage privately tells the targeted opponent which card was seen")
            results[name] = {
                "matched_checkpoints": checkpoints,
                "delivery": delivery,
                "xmage_owner_notifications": notifications,
                "delivery_differences": differences,
            }
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for param in ("fixture", "rust", "forge", "xmage", "output"):
        parser.add_argument(param, type=Path)
    parser.add_argument("--corrected", action="store_true")
    args = parser.parse_args()
    report = compare(read(args.fixture), {"rust": args.rust, "forge": args.forge, "xmage": args.xmage}, args.corrected)
    with args.output.open("x") as out:
        json.dump(report, out, indent=2, sort_keys=True)
        out.write("\n")
    print(f"{len(report)} paired-seat windows match on the compared game checkpoints")
    print(f"{sum(bool(row['delivery_differences']) for row in report.values())} windows retain delivery differences")


if __name__ == "__main__":
    main()
