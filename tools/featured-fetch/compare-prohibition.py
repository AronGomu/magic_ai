#!/usr/bin/env python3
"""Check fresh adversarial featured-fetch projections and report native callback counts."""

import argparse
import hashlib
import json
from pathlib import Path

from compare import FIXTURE, ROOT, check_native


def check_fields(context, actual, expected):
    if actual != expected:
        differences = {
            key: {"expected": expected.get(key), "observed": actual.get(key)}
            for key in sorted(actual.keys() | expected.keys())
            if key not in actual or key not in expected or actual[key] != expected[key]
        }
        raise ValueError(f"{context} differs: {json.dumps(differences, sort_keys=True)}")


def compare(rust, xmage, forge):
    fixture = json.loads(FIXTURE.read_bytes())
    overlay = (ROOT / "fixtures/featured-fetch/prohibition.json").read_bytes()
    prohibition = json.loads(overlay)
    rows = {row["ticket"]: row for row in fixture["fetches"]}
    cases = {f"{ticket}-blocked": row for ticket, row in rows.items()}
    cases[f"{prohibition['reopen']}-reopen"] = rows[prohibition["reopen"]]
    for engine, attempt in (("xmage", xmage), ("forge", forge)):
        if (attempt / "prohibition.json").read_bytes() != overlay:
            raise ValueError(f"{engine} prohibition fixture differs from the current input")
        if (attempt / "prohibition.sha256").read_text().split()[0] != hashlib.sha256(overlay).hexdigest():
            raise ValueError(f"{engine} prohibition digest differs from the run")
        if (attempt / f"{engine}.exit").read_text().strip() != "0":
            raise ValueError(f"{engine} native run failed")
        check_native(engine, attempt, "MagicAiForbiddenFetchTest", len(cases))

    outputs = {"rust": rust, "xmage": xmage / "xmage", "forge": forge / "forge"}
    expected_files = {f"{name}.json" for name in cases}
    for engine, directory in outputs.items():
        if {path.name for path in directory.glob("*.json")
                if engine != "rust" or not path.name.endswith(".recording.json")} != expected_files:
            raise ValueError(f"Unexpected projection set in {directory}")

    report = {}
    for name, row in sorted(cases.items()):
        reopen = name.endswith("-reopen")
        choice = prohibition["choose"] if reopen else None
        library = [card for card in fixture["library"] if card != choice]
        candidates = sorted(row["candidates"]) if reopen else []
        fetch = row["name"]
        expected = {
            "activation": [19, 20, 1, [fetch], len(fixture["library"])],
            "response_stack": 2 if reopen else None,
            "gate_on_battlefield_before_fetch": not reopen,
            "candidates": candidates,
            "private_search_offer": reopen,
            "selected": choice,
            "shuffle_calls": 1,
            "entry_stack": 0,
            "battlefield": [f"{choice}|false"] if reopen else [],
            "library": library[1:] + library[:1],
            "opponent_library": prohibition["opponent_library"],
            "life": [19, 20],
            "graveyard": [
                sorted([fetch, prohibition["remover"]]) if reopen else [fetch],
                [prohibition["gate"]] if reopen else [],
            ],
        }
        native_details = {
            "xmage": {"search_callbacks": int(reopen)},
            "forge": {
                "search_callbacks": [{"candidates": candidates, "delayed_reveal": reopen}],
                "library_searches": int(reopen),
                "shuffle_draws": len(library) - 1,
            },
        }
        observations = {}
        for engine, directory in outputs.items():
            observed = json.loads((directory / f"{name}.json").read_bytes())
            check_fields(f"{name} {engine}", observed, expected | native_details.get(engine, {}))
            observations[engine] = observed
        shared = observations["rust"]
        report[name] = {
            "shared": shared,
            "native": {
                engine: {key: value for key, value in observations[engine].items() if key not in shared}
                for engine in native_details
            },
        }
    return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for option in ("rust", "xmage", "forge"):
        parser.add_argument(option, type=Path)
    args = parser.parse_args()
    print(json.dumps(compare(args.rust, args.xmage, args.forge), indent=2, sort_keys=True))
