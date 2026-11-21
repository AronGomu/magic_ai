#!/usr/bin/env python3
"""Compare role-relative Prismari Charm checkpoints from Rust, Forge and XMage."""
import argparse
import json
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for argument in ("windows", "rust", "forge", "xmage", "output"):
        parser.add_argument(argument, type=Path)
    args = parser.parse_args()
    windows = json.loads(args.windows.read_text())
    names = [f"{window['name']}-{seat}.json" for window in windows for seat in ("One", "Two")]
    assert len(names) == len(set(names)), "duplicate fixture names"
    paths = {"rust": args.rust, "forge": args.forge, "xmage": args.xmage}
    unexpected = {
        engine: sorted({path.name for path in directory.glob("*.json")} - set(names))
        for engine, directory in paths.items()
    }

    cases = {}
    for name in names:
        rows = {}
        for engine, directory in paths.items():
            path = directory / name
            rows[engine] = json.loads(path.read_text()) if path.is_file() else None
        expected = rows["rust"]
        case = cases[Path(name).stem] = {}
        for engine in ("forge", "xmage"):
            found = rows[engine]
            if expected is None or found is None:
                case[engine] = {"status": "missing", "rust": expected, engine: found}
                continue
            differences = {
                key: {"rust": expected.get(key), engine: found.get(key)}
                for key in sorted(expected.keys() | found.keys())
                if key not in expected or key not in found or expected[key] != found[key]
            }
            case[engine] = {"status": "different" if differences else "match", "differences": differences}
    matches = sum(row["status"] == "match" for case in cases.values() for row in case.values())
    total = 2 * len(names)
    report = {"matches": matches, "total": total, "unexpected_files": unexpected, "cases": cases}
    args.output.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    print(f"{matches}/{total} Prismari Charm native comparisons match")
    return int(matches != total or any(unexpected.values()))


if __name__ == "__main__":
    raise SystemExit(main())
