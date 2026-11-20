#!/usr/bin/env python3
"""Compare the actual role-normalized traces and retain raw and semantic diffs."""

import argparse
from difflib import diff_bytes, unified_diff
import json
from pathlib import Path


def formatted(value):
    return (json.dumps(value, indent=2, sort_keys=True) + "\n").encode("utf-8")


def save_diff(path, left, right):
    left_name, left_data = left
    right_name, right_data = right
    path.write_bytes(
        b"".join(
            diff_bytes(
                unified_diff,
                left_data.splitlines(keepends=True),
                right_data.splitlines(keepends=True),
                left_name.encode("utf-8"),
                right_name.encode("utf-8"),
            )
        )
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("native", type=Path)
    parser.add_argument("rust", type=Path)
    parser.add_argument("out", type=Path)
    args = parser.parse_args()

    fixture = Path(__file__).resolve().parents[2] / "fixtures/card04-card22"
    upkeep = json.loads((fixture / "bauble-upkeep.json").read_bytes())
    args.out.mkdir()
    summary = {}
    for branch in ("keep", "shuffle"):
        historical = json.loads((fixture / "xmage" / f"{branch}.json").read_bytes())
        added = upkeep[branch]
        if historical.keys() & added.keys():
            raise ValueError(f"{branch}: a continuation overwrites a historical entry")
        expected = historical | added
        paths = {
            "forge": args.native / "forge/traces" / f"{branch}.json",
            "xmage": args.native / "xmage/traces" / f"{branch}.json",
            "rust-One": args.rust / f"bauble-after-cantrips-{branch}-One.trace.json",
            "rust-Two": args.rust / f"bauble-after-cantrips-{branch}-Two.trace.json",
        }
        raw = {name: path.read_bytes() for name, path in paths.items()}
        values = {name: json.loads(data) for name, data in raw.items()}
        values["expected"] = expected
        checks = {}
        for left, right in (
            ("expected", "forge"),
            ("forge", "xmage"),
            ("xmage", "rust-One"),
            ("xmage", "rust-Two"),
        ):
            stem = args.out / f"{branch}-{left}-vs-{right}"
            if left in raw:
                save_diff(stem.with_suffix(".raw.diff"), (left, raw[left]), (right, raw[right]))
            before, after = formatted(values[left]), formatted(values[right])
            save_diff(
                stem.with_suffix(".json.diff"),
                (left, before),
                (right, after),
            )
            checks[f"{left}-vs-{right}"] = before == after
        summary[branch] = {"historical": len(historical), "upkeep": len(added), "equal": checks}

    report = formatted(summary)
    (args.out / "comparison.json").write_bytes(report)
    print(report.decode("utf-8"), end="")
    return 0 if all(all(branch["equal"].values()) for branch in summary.values()) else 1


if __name__ == "__main__":
    raise SystemExit(main())
