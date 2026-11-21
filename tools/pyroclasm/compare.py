#!/usr/bin/env python3
"""Compare Pyroclasm's authored stack and public-state checkpoints."""
import argparse
import json
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("windows", "rust", "forge", "xmage", "output"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    comparisons = {}
    for window in json.loads(args.windows.read_text()):
        for seat in ("One", "Two"):
            name = f"{window['name']}-{seat}"
            filename = f"{name}.json"
            expected = json.loads((args.rust / filename).read_text())
            row = {}
            for engine in ("forge", "xmage"):
                path = getattr(args, engine) / filename
                if not path.is_file():
                    row[engine] = {"status": "missing"}
                    continue
                observed = json.loads(path.read_text())
                differences = {
                    key: {"rust": expected.get(key), engine: observed.get(key)}
                    for key in sorted(expected.keys() | observed.keys())
                    if key not in expected or key not in observed or expected[key] != observed[key]
                }
                row[engine] = {
                    "status": "different" if differences else "match",
                    "differences": differences,
                }
            comparisons[name] = row
    args.output.write_text(json.dumps(comparisons, indent=2, sort_keys=True) + "\n")
    results = [result for row in comparisons.values() for result in row.values()]
    matched = sum(result["status"] == "match" for result in results)
    print(f"{matched}/{len(results)} Pyroclasm native comparisons match")
    return int(matched != len(results))


if __name__ == "__main__":
    raise SystemExit(main())
