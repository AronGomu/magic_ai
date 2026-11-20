#!/usr/bin/env python3
"""Compare finite fetch search and whole-library shuffle across Rust, XMage and Forge."""

import argparse
import hashlib
import json
from pathlib import Path

from compare import FIXTURE, ROOT, check_native

WINDOW = ROOT / "fixtures/featured-fetch/search-window.json"
NATIVE_TEST = "MagicAiSearchWindowTest"


def read_json(path):
    return json.loads(path.read_bytes())


def compare(rust, xmage, forge):
    rows = read_json(FIXTURE)["fetches"]
    overlay = WINDOW.read_bytes()
    window = json.loads(overlay)
    cases = {
        f"{row['ticket']}-{branch['branch']}": (row, branch)
        for row in rows
        for branch in window["cases"]
    }
    for engine, attempt in (("xmage", xmage), ("forge", forge)):
        check_native(engine, attempt, NATIVE_TEST, len(cases))
        if (attempt / f"{engine}.exit").read_text().strip() != "0":
            raise ValueError(f"{engine} native run failed")
        if (attempt / WINDOW.name).read_bytes() != overlay:
            raise ValueError(f"{engine} finite-window fixture differs from the current input")
        digest = (attempt / "search-window.sha256").read_text().split()[0]
        if digest != hashlib.sha256(overlay).hexdigest():
            raise ValueError(f"{engine} finite-window digest differs from the recorded run")

    outputs = {"rust": rust, "xmage": xmage / "xmage", "forge": forge / "forge"}
    for engine, directory in outputs.items():
        files = {path.name for path in directory.glob("*.json")}
        expected_files = {f"{name}.json" for name in cases}
        if engine == "rust":
            expected_files.update(
                f"{name}-{seat}.recording.json" for name in cases for seat in ("One", "Two")
            )
        if files != expected_files:
            raise ValueError(f"Unexpected projection or recording set in {directory}")

    report = {}
    for name, (row, branch) in sorted(cases.items()):
        library = branch["library"]
        looked_at = sorted(library[:window["window"]])
        candidates = sorted(card for card in looked_at if card in row["candidates"])
        deep_eligible = sorted(card for card in library[window["window"]:] if card in row["candidates"])
        selection = branch["choose"]
        remaining = [card for card in library if card != selection]
        expected = {
            "activation": [19, 20, 1, [row["name"]], len(library)],
            "candidates": candidates,
            "selected": selection,
            "entry_stack": 0,
            "battlefield": [f"{selection}|false"] if selection else [],
            "library": remaining[1:] + remaining[:1],
            "opponent_library": window["opponent_library"],
            "life": [19, 20],
            "graveyard": [[row["name"]], []],
        }
        expectations = {
            "rust": {"shuffle_draws": len(remaining) - 1},
            "xmage": {
                "looked_at": looked_at,
                "search_callbacks": 1,
                "shuffle_calls": 1,
                "pre_shuffle_library": remaining,
            },
            "forge": {
                "search_callbacks": [{"candidates": candidates, "looked_at": looked_at, "optional": True}],
                "confirmations": ["ChangeZoneGeneral"] if branch["branch"] == "decline" else [],
                "library_searches": 1,
                "pre_shuffle_library": remaining,
                "shuffle_calls": 1,
                "shuffle_draws": len(remaining) - 1,
                "opponent_shuffle_calls": 0,
                "tap_calls": 1,
            },
        }
        observations = {engine: read_json(directory / f"{name}.json") for engine, directory in outputs.items()}
        differences = {}
        for engine, actual in observations.items():
            required = expected | expectations[engine]
            if engine == "forge":
                # Forge records its candidates in the native chooser payload.
                del required["candidates"]
            # XMage seeds its native shuffle by size. Forge and Rust expose consumed draw counts.
            if engine == "xmage" and type(actual.get("shuffle_seed")) is int and actual["shuffle_seed"] >= 0:
                required["shuffle_seed"] = actual["shuffle_seed"]
            for key in sorted(required.keys() | actual.keys()):
                if key not in required or key not in actual or actual[key] != required[key]:
                    differences.setdefault(engine, {})[key] = {
                        "expected": required.get(key, "<missing>"),
                        "observed": actual.get(key, "<missing>"),
                    }
        report[name] = {
            "deep_eligible": deep_eligible,
            "expected_shared": expected,
            "native": {
                engine: {key: value for key, value in observations[engine].items() if key not in expected}
                for engine in ("xmage", "forge")
            },
            "rust_shuffle_draws": observations["rust"]["shuffle_draws"],
            "discrepancies": differences,
        }
    return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for engine in ("rust", "xmage", "forge"):
        parser.add_argument(engine, type=Path)
    args = parser.parse_args()
    result = compare(args.rust, args.xmage, args.forge)
    print(json.dumps(result, indent=2, sort_keys=True))
    raise SystemExit(any(case["discrepancies"] for case in result.values()))
