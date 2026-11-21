#!/usr/bin/env python3
"""Compare all authored Volatile Stormdrake checkpoints to both native projections."""
import argparse
import json
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("windows", "rust", "forge", "xmage", "output"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()

    comparison = {}
    for window in json.loads(args.windows.read_text()):
        for seat in ("One", "Two"):
            name = f"{window['name']}-{seat}"
            expected = json.loads((args.rust / f"{name}.json").read_text())
            engines = {}
            for engine in ("forge", "xmage"):
                path = getattr(args, engine) / f"{name}.json"
                if not path.is_file():
                    engines[engine] = {"status": "missing"}
                    continue
                result = json.loads(path.read_text())
                differences = {
                    key: {"rust": expected.get(key), engine: result.get(key)}
                    for key in sorted(expected.keys() | result.keys())
                    if key not in expected or key not in result or expected[key] != result[key]
                }
                engines[engine] = {
                    "status": "different" if differences else "match",
                    "differences": differences,
                }
            comparison[name] = engines

    args.output.write_text(json.dumps(comparison, indent=2, sort_keys=True) + "\n")
    results = [result for engines in comparison.values() for result in engines.values()]
    matched = sum(result["status"] == "match" for result in results)
    print(f"{matched}/{len(results)} Volatile Stormdrake native comparisons match")
    return int(matched != len(results))


if __name__ == "__main__":
    raise SystemExit(main())
