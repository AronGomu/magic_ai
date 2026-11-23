#!/usr/bin/env python3
"""Compare pinned native Liliana's Defeat probes with the four Session recordings."""
import argparse
import hashlib
import json
import re
from pathlib import Path
from xml.etree import ElementTree

NATIVE_ROW = re.compile(r"^DEFEAT_PROBE seat=([01]) target=(.+) candidates=\[(.+)\] life=(\d+),(\d+)$", re.M)
WALKER_ALIAS = {"Liliana planeswalker fixture": "Liliana Vess"}
SPELL = "Liliana's Defeat"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def native_rows(directory):
    if (directory / "exit").read_text().strip() != "0":
        raise ValueError(f"{directory}: native process did not pass")
    reports = list((directory / "reports").glob("TEST-*MagicAiLilianasDefeatTest.xml"))
    if reports:
        report, = reports
        suite = ElementTree.parse(report).getroot()
        for key, expected in [("tests", "4"), ("errors", "0"), ("failures", "0"), ("skipped", "0")]:
            if suite.get(key) != expected:
                raise ValueError(f"{report}: expected {key}={expected}")
        traces = [
            row
            for output in suite.iter("system-out")
            for row in NATIVE_ROW.findall(output.text or "")
        ]
    else:
        report = directory / "test.log"
        log = report.read_text()
        if not re.search(r"Tests run: 4, Failures: 0, Errors: 0, Skipped: 0,.*MagicAiLilianasDefeatTest", log):
            raise ValueError(f"{report}: missing passing suite summary")
        traces = NATIVE_ROW.findall(log)
    rows = {
        (int(seat), target): {"life": [int(caster), int(opponent)], "candidates": candidates.split(", ")}
        for seat, target, candidates, caster, opponent in traces
    }
    if len(traces) != 4 or len(rows) != 4:
        raise ValueError(f"{report}: expected four distinct probe rows")
    return rows, {"revision": (directory / "reference.revision").read_text().strip(),
                  "report_sha256": digest(report)}


def rust_rows(directory):
    rows = {}
    hashes = {}
    for path in sorted(directory.glob("lilianas-defeat-*-human-play.json")):
        data = json.loads(path.read_text())
        first = data["case"]["decisions"][0]
        seat = {"One": 0, "Two": 1}[first["actor"]]
        funding = first["action"]["PayWithManaAbilities"]
        action = funding["action"]["Cast"]
        target_id = action["target"]["Object"]
        cast = data["checkpoints"][1]["observations"][seat]
        resolved = data["checkpoints"][3]["observations"][seat]
        target = next(card for card in cast["state"]["public_objects"] if card["id"] == target_id)
        name = WALKER_ALIAS.get(target["card"], target["card"])
        funding_source, = funding["abilities"]
        source = next(card for card in cast["state"]["public_objects"] if card["id"] == funding_source["source"])
        spell, = cast["stack"]
        if (action["payment"] != [0, 0, 1, 0, 0, 0]
                or funding_source["mana"] != "Black"
                or source["card"] != "Swamp" or not source["tapped"]
                or spell["controller"] != first["actor"]
                or spell["kind"]["Targeted"]["target"] != action["target"]
                or resolved["stack"]):
            raise ValueError(f"{path}: cast and payment checkpoint differs")
        graveyard = {card["card"] for card in resolved["state"]["public_objects"] if card["zone"] == "Graveyard"}
        if not {SPELL, target["card"]} <= graveyard:
            raise ValueError(f"{path}: spell or target did not reach the graveyard")
        life = resolved["state"]["life"]
        rows[(seat, name)] = {"life": [life[seat], life[1 - seat]]}
        hashes[path.name] = digest(path)
    if len(rows) != 4 or len(hashes) != 4:
        raise ValueError(f"{directory}: expected four distinct Session recordings")
    return rows, hashes


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("rust", type=Path)
    parser.add_argument("forge", type=Path)
    parser.add_argument("xmage", type=Path)
    args = parser.parse_args()
    rust, hashes = rust_rows(args.rust)
    forge, forge_receipt = native_rows(args.forge)
    xmage, xmage_receipt = native_rows(args.xmage)
    if rust.keys() != forge.keys() or rust.keys() != xmage.keys():
        raise ValueError("the engines exercised different seat and target pairs")
    cases = []
    for seat, target in sorted(rust):
        key = seat, target
        if forge[key] != xmage[key] or forge[key]["life"] != rust[key]["life"]:
            raise ValueError(f"{key}: outcomes differ")
        cases.append({"caster_seat": seat + 1, "target": target, **forge[key]})
    print(json.dumps({"cases": cases, "rust_recording_sha256": hashes,
                      "forge": forge_receipt, "xmage": xmage_receipt}, indent=2))


if __name__ == "__main__":
    main()
