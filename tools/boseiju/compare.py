#!/usr/bin/env python3
"""Compare public and role-private projections for the authored Boseiju cases."""
import argparse
import json
from pathlib import Path


def compare(reference, candidate):
    return [
        {"field": name, "rust": reference.get(name), "native": candidate.get(name)}
        for name in sorted(reference.keys() | candidate.keys())
        if reference.get(name) != candidate.get(name)
    ]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("input", "rust", "forge", "xmage", "output"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    spec = json.loads(args.input.read_text())
    results = {}
    for window in spec["windows"]:
        name = window["name"]
        filename = f"{name}.json"
        reference = json.loads((args.rust / filename).read_text())
        results[name] = {}
        for engine in ("forge", "xmage"):
            path = getattr(args, engine) / filename
            if path.is_file():
                differences = compare(reference, json.loads(path.read_text()))
                result = {"status": "different" if differences else "agree", "differences": differences}
            else:
                result = {"status": "missing"}
            results[name][engine] = result
    with args.output.open("x") as report:
        json.dump(results, report, indent=2, sort_keys=True)
        report.write("\n")
    return int(any(result["status"] != "agree" for window in results.values() for result in window.values()))


if __name__ == "__main__":
    raise SystemExit(main())
