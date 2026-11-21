#!/usr/bin/env python3
"""Compare every role-relative Murktide Regent projection to both pinned engines."""
import argparse
import json
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for argument in ("windows", "rust", "forge", "xmage", "output"):
        parser.add_argument(argument, type=Path)
    args = parser.parse_args()
    windows = json.loads(args.windows.read_text())
    names = [f"{window['name']}-{seat}" for window in windows for seat in ("One", "Two")]
    paths = {"rust": args.rust, "forge": args.forge, "xmage": args.xmage}
    expected_files = {f"{name}.json" for name in names}
    assert len(expected_files) == len(names), "duplicate fixture names"
    unexpected = {
        engine: sorted({path.name for path in directory.glob("*.json")} - expected_files)
        for engine, directory in paths.items()
    }
    cases = {}
    for name in names:
        observations = {}
        for engine, directory in paths.items():
            path = directory / f"{name}.json"
            observations[engine] = json.loads(path.read_text()) if path.is_file() else None
        expected = observations["rust"]
        cases[name] = {}
        for engine in ("forge", "xmage"):
            native = observations[engine]
            if expected is None or native is None:
                cases[name][engine] = {"status": "missing", "rust": expected, engine: native}
                continue
            differences = {
                key: {"rust": expected.get(key), engine: native.get(key)}
                for key in sorted(expected.keys() | native.keys())
                if key not in expected or key not in native or expected[key] != native[key]
            }
            cases[name][engine] = {
                "status": "different" if differences else "match",
                "differences": differences,
            }
    matches = sum(row["status"] == "match" for case in cases.values() for row in case.values())
    total = 2 * len(names)
    report = {"matches": matches, "total": total, "unexpected_files": unexpected, "cases": cases}
    args.output.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    print(f"{matches}/{total} Murktide Regent native comparisons match")
    return int(matches != total or any(unexpected.values()))


if __name__ == "__main__":
    raise SystemExit(main())
