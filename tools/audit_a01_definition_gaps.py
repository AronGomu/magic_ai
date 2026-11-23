#!/usr/bin/env python3
"""Count selected-roster definition gaps independently of play admission."""

import argparse
import json
from collections import Counter, defaultdict
from pathlib import Path

from audit_coverage_reconcile import build

ROOT = Path(__file__).resolve().parents[1]
FROZEN = ROOT / "data/selected-pool/frozen"


def definition_names(card):
    yield card["name"]
    # Split spells have a combined deck definition. Other multi-face cards
    # may be registered under their front face.
    if card["faces"] and card["oracle_definition"]["layout"] != "split":
        yield card["faces"][0]["name"]


def audit(pool, admission, registered):
    matrix = pool["matrix"]
    selected = set(pool["selected_card_ids"])
    supported = {
        identity for identity in selected
        if registered.intersection(definition_names(matrix[identity]))
    }
    variants = pool["variants"]
    if variants.keys() != admission.keys():
        raise ValueError("frozen roster and admission contain different variants")

    histogram = Counter()
    gap_groups = defaultdict(list)
    affected_variants = defaultdict(Counter)
    for key, variant in sorted(variants.items()):
        members = variant["main"].keys() | variant["sideboard"].keys()
        if not members <= selected:
            raise ValueError(f"variant {key} contains an identity outside the selected pool")
        if any(variant[zone] != admission[key]["resolved"][zone] for zone in ("main", "sideboard")):
            raise ValueError(f"variant {key} differs from the admission inventory")
        missing = members - supported
        histogram[len(missing)] += 1
        if missing:
            gap_groups[tuple(sorted(missing))].append(key)
            for identity in missing:
                affected_variants[identity][len(missing)] += 1

    groups = sorted(
        gap_groups.items(),
        key=lambda item: (
            len(item[0]), -len(item[1]),
            sorted(matrix[identity]["name"] for identity in item[0]), item[0],
        ),
    )

    return {
        "selected_identities": len(selected),
        "selected_with_definitions": len(supported),
        "variants": len(variants),
        "definition_complete_variants": histogram[0],
        "frozen_admission_accepted_variants": sum(row["play_accepted"] for row in admission.values()),
        "variants_by_missing_definition_count": dict(sorted(histogram.items())),
        "missing_definition_impact": [
            {
                "identity": identity,
                "name": matrix[identity]["name"],
                "affected_variants": sum(counts.values()),
                "variants_completed_by_definition": counts[1],
                "variants_by_missing_definition_count": dict(sorted(counts.items())),
            }
            for identity, counts in sorted(
                affected_variants.items(),
                key=lambda item: (-sum(item[1].values()), matrix[item[0]]["name"], item[0]),
            )
        ],
        "single_definition_gaps": [
            {"identity": identities[0], "name": matrix[identities[0]]["name"], "variants": keys}
            for identities, keys in groups if len(identities) == 1
        ],
        "multi_definition_gap_groups": [
            {
                "missing": [
                    {"identity": identity, "name": matrix[identity]["name"]}
                    for identity in sorted(identities, key=lambda key: (matrix[key]["name"], key))
                ],
                "variants": keys,
            }
            for identities, keys in groups if len(identities) > 1
        ],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--catalogue", type=Path,
        help="deck definition names from mtg-runner deck-definitions",
    )
    parser.add_argument(
        "--check-source", action="store_true",
        help="fail if the source index disagrees with the compiled export on a selected identity",
    )
    args = parser.parse_args()
    if args.check_source and not args.catalogue:
        parser.error("--check-source requires --catalogue")
    pool = json.loads((FROZEN / "pool.json").read_text())
    if not args.catalogue or args.check_source:
        source = {card["name"] for card in build()["cards"] if card["definition_registered"]}
    if args.catalogue:
        registered = set(args.catalogue.read_text().splitlines())
    else:
        registered = source
    if args.check_source:
        differences = []
        for identity in sorted(pool["selected_card_ids"]):
            card = pool["matrix"][identity]
            names = set(definition_names(card))
            in_source = bool(names & source)
            in_compiled = bool(names & registered)
            if in_source != in_compiled:
                basis = "source only" if in_source else "compiled only"
                differences.append(f'{card["name"]} ({identity}, {basis})')
        if differences:
            parser.exit(1, "Selected definition coverage differs:\n" + "\n".join(differences) + "\n")
    result = audit(
        pool,
        json.loads((FROZEN / "admission.json").read_text()),
        registered,
    )
    result["catalogue_basis"] = "compiled-export" if args.catalogue else "source-index"
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
