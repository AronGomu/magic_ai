#!/usr/bin/env python3
"""Compare shared fields from the Cage native probes and Rust Session replays."""
import argparse
import json
from pathlib import Path


def read(path):
    return json.loads(path.read_bytes())


def rust_search(record):
    actor = record["case"]["setup"]["active"]
    seat = ("One", "Two").index(actor)
    checkpoints = record["checkpoints"]
    search_windows = [
        cp["resolution_prompt"]["SearchLand"]["cards"]
        for cp in checkpoints if cp["resolution_prompt"]
    ]
    # The second fetch observes the first fetch's blocked card still in the library.
    creature = next(card for card in search_windows[1]
                    if card["card"] == "Dryad Arbor Entry Fixture")
    state = checkpoints[-1]["observations"][seat]["state"]
    forest = next(card for card in state["public_objects"]
                  if card["owner"] == actor and card["card"] == "Forest")
    return {
        "library_creature": creature["zone"],
        "library_noncreature": forest["zone"],
        "fetch_life": state["life"][seat],
    }


def compare(projections, fields):
    first = next(iter(projections.values()))
    return {
        "matches": all(data[field] == first[field]
                       for field in fields for data in projections.values()),
        "fields": {
            field: {name: data[field] for name, data in projections.items()} for field in fields
        },
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("recordings", "forge", "xmage", "output"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    result = {}
    for seat in ("One", "Two"):
        forge = read(args.forge / f"origins-{seat}.json")
        xmage = read(args.xmage / f"origins-{seat}.json")
        fetch = read(args.xmage / f"library-entry-{seat}.json")
        rust = rust_search(read(args.recordings / f"library-entry-{seat}.json"))
        result[f"cast-and-reanimate-{seat}"] = compare(
            {"forge": forge, "xmage": xmage},
            ("before_cage", "with_cage", "graveyard_creature", "reanimator_life"),
        )
        result[f"library-movement-{seat}"] = compare(
            {"forge": forge, "xmage": fetch, "rust": rust},
            ("library_creature", "library_noncreature"),
        )
        result[f"fetch-payment-{seat}"] = compare({"xmage": fetch, "rust": rust}, ("fetch_life",))
    args.output.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n")
    passed = sum(row["matches"] for row in result.values())
    print(f"{passed}/{len(result)} Cage comparisons match")
    return int(passed != len(result))


if __name__ == "__main__":
    raise SystemExit(main())
