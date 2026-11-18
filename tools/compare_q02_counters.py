#!/usr/bin/env python3
"""Compare current Rust replays with retained, hash-checked pinned native runs."""

import argparse
import json
import subprocess
from pathlib import Path

from compare_damage_scenarios import ENGINES, ROOT, compare, normalize, reference_results, sha


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("runner", type=lambda path: Path(path).resolve(strict=True))
    parser.add_argument("native_root", type=Path, help="Project root holding the historical native artifacts")
    parser.add_argument("output", type=Path, help="Fresh directory for Rust recordings and comparisons")
    args = parser.parse_args()
    args.output.mkdir()
    report = {"runner_sha256": sha(args.runner), "families": {}}
    for family in ("daze", "negation", "force"):
        fixtures = sorted((ROOT / "fixtures" / family).glob("*.json"))
        inputs = {path.name: sha(path) for path in fixtures}
        native = {
            engine: reference_results(args.native_root, engine, inputs, family)
            for engine in ENGINES
        }
        cases = {}
        for fixture in fixtures:
            output = args.output / fixture.name
            subprocess.run([args.runner, "rules-scenario", fixture, output], check=True)
            subprocess.run([args.runner, "rules-verify", output], check=True)
            recording = json.loads(output.read_bytes())
            cases[fixture.stem] = {
                "input_sha256": inputs[fixture.name],
                "recording_sha256": sha(output),
                "schema": recording["schema"],
                "engine_source_hash": recording["engine_source_hash"],
                "content_hash": recording["content_hash"],
                **compare(
                    normalize(recording, family),
                    {engine: results[fixture.name] for engine, (results, _) in native.items()},
                ),
            }
        report["families"][family] = {
            "native_receipt_sha256": {engine: digest for engine, (_, digest) in native.items()},
            "cases": cases,
        }
    with (args.output / "comparison.json").open("x") as stream:
        json.dump(report, stream, indent=2)
        stream.write("\n")
    # The R01 terminal-stack disposition is intentionally left raw in the receipt.
    for family in report["families"].values():
        for name, case in family["cases"].items():
            if name == "forcePaysLastLife":
                if not case["matches"]["xmage"] or case["differences"]["forge"] != [
                    {"path": "/stack_size", "actual": 2, "expected": 1}
                ]:
                    return 1
            elif not case["equal"]:
                return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
