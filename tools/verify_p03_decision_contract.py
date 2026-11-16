#!/usr/bin/env python3
"""Retain bounded P03 executable evidence without compiling or promoting evidence.

The runner is checked against its frozen manifest. Optional prebuilt test binaries
exercise baseline session/worker paths only; they do not validate new Rust tests.
Every invocation requires a fresh output directory, including failed attempts.
"""
import argparse
import copy
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def run(args):
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    receipt = {"scope": "frozen baseline executable checks; new Rust tests pending compilation",
               "commands": [], "inputs": {}, "passed": False}

    def command(label, argv, expected=0, env=None):
        row = {"label": label, "argv": list(map(str, argv)), "cwd": str(ROOT),
               "expected": expected}
        receipt["commands"].append(row)
        try:
            result = subprocess.run(row["argv"], cwd=ROOT, env=env, timeout=180,
                                    stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            row["returncode"] = result.returncode
            (output / f"{label}.log").write_bytes(result.stdout)
        except subprocess.TimeoutExpired as error:
            (output / f"{label}.log").write_bytes(error.stdout or b"")
            raise RuntimeError(f"{label}: timed out") from error
        assert (result.returncode == 0) if expected == 0 else (result.returncode != 0), row

    try:
        runner = args.runner.resolve(strict=True)
        manifest = args.manifest.resolve(strict=True)
        receipt["inputs"][str(manifest)] = digest(manifest)
        receipt["inputs"][str(runner)] = digest(runner)
        assert digest(runner) == json.loads(manifest.read_text())["mtg-runner"], "frozen runner hash mismatch"
        fixture = ROOT / "fixtures/matches/forest-creatures.json"
        receipt["inputs"][str(fixture)] = digest(fixture)
        recording = output / "bot-match.json"
        command("bot-match", [runner, "controlled-match", fixture, recording])
        command("match-verify", [runner, "match-verify", recording])
        original = json.loads(recording.read_text())
        games = [event["Game"] for event in original["events"] if "Game" in event]
        assert games and any("Mulligan" in d["action"] for g in games for d in g["case"]["decisions"])
        receipt["match"] = {"schema": original["schema"], "game_schema": games[0]["schema"],
                            "engine_source_hash": original["engine_source_hash"],
                            "content_hash": original["content_hash"], "result": original["result"]}
        mutations = {}
        for key in ["schema", "match_source_hash", "engine_source_hash", "content_hash"]:
            changed = copy.deepcopy(original)
            changed[key] = 0 if key == "schema" else "0" * 64
            mutations[key] = changed
        for name in ["wrong-actor", "illegal-action", "observation", "seed"]:
            changed = copy.deepcopy(original)
            game = next(e["Game"] for e in changed["events"] if "Game" in e)
            if name == "wrong-actor":
                d = game["case"]["decisions"][0]
                d["actor"] = "Two" if d["actor"] == "One" else "One"
            elif name == "illegal-action":
                game["case"]["decisions"][0]["action"] = {"Bottom": {"cards": []}}
            elif name == "observation":
                game["checkpoints"][0]["observations"][0]["state"]["life"][0] += 1
            else:
                changed["config"]["setup"]["seed"] += 1
            mutations[name] = changed
        for label, changed in mutations.items():
            path = output / f"rejected-{label}.json"
            path.write_text(json.dumps(changed))
            command(f"reject-{label}", [runner, "match-verify", path], expected=1)
        before = digest(recording)
        command("reject-overwrite", [runner, "controlled-match", fixture, recording], expected=1)
        assert digest(recording) == before
        for label, binary in [("baseline-session", args.session_tests), ("baseline-live", args.live_tests)]:
            if binary is None:
                continue
            binary = binary.resolve(strict=True)
            receipt["inputs"][str(binary)] = digest(binary)
            env = os.environ.copy()
            temp = output / f"{label}-tmp"
            temp.mkdir()
            env["TMPDIR"] = str(temp)
            env["MAGIC_SESSION_ARTIFACTS"] = str(output / "baseline-session-recordings")
            command(label, [binary, "--test-threads=1", "--nocapture"], env=env)
        receipt["passed"] = True
    except Exception as error:
        receipt["error"] = str(error)
        raise
    finally:
        receipt["files"] = {str(p.relative_to(output)): digest(p)
                            for p in sorted(output.rglob("*")) if p.is_file()}
        (output / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--runner", type=Path, required=True)
    parser.add_argument("--manifest", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--session-tests", type=Path)
    parser.add_argument("--live-tests", type=Path)
    run(parser.parse_args())


if __name__ == "__main__":
    main()
