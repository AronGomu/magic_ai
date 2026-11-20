#!/usr/bin/env python3
"""Compare role-relative Meltdown checkpoints without substituting expected states."""
import argparse
import json
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("windows", "rust", "forge", "xmage", "output"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()

    windows = json.loads(args.windows.read_text())
    comparison = {}
    for window in windows:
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
                    checkpoint: {"rust": expected.get(checkpoint), engine: result.get(checkpoint)}
                    for checkpoint in sorted(expected.keys() | result.keys())
                    if checkpoint not in expected or checkpoint not in result
                    or expected[checkpoint] != result[checkpoint]
                }
                engines[engine] = {
                    "status": "different" if differences else "match",
                    "differences": differences,
                }
            comparison[name] = engines

    args.output.write_text(json.dumps(comparison, indent=2, sort_keys=True) + "\n")
    results = [result for engines in comparison.values() for result in engines.values()]
    matches = sum(result["status"] == "match" for result in results)
    print(f"{matches}/{len(results)} Meltdown native comparisons match")
    return int(matches != len(results))


if __name__ == "__main__":
    raise SystemExit(main())
