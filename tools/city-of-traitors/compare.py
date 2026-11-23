#!/usr/bin/env python3
"""Compare the four City of Traitors windows across all three engines."""
import argparse
import json
from pathlib import Path

WINDOWS = frozenset(f"{case}-{seat}.json" for case in ("moon", "response") for seat in ("One", "Two"))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for engine in ("rust", "forge", "xmage"):
        parser.add_argument(engine, type=Path)
    args = parser.parse_args()
    for directory in (args.rust, args.forge, args.xmage):
        actual = {file.name for file in directory.glob("*.json")}
        if actual != WINDOWS:
            raise ValueError(f"{directory}: expected {sorted(WINDOWS)}, found {sorted(actual)}")
    for name in sorted(WINDOWS):
        rust = json.loads((args.rust / name).read_bytes())
        for engine in ("forge", "xmage"):
            actual = json.loads((getattr(args, engine) / name).read_bytes())
            if actual != rust:
                raise ValueError(f"{name} {engine}: {actual} differs from Rust {rust}")
    print(f"{len(WINDOWS)} windows matched Rust in each reference engine")


if __name__ == "__main__":
    main()
