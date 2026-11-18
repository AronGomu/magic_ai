#!/usr/bin/env python3
"""Verify the three actual projections and the bounded pinned reference differences."""
import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FIXTURE = ROOT / "fixtures/m06-land-native/checkpoints.json"
PINNED_DIFFERENCES = {
    ("xmage", "consumers", "entry"): [True, False],
    ("forge", "dependency", "new_land_in_set"): ["Mountain|R|-", "Island|U|basic", "Forest|G|-"],
    ("forge", "dependency", "restored"): ["Swamp|B|-", "Island,Swamp|BU|basic", "Forest|G|-"],
}


def compare(runs):
    expected = json.loads(FIXTURE.read_text())["expected"]
    differences = []
    counts = {}
    for engine, directory in runs.items():
        assert {path.stem for path in directory.glob("*.json")} == set(expected), engine
        counts[engine] = {"matched": 0, "discrepancies": 0}
        for case, case_expected in expected.items():
            observed = json.loads((directory / f"{case}.json").read_text())
            assert observed.keys() == case_expected.keys(), (engine, case, observed)
            for checkpoint, value in case_expected.items():
                actual = observed[checkpoint]
                pinned = PINNED_DIFFERENCES.get((engine, case, checkpoint))
                if pinned is None:
                    assert actual == value, (engine, case, checkpoint, value, actual)
                    counts[engine]["matched"] += 1
                else:
                    assert actual == pinned and actual != value, (engine, case, checkpoint, pinned, actual)
                    counts[engine]["discrepancies"] += 1
                    differences.append(dict(engine=engine, case=case, checkpoint=checkpoint,
                                            expected=value, observed=actual))
    return dict(checkpoints=counts, differences=differences)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("rust", "xmage", "forge"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    print(json.dumps(compare(vars(args)), indent=2))


if __name__ == "__main__":
    main()
