#!/usr/bin/env python3
"""Check definition-complete frozen deck pools with the compiled runner."""

import argparse
import hashlib
import json
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

from audit_a01_definition_gaps import FROZEN, ROOT, audit, definition_names


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("runner", type=Path)
    parser.add_argument("--catalogue", type=Path, help="catalogue for qualified match preflight")
    args = parser.parse_args()
    runner = args.runner.resolve()
    catalogue = args.catalogue.resolve() if args.catalogue else None
    catalogue_hash = digest(catalogue) if catalogue else None
    pool_path = FROZEN / "pool.json"
    admission_path = FROZEN / "admission.json"
    input_paths = (pool_path, admission_path)
    input_hashes = {str(path.relative_to(ROOT)): digest(path) for path in input_paths}
    runner_hash = digest(runner)
    pool = json.loads(pool_path.read_bytes())
    admission = json.loads(admission_path.read_bytes())
    names = subprocess.check_output([runner, "deck-definitions"], text=True)
    registered = set(names.splitlines())
    coverage = audit(pool, admission, registered)
    resolved = {
        identity: next((name for name in definition_names(pool["matrix"][identity])
                        if name in registered), None)
        for identity in pool["selected_card_ids"]
    }

    results = {}
    blocked = {}
    with TemporaryDirectory() as directory:
        config_path = Path(directory) / "config.json"
        for identity, variant in sorted(pool["variants"].items()):
            members = variant["main"].keys() | variant["sideboard"].keys()
            missing = sorted(card for card in members if resolved[card] is None)
            if missing:
                blocked[identity] = missing
                continue
            deck = {
                zone: {resolved[card]: count for card, count in variant[zone].items()}
                for zone in ("main", "sideboard")
            }
            if any(len(deck[zone]) != len(variant[zone]) for zone in deck):
                raise ValueError(f"Colliding runtime deck names for variant {identity}")
            config = {
                "setup": {"decks": [deck, deck], "first_chooser": "One", "seed": 1},
                "plans": [{"play_first": play_first, "rules": []} for play_first in (True, False)],
                "max_games": 10,
                "max_decisions": 10000,
                "work_per_decision": 10000,
            }
            data = (json.dumps(config, sort_keys=True) + "\n").encode()
            config_path.write_bytes(data)
            command = [runner, "match-preflight", config_path]
            if catalogue:
                command.append(catalogue)
            process = subprocess.run(command, capture_output=True, text=True)
            results[identity] = {
                "exit": process.returncode,
                "message": (process.stdout + process.stderr).strip(),
                "config_sha256": hashlib.sha256(data).hexdigest(),
            }
    if len(results) != coverage["definition_complete_variants"]:
        raise ValueError("Preflight inventory differs from compiled coverage")
    if digest(runner) != runner_hash or any(
        digest(path) != input_hashes[str(path.relative_to(ROOT))] for path in input_paths
    ):
        raise ValueError("Runner or frozen inventory changed during preflight")
    if catalogue and digest(catalogue) != catalogue_hash:
        raise ValueError("Admission catalogue changed during preflight")
    report = {
        "mode": "qualified" if catalogue else "development",
        "runner_sha256": runner_hash,
        "input_sha256": input_hashes,
        "definition_complete_variants": len(results),
        "variants_blocked_by_missing_definitions": blocked,
        "variants": results,
    }
    if catalogue:
        report["catalogue_sha256"] = catalogue_hash
    print(json.dumps(report, indent=2))
    return int(bool(catalogue and blocked) or any(row["exit"] != 0 for row in results.values()))


if __name__ == "__main__":
    raise SystemExit(main())
