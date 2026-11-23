#!/usr/bin/env python3
"""Compare recorded threshold-boundary mana production across three engines."""
import argparse
import hashlib
import json
import re
from pathlib import Path
from xml.etree import ElementTree

ROW = re.compile(r"^CABAL_PROBE seat=([01]) count=([67]) produced=(\d+)$", re.M)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def native(directory):
    report, = (directory / "reports").glob("TEST-*MagicAiCabalRitualTest.xml")
    suite = ElementTree.parse(report).getroot()
    tests = {"tests": "4", "errors": "0", "failures": "0", "skipped": "0"}
    if (directory / "exit").read_text().strip() != "0" or any(
        suite.get(key) != value for key, value in tests.items()
    ):
        raise ValueError(f"{report}: native suite did not pass every case")
    traces = [row for node in suite.iter("system-out") for row in ROW.findall(node.text or "")]
    rows = {(int(seat), int(count)): int(mana) for seat, count, mana in traces}
    if len(traces) != 4 or len(rows) != 4:
        raise ValueError(f"{report}: missing or duplicate observations")
    return rows, {
        "revision": (directory / "reference.revision").read_text().strip(),
        "report_sha256": digest(report),
    }


def rust(directory):
    rows = {}
    hashes = {}
    for seat, actor in enumerate(("One", "Two")):
        for count, label in ((6, "six"), (7, "seven")):
            record = directory / f"cabal-ritual-{actor}-{label}-human-play.json"
            data = json.loads(record.read_text())
            observation = data["checkpoints"][3]["observations"][seat]
            pool = observation["mana"][seat]
            if observation["stack"] or sum(pool) != pool[2] or any(observation["mana"][1 - seat]):
                raise ValueError(f"{record}: unexpected resolution checkpoint")
            rows[seat, count] = pool[2]
            hashes[record.name] = digest(record)
    return rows, hashes


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for engine in ("rust", "forge", "xmage"):
        parser.add_argument(engine, type=Path)
    args = parser.parse_args()
    expected, hashes = rust(args.rust)
    forge, forge_receipt = native(args.forge)
    xmage, xmage_receipt = native(args.xmage)
    if expected != forge or expected != xmage:
        raise ValueError(f"Different threshold outcomes: Rust={expected}, Forge={forge}, XMage={xmage}")
    print(json.dumps({
        "cases": [
            {"caster_seat": seat + 1, "graveyard_cards": count, "black_mana": mana}
            for (seat, count), mana in sorted(expected.items())
        ],
        "rust_recording_sha256": hashes,
        "forge": forge_receipt,
        "xmage": xmage_receipt,
    }, indent=2))


if __name__ == "__main__":
    main()
