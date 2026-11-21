#!/usr/bin/env python3
"""Compare the complete, role-relative Unable to Scream projections."""
import argparse
import json
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("windows", "rust", "forge", "xmage", "output"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    cases = {
        f"{window['name']}-{seat}.json"
        for window in json.loads(args.windows.read_text())
        for seat in ("One", "Two")
    }
    for engine in ("rust", "forge", "xmage"):
        actual = {path.name for path in getattr(args, engine).glob("*.json")}
        if actual != cases:
            parser.error(f"{engine}: missing {sorted(cases - actual)}, unexpected {sorted(actual - cases)}")

    comparison = {}
    for name in sorted(cases):
        expected = json.loads((args.rust / name).read_text())
        comparisons = {}
        for engine in ("forge", "xmage"):
            native = json.loads((getattr(args, engine) / name).read_text())
            differences = {
                key: {"rust": expected.get(key), engine: native.get(key)}
                for key in sorted(expected.keys() | native.keys())
                if key not in expected or key not in native or expected[key] != native[key]
            }
            comparisons[engine] = {
                "status": "different" if differences else "match",
                "differences": differences,
            }
        comparison[Path(name).stem] = comparisons
    args.output.write_text(json.dumps(comparison, indent=2, sort_keys=True) + "\n")
    results = [row for engines in comparison.values() for row in engines.values()]
    matches = sum(row["status"] == "match" for row in results)
    print(f"{matches}/{len(results)} Unable to Scream native comparisons match")
    return int(matches != len(results))


if __name__ == "__main__":
    raise SystemExit(main())
