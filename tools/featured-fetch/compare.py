#!/usr/bin/env python3
"""Compare only the shared featured-fetch projections from completed runs."""

import argparse
import hashlib
import json
from pathlib import Path
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[2]
FIXTURE = ROOT / "fixtures/featured-fetch/search.json"


def check_native(engine, attempt, class_name, count):
    inputs = FIXTURE.read_bytes()
    pins = json.loads((ROOT / "data/reference-engines.json").read_bytes())
    if (attempt / "input.json").read_bytes() != inputs:
        raise ValueError(f"{engine} fixture differs from the current input")
    if (attempt / f"{engine}.revision").read_text().strip() != pins[engine]["revision"]:
        raise ValueError(f"{engine} reference revision differs from the pin")
    adapter = ROOT / f"tools/featured-fetch/{engine}/{class_name}.java"
    hashes = [line.split()[0] for line in (attempt / f"{engine}-inputs.sha256").read_text().splitlines()]
    if hashes != [hashlib.sha256(blob).hexdigest() for blob in (adapter.read_bytes(), inputs)]:
        raise ValueError(f"{engine} adapter or fixture digest differs from the recorded run")
    suite = ET.parse(attempt / f"{engine}.xml").getroot()
    counts = tuple(int(suite.attrib[key]) for key in ("tests", "failures", "errors", "skipped"))
    if counts != (count, 0, 0, 0):
        raise ValueError(f"{engine} tests/failures/errors/skips: {counts}")


def compare(rust, xmage, forge):
    inputs = FIXTURE.read_bytes()
    expected = {
        f"{row['ticket']}-{branch}.json"
        for row in json.loads(inputs)["fetches"]
        for branch in ("falls", "decline")
    }
    for engine, attempt in (("xmage", xmage), ("forge", forge)):
        check_native(engine, attempt, "MagicAiFeaturedFetchTest", len(expected))
    outputs = (rust, xmage / "xmage", forge / "forge")
    for directory in outputs:
        if {path.name for path in directory.glob("*.json")} != expected:
            raise ValueError(f"Unexpected projection set in {directory}")
    for name in sorted(expected):
        values = [json.loads((directory / name).read_bytes()) for directory in outputs]
        for engine, candidate in zip(("XMage", "Forge"), values[1:], strict=True):
            if candidate != values[0]:
                raise ValueError(f"{name} {engine} differs\nRust: {values[0]}\n{engine}: {candidate}")
        print(f"{name}: exact Rust, XMage and Forge projection agreement")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for option in ("rust", "xmage", "forge"):
        parser.add_argument(option, type=Path)
    args = parser.parse_args()
    compare(args.rust, args.xmage, args.forge)
