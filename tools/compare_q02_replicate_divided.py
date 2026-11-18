#!/usr/bin/env python3
"""Replay the frozen replicate and divided cases against pinned native receipts."""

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
    passed = True
    for family, variant in (("replicate", "authoritative-zones"), ("divided", None)):
        fixtures = sorted((ROOT / "fixtures" / family).glob("*.json"))
        inputs = {path.name: sha(path) for path in fixtures}
        native = {
            engine: reference_results(args.native_root, engine, inputs, family, variant)
            for engine in ENGINES
        }
        raw, raw_digest = (None, None)
        if variant:
            raw, raw_digest = reference_results(args.native_root, "xmage", inputs, family)
        cases = {}
        for fixture in fixtures:
            output = args.output / fixture.name
            subprocess.run([args.runner, "rules-scenario", fixture, output], check=True)
            subprocess.run([args.runner, "rules-verify", output], check=True)
            record = json.loads(output.read_bytes())
            projection = normalize(record, family)
            result = compare(
                projection,
                {engine: results[fixture.name] for engine, (results, _) in native.items()},
            )
            passed &= result["equal"]
            if raw is not None:
                differences = compare(projection, {"xmage": raw[fixture.name]})["differences"]["xmage"]
                expected_paths = (
                    {"/after_copies/players/0/exile", "/players/0/exile"}
                    if fixture.stem == "consignOriginalGone"
                    else set()
                )
                passed &= {item["path"] for item in differences} == expected_paths
                result["raw_xmage_differences"] = differences
            cases[fixture.stem] = {
                "input_sha256": inputs[fixture.name],
                "recording_sha256": sha(output),
                "schema": record["schema"],
                "engine_source_hash": record["engine_source_hash"],
                "content_hash": record["content_hash"],
                **result,
            }
        report["families"][family] = {
            "projection_variant": variant,
            "native_receipt_sha256": {engine: digest for engine, (_, digest) in native.items()},
            "raw_xmage_receipt_sha256": raw_digest,
            "cases": cases,
        }
    with (args.output / "comparison.json").open("x") as stream:
        json.dump(report, stream, indent=2)
        stream.write("\n")
    return 0 if passed else 1


if __name__ == "__main__":
    raise SystemExit(main())
