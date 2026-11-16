"""Preserve all 289 schema-37 trajectories and three autonomous games.

The Rust audit independently derives tap readiness before removing precisely
that new snapshot field to compare prior full-state hashes. All other state,
observations, prompts, decisions, policy budgets and outcomes remain exact.
"""
import copy
import json
import subprocess
import sys
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes
from verify_gust_upgrade import match_source_hash

OLD_ENGINE = "3b313d4f32d5977ac4a401cfe3bfa51fa99812f88ef7773defb6068036c9859d"
OLD_CONTENT = "64a1bcf902fea448cbbd01b5f33acbcd4b3912d3fe07a6376eead432c6387c36"
OLD_MATCH = "397d0b6481d8d9083889c60c2a0f04f41026e472bcc7dafd7c9d65a94f89283d"


def main():
    out = ROOT / (sys.argv[1] if len(sys.argv) > 1 else "artifacts/dauthi-upgrade-regression/first")
    out.mkdir(parents=True, exist_ok=False)
    binary_dir = ROOT / "artifacts/dauthi-verified-binaries"
    runner = binary_dir / "mtg-runner"
    helper = binary_dir / "audit_dauthi_upgrade"
    hashes_helper = binary_dir / "dauthi_content_hashes"
    baseline_path = ROOT / "artifacts/witch-phase-combined-native.json"
    previous_upgrade = ROOT / "artifacts/gust-upgrade-regression/verification.json"
    baseline = json.loads(baseline_path.read_text())
    rows = baseline["scenarios"]
    assert len(rows) == len({(r["family"], r["scenario"]) for r in rows}) == 289
    sources = source_hashes()
    guarded_paths = [Path(__file__).resolve(), runner, helper, hashes_helper, baseline_path, previous_upgrade,
                     ROOT / "crates/mtg-runner/examples/audit_dauthi_upgrade.rs",
                     ROOT / "crates/mtg-runner/examples/dauthi_content_hashes.rs"]
    guarded = {str(p.relative_to(ROOT)): sha(p) for p in guarded_paths}
    hashes = json.loads(subprocess.check_output([str(hashes_helper)], cwd=ROOT))
    assert hashes["prior_turns"] == OLD_CONTENT
    assert hashes["engine"] != OLD_ENGINE
    current_match = match_source_hash()
    commands = []
    (out / "run-context.json").write_text(json.dumps({"sources": sources, "guarded": guarded, "hashes": hashes,
                                                     "match_source_hash": current_match}, indent=2) + "\n")

    def run(binary, args, label):
        result = subprocess.run([str(binary), *map(str, args)], cwd=ROOT, capture_output=True, timeout=240)
        log = out / (label + ".log")
        log.parent.mkdir(parents=True, exist_ok=True)
        with log.open("xb") as f:
            f.write(result.stdout + result.stderr)
        commands.append({"binary": str(binary.relative_to(ROOT)), "args": list(map(str, args)),
                         "exit_code": result.returncode, "log": str(log.relative_to(ROOT)), "sha256": sha(log)})
        (out / "commands.json").write_text(json.dumps(commands, indent=2) + "\n")
        if result.returncode:
            raise RuntimeError("Audit failed: " + str(log))

    checked_rows = []
    for row in rows:
        old_path = ROOT / row["path"]
        assert sha(old_path) == row["sha256"]
        directory = out / row["family"]
        directory.mkdir(exist_ok=True)
        path = directory / (row["scenario"] + ".json")
        run(helper, [old_path, path], row["family"] + "/" + row["scenario"])
        recording = json.loads(path.read_text())
        assert recording["schema"] == 38 and recording["engine_source_hash"] == hashes["engine"]
        checked_rows.append({"family": row["family"], "scenario": row["scenario"], "previous": row["path"],
                             "previous_sha256": row["sha256"], "path": str(path.relative_to(ROOT)),
                             "sha256": sha(path), "checkpoints": len(recording["checkpoints"])})
    featured = json.loads(previous_upgrade.read_text())["featured_match"]
    previous_match = ROOT / featured["path"]
    assert sha(previous_match) == featured["sha256"]
    old_match = json.loads(previous_match.read_text())
    config, path = out / "featured-config.json", out / "featured-match.json"
    config.write_text(json.dumps(old_match["config"]))
    run(runner, ["controlled-match", config, path], "match-execute")
    run(runner, ["match-verify", path], "match-verify")
    current = json.loads(path.read_text())
    assert old_match["engine_source_hash"] == OLD_ENGINE and current["engine_source_hash"] == hashes["engine"]
    assert old_match["content_hash"] == OLD_CONTENT and current["content_hash"] == hashes["turns"]
    assert old_match["match_source_hash"] == OLD_MATCH and current["match_source_hash"] == current_match
    projected = copy.deepcopy(current)
    for key in ("engine_source_hash", "content_hash", "match_source_hash"):
        projected[key] = old_match[key]
    assert len(projected["events"]) == len(old_match["events"])
    games = checkpoints = 0
    for before, after in zip(old_match["events"], projected["events"]):
        if "Game" in before:
            games += 1
            old_path, new_path = out / f"autonomous-{games}.old.json", out / f"autonomous-{games}.verified.json"
            old_path.write_text(json.dumps(before["Game"]))
            run(helper, [old_path, new_path], f"autonomous-{games}")
            assert after["Game"] == json.loads(new_path.read_text()), "Autonomous trajectory changed"
            checkpoints += len(after["Game"]["checkpoints"])
            after["Game"] = before["Game"]
    assert projected == old_match, "Autonomous match metadata, budgets or outcomes changed"
    assert (games, checkpoints) == (3, 1819)
    assert source_hashes() == sources
    assert all(sha(ROOT / p) == h for p, h in guarded.items())
    report = {"scope": __doc__.strip(), "schema": 38, "engine_source_hash": hashes["engine"],
              "content_hashes": hashes, "match_source_hash": current_match, "sources": sources, "guarded": guarded,
              "commands": commands, "scenarios": checked_rows,
              "native_baseline": {"path": str(baseline_path.relative_to(ROOT)), "sha256": sha(baseline_path)},
              "featured_match": {"path": str(path.relative_to(ROOT)), "sha256": sha(path), "games": games,
                                 "game_checkpoints": checkpoints},
              "full_goal_complete": False, "new_dauthi_native_comparison_complete": False}
    (out / "verification.json").write_text(json.dumps(report, indent=2) + "\n")
    print(f"Verified {len(checked_rows)} prior trajectories and {games} autonomous games ({checkpoints} checkpoints)")


if __name__ == "__main__":
    main()
