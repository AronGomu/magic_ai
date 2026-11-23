#!/usr/bin/env python3
"""Count selected-roster definition gaps independently of play admission."""

import argparse
import json
from collections import Counter, defaultdict
from pathlib import Path

from audit_coverage_reconcile import build

ROOT = Path(__file__).resolve().parents[1]
FROZEN = ROOT / "data/selected-pool/frozen"


def audit(pool, admission, registered):
    matrix = pool["matrix"]
    selected = set(pool["selected_card_ids"])
    supported = {
        identity for identity in selected
        if registered.intersection(
            [matrix[identity]["name"], *(face["name"] for face in matrix[identity]["faces"])]
        )
    }
    variants = pool["variants"]
    if variants.keys() != admission.keys():
        raise ValueError("frozen roster and admission contain different variants")

    histogram = Counter()
    final_gaps = defaultdict(list)
    for key, variant in sorted(variants.items()):
        members = variant["main"].keys() | variant["sideboard"].keys()
        if not members <= selected:
            raise ValueError(f"variant {key} contains an identity outside the selected pool")
        if any(variant[zone] != admission[key]["resolved"][zone] for zone in ("main", "sideboard")):
            raise ValueError(f"variant {key} differs from the admission inventory")
        missing = members - supported
        histogram[len(missing)] += 1
        if len(missing) == 1:
            identity, = missing
            final_gaps[identity].append(key)

    return {
        "selected_identities": len(selected),
        "selected_with_definitions": len(supported),
        "variants": len(variants),
        "definition_complete_variants": histogram[0],
        "frozen_admission_accepted_variants": sum(row["play_accepted"] for row in admission.values()),
        "variants_by_missing_definition_count": dict(sorted(histogram.items())),
        "single_definition_gaps": [
            {"identity": identity, "name": matrix[identity]["name"], "variants": keys}
            for identity, keys in sorted(
                final_gaps.items(), key=lambda item: (-len(item[1]), matrix[item[0]]["name"], item[0])
            )
        ],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--catalogue", type=Path,
        help="one compiled definition name per line, from the runner catalogue export",
    )
    args = parser.parse_args()
    if args.catalogue:
        registered = set(args.catalogue.read_text().splitlines())
    else:
        registered = {card["name"] for card in build()["cards"] if card["definition_registered"]}
    result = audit(
        json.loads((FROZEN / "pool.json").read_text()),
        json.loads((FROZEN / "admission.json").read_text()),
        registered,
    )
    result["catalogue_basis"] = "compiled-export" if args.catalogue else "source-index"
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
