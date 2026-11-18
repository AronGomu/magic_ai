#!/usr/bin/env python3
"""Compare verified Session recordings with the authored pinned-engine checkpoints."""
import argparse
import json
from pathlib import Path
import xml.etree.ElementTree as ET

BRANCHES = ("keep", "mill", "source-loss", "consign")
SEATS = ("One", "Two")
FALLS = "Thundering Falls"
CONSIGN = "Consign to Memory"


def load(path):
    return json.loads(path.read_text())


def recording_name(branch, seat):
    return f"falls-{branch}-{seat}-human-play.json"


def project(record, branch):
    case = record["case"]
    seat = case["setup"]["active"]
    actor = SEATS.index(seat)
    actions = [decision["action"] for decision in case["decisions"]]
    checkpoints = record["checkpoints"]

    def checkpoint(index):
        view = checkpoints[index]["observations"][actor]
        state = view["state"]
        objects = {(o["card"], o["zone"]): o for o in state["public_objects"]}
        land = objects.get((FALLS, "Battlefield"))
        if land is None:
            assert objects[FALLS, "Graveyard"]["owner"] == seat
        else:
            assert land["controller"] == land["owner"] == seat
        return {
            "falls": ("tapped" if land["tapped"] else "untapped") if land else "graveyard",
            "orb": objects["Torpor Orb", "Battlefield"]["controller"] == SEATS[1 - actor],
            "stack": len(view["stack"]),
            "library": state["library_sizes"][actor],
            "power": next(c["power"] for c in view["creatures"] if c["object"] == 2),
            "drake_grave": ("Gilded Drake", "Graveyard") in objects,
            "consign_grave": (CONSIGN, "Graveyard") in objects,
            "wasteland_grave": ("Wasteland", "Graveyard") in objects,
        }

    assert actions[0] == {"PlayLand": {"land": 1}}
    trigger = checkpoints[1]["observations"][actor]["stack"][0]
    assert trigger["kind"]["TriggeredAbility"]["source_card"] == FALLS
    result = {"entry": checkpoint(1)}
    if branch in ("source-loss", "consign"):
        result["response"] = checkpoint(3)
    if branch == "source-loss":
        result["source_gone"] = checkpoint(5)
        assert checkpoints[5]["observations"][actor]["stack"] == [trigger]
    if branch == "consign":
        cast = actions[2]["PayWithManaAbilities"]["action"]["CastReplicate"]
        assert cast["target"]["Object"] == trigger["object"] and cast["times"] == 0
        result["consign_target"] = FALLS
        assert not any(c["resolution_prompt"] for c in checkpoints)
        resolved = 5
    else:
        (index,) = (i for i, c in enumerate(checkpoints) if c["resolution_prompt"])
        prompt = checkpoints[index]["resolution_prompt"]["Surveil"]
        assert prompt["actor"] == seat
        names = {card["id"]: card["card"] for card in prompt["cards"]}
        choice = actions[index]["Resolve"]["choice"]["Surveil"]
        result["surveil"] = {
            "cards": list(names.values()),
            **{key: [names[i] for i in choice[key]] for key in ("graveyard", "top")},
        }
        resolved = index + 1
    result["resolved"] = checkpoint(resolved)
    if branch != "source-loss":
        (mana,) = (action["TapLand"] for action in actions if isinstance(action, dict) and "TapLand" in action)
        assert mana["source"] == trigger["kind"]["TriggeredAbility"]["source"]
        result["mana"] = mana["mana"]
    return result


def compare(rust, native_runs):
    for engine, native in native_runs.items():
        assert (native / f"{engine}.exit").read_text().strip() == "0", engine
        suite = ET.parse(native / f"{engine}.xml").getroot()
        assert suite.get("tests") == str(len(BRANCHES)), (engine, suite.attrib)
        assert all(suite.get(key) == "0" for key in ("failures", "errors", "skipped")), (engine, suite.attrib)
    output = {}
    for branch in BRANCHES:
        first, second = (rust / recording_name(branch, seat) for seat in SEATS)
        expected = project(load(first), branch)
        assert project(load(second), branch) == expected, branch
        for engine, native in native_runs.items():
            assert first.read_bytes() == (native / "inputs" / first.name).read_bytes(), branch
            observed = load(native / engine / first.name)
            assert expected == observed, (engine, branch, expected, observed)
        output[branch] = expected
    return output


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("rust", type=Path)
    parser.add_argument("xmage_run", type=Path)
    parser.add_argument("forge_run", type=Path)
    args = parser.parse_args()
    print(json.dumps(compare(args.rust, {"xmage": args.xmage_run, "forge": args.forge_run}), indent=2))
