#!/usr/bin/env python3
"""Compare Dark Ritual production checkpoints from four casts in each engine."""
import argparse
import hashlib
import json
import re
from pathlib import Path
from xml.etree import ElementTree

TRACE = re.compile(r"^RITUAL_PROBE seat=([01]) countered=(true|false) produced=(\d+)$", re.M)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def native(directory):
    if (directory / "exit").read_text().strip() != "0":
        raise ValueError(f"{directory}: failed native run")
    report, = (directory / "reports").glob("TEST-*MagicAiDarkRitualTest.xml")
    suite = ElementTree.parse(report).getroot()
    if any(suite.get(name) != value for name, value in {
        "tests": "4", "errors": "0", "failures": "0", "skipped": "0",
    }.items()):
        raise ValueError(f"{report}: incomplete native suite")
    matches = [
        match for output in suite.iter("system-out")
        for match in TRACE.findall(output.text or "")
    ]
    rows = {(int(seat), countered == "true"): int(mana) for seat, countered, mana in matches}
    if len(matches) != 4 or len(rows) != 4:
        raise ValueError(f"{report}: missing or duplicate cast cases")
    return rows, {
        "revision": (directory / "reference.revision").read_text().strip(),
        "report_sha256": digest(report),
    }


def rust(directory):
    rows = {}
    hashes = {}
    for record in sorted(directory.glob("dark-ritual-*-human-play.json")):
        data = json.loads(record.read_text())
        actor = data["case"]["decisions"][0]["actor"]
        seat = {"One": 0, "Two": 1}[actor]
        countered = "-countered-true-" in record.name
        view = data["checkpoints"][5 if countered else 3]["observations"][seat]
        pool = view["mana"][seat]
        if view["stack"] or not any(
            card["zone"] == "Graveyard" and card["card"] == "Dark Ritual"
            for card in view["state"]["public_objects"]
        ):
            raise ValueError(f"{record}: incorrect resolution checkpoint")
        if sum(pool) != pool[2]:
            raise ValueError(f"{record}: unexpected mana colors")
        rows[(seat, countered)] = pool[2]
        hashes[record.name] = digest(record)
    if len(rows) != 4 or len(hashes) != 4:
        raise ValueError(f"{directory}: missing or duplicate cast recordings")
    return rows, hashes


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for engine in ("rust", "forge", "xmage"):
        parser.add_argument(engine, type=Path)
    args = parser.parse_args()
    rows, hashes = rust(args.rust)
    forge, forge_receipt = native(args.forge)
    xmage, xmage_receipt = native(args.xmage)
    if rows != forge or rows != xmage:
        raise ValueError(f"Different cast outcomes: Rust={rows}, Forge={forge}, XMage={xmage}")
    print(json.dumps({
        "cases": [
            {"caster_seat": seat + 1, "countered": countered, "black_mana_produced": mana}
            for (seat, countered), mana in sorted(rows.items())
        ],
        "rust_recording_sha256": hashes,
        "forge": forge_receipt,
        "xmage": xmage_receipt,
    }, indent=2))


if __name__ == "__main__":
    main()
