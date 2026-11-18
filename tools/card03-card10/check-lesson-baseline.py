#!/usr/bin/env python3
"""Run current Rust against the sealed lesson projections without rewriting them."""
import argparse
import json
from pathlib import Path
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from compare_damage_scenarios import ROOT, compare, normalize, reference_results, sha


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("runner", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--evidence-root", required=True, type=Path,
                        help="project checkout containing the original sealed artifacts")
    args = parser.parse_args()
    runner = args.runner.resolve(strict=True)
    args.output.mkdir()
    files = sorted((ROOT / "fixtures/lessons").glob("*.json"))
    inputs = {path.name: sha(path) for path in files}
    engines = ("xmage", "forge")
    evidence = {
        engine: reference_results(args.evidence_root, engine, inputs, "lessons")
        for engine in engines
    }
    compared = {}
    for path in files:
        archived = args.output / path.name
        subprocess.run([runner, "rules-scenario", path, archived], check=True)
        subprocess.run([runner, "rules-verify", archived], check=True)
        recording = json.loads(archived.read_text())
        actual = normalize(recording, "lessons")
        expected = {engine: evidence[engine][0][path.name] for engine in engines}
        result = compare(actual, expected)
        compared[path.name] = {
            "matches": result["matches"],
            "differences": result["differences"],
            "recording_sha256": sha(archived),
        }
    report = {
        "runner_sha256": sha(runner),
        "historical_receipt_sha256": {engine: evidence[engine][1] for engine in engines},
        "compared": compared,
    }
    (args.output / "comparison.json").write_text(json.dumps(report, indent=2) + "\n")
    return int(not compared or any(not all(item["matches"].values()) for item in compared.values()))


if __name__ == "__main__":
    raise SystemExit(main())
