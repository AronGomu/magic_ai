#!/usr/bin/env python3
"""Require the same target choices and zone checkpoints in each seat and engine."""
import json
import sys
from pathlib import Path


def load(path):
    return json.loads(path.read_text())


def main():
    fixture, rust, forge, xmage, output = map(Path, sys.argv[1:])
    windows = {}
    for window in load(fixture)["windows"]:
        name = window["name"]
        expected = load(rust / f"{name}.json")
        compared = {}
        for engine, path in [("forge", forge), ("xmage", xmage)]:
            for seat in ["One", "Two"]:
                native = load(path / f"{name}-{seat}.json")
                if native != expected:
                    raise SystemExit(f"{name} {engine} {seat}: Rust {expected!r} != native {native!r}")
                compared[f"{engine}-{seat}"] = "match"
        windows[name] = {"native": compared, "checkpoint": expected}
    output.write_text(json.dumps(windows, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main()
