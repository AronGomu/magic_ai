#!/usr/bin/env python3
"""Compare transferred fetch decisions and preserve native callback differences."""

import argparse
import hashlib
import json
from pathlib import Path

from compare import FIXTURE, check_native

WINDOW = FIXTURE.with_name("search-window.json")
TRANSFER = FIXTURE.with_name("search-transfer.json")
NATIVE_TEST = "MagicAiSearchTransferTest"


def read_json(path):
    return json.loads(path.read_bytes())


def check_inputs(engine, attempt, count):
    check_native(engine, attempt, NATIVE_TEST, count)
    if (attempt / f"{engine}.exit").read_text().strip() != "0":
        raise ValueError(f"{engine} native run failed")
    for fixture in (WINDOW, TRANSFER):
        source = fixture.read_bytes()
        if (attempt / fixture.name).read_bytes() != source:
            raise ValueError(f"{engine} fixture differs from {fixture.name}")
        digest = (attempt / fixture.with_suffix(".sha256").name).read_text().split()[0]
        if digest != hashlib.sha256(source).hexdigest():
            raise ValueError(f"{engine} recorded digest differs for {fixture.name}")


def expected_fields(fetch, branch, window):
    library = branch["library"]
    looked_at = sorted(library[:window["window"]])
    candidates = sorted(card for card in looked_at if card in fetch["candidates"])
    selected = branch["choose"]
    remaining = [card for card in library if card != selected]
    owner = "searcher" if selected else None
    shared = {
        "ability_controller": "searcher",
        "activation": [19, 20, 1, [fetch["name"]], len(library)],
        "battlefield": [f"{selected}|false"] if selected else [],
        "entry_stack": 0,
        "graveyard": [[fetch["name"]], []],
        "library": remaining[1:] + remaining[:1],
        "life": [19, 20],
        "opponent_library": window["opponent_library"],
        "selected": selected,
        "selected_owner": owner,
        "selected_controller": owner,
    }
    callback = {
        "ability_controller": "searcher",
        "candidates": candidates,
        "chooser": "opponent",
        "library_owners": ["searcher"],
        "looked_at": looked_at,
        "optional": True,
    }
    native = {
        "control_restored": True,
        "pre_shuffle_library": remaining,
        "shuffles": ["searcher"],
    }
    return {
        "rust": shared | {
            "candidates": candidates,
            "chooser": "opponent",
            "shuffle_draws": len(remaining) - 1,
        },
        "xmage": shared | native | {
            "search_callbacks": [callback],
            "replacement_decisions": ["searcher"],
            "control_confirmations": ["opponent"],
        },
        "forge": shared | native | {
            "search_callbacks": [callback | {
                "decision_player": "searcher",
                "controlling_player": "opponent",
            }],
            "confirmations": ["opponent"] if candidates and selected is None else [],
            "library_searches": 1,
            "shuffle_draws": len(remaining) - 1,
            "tap_calls": 1,
        },
    }


def compare(rust, xmage, forge):
    window = read_json(WINDOW)
    cases = {
        f"{fetch['ticket']}-{branch['branch']}": (fetch, branch)
        for fetch in read_json(FIXTURE)["fetches"]
        for branch in window["cases"]
    }
    for engine, attempt in (("xmage", xmage), ("forge", forge)):
        check_inputs(engine, attempt, len(cases))
    outputs = {"rust": rust, "xmage": xmage / "xmage", "forge": forge / "forge"}
    for engine, directory in outputs.items():
        expected_files = {f"{name}.json" for name in cases}
        if engine == "rust":
            expected_files.update(
                f"{name}-{seat}.recording.json" for name in cases for seat in ("One", "Two")
            )
        if {path.name for path in directory.glob("*.json")} != expected_files:
            raise ValueError(f"Unexpected projection or recording set in {directory}")

    report = {}
    for name, (fetch, branch) in sorted(cases.items()):
        expected = expected_fields(fetch, branch, window)
        observed = {
            engine: read_json(directory / f"{name}.json") for engine, directory in outputs.items()
        }
        differences = {}
        for engine, actual in observed.items():
            required = expected[engine]
            # XMage chooses a native RNG seed for the bounded zero draws.
            # Verify the shuffle by callback, pre-shuffle input and final order.
            if engine == "xmage":
                seed = actual.get("shuffle_seed", "<missing>")
                if type(seed) is not int or seed < 0:
                    differences.setdefault(engine, {})["shuffle_seed"] = {
                        "expected": "nonnegative integer",
                        "observed": seed,
                    }
            fields = required.keys() | actual.keys()
            if engine == "xmage":
                fields.discard("shuffle_seed")
            for field in sorted(fields):
                if field not in required or field not in actual or required[field] != actual[field]:
                    differences.setdefault(engine, {})[field] = {
                        "expected": required.get(field, "<missing>"),
                        "observed": actual.get(field, "<missing>"),
                    }
        report[name] = {"observed": observed, "discrepancies": differences}
    return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for engine in ("rust", "xmage", "forge"):
        parser.add_argument(engine, type=Path)
    args = parser.parse_args()
    result = compare(args.rust, args.xmage, args.forge)
    print(json.dumps(result, indent=2, sort_keys=True))
    raise SystemExit(any(case["discrepancies"] for case in result.values()))
