"""Audit all prior trajectories against schema 31 and derive the added draw history.

The Rust auditor checks old full-state hashes after removing only that field.
No previous recording is edited or accepted by the current playback verifier.
"""
import json
import subprocess
from pathlib import Path

from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes


def main():
    out = ROOT / "artifacts/draw-upgrade-regression"
    out.mkdir(exist_ok=False)
    baseline_path = ROOT / "artifacts/counters-evidence.json"
    baseline = json.loads(baseline_path.read_text())
    prior_path = ROOT / baseline["upgrade_audit"]
    assert sha(prior_path) == baseline["evidence"][str(prior_path.relative_to(ROOT))]
    prior = json.loads(prior_path.read_text())
    runner = ROOT / "target/debug/mtg-runner"
    auditor = ROOT / "target/debug/examples/audit_draw_upgrade"
    helper = ROOT / "target/debug/examples/draw_content_hashes"
    sources = source_hashes()
    paths = [Path(__file__).resolve(), runner, auditor, helper, baseline_path, prior_path,
             ROOT / "crates/mtg-runner/examples/audit_draw_upgrade.rs",
             ROOT / "crates/mtg-runner/examples/draw_content_hashes.rs"]
    guarded = {str(p.relative_to(ROOT)): sha(p) for p in paths}
    hashes = json.loads(subprocess.check_output([str(helper)], cwd=ROOT))
    assert hashes["turns"] == baseline["content_hash"]
    assert hashes["engine"] != baseline["engine_source_hash"]
    (out / "run-context.json").write_text(json.dumps({"sources": sources, "guarded": guarded,
                                                     "hashes": hashes}, indent=2) + "\n")
    commands = []

    def run(args, label):
        result = subprocess.run(list(map(str, args)), cwd=ROOT, capture_output=True, timeout=180)
        log = out / (label + ".log")
        log.parent.mkdir(parents=True, exist_ok=True)
        with log.open("xb") as f:
            f.write(result.stdout + result.stderr)
        commands.append({"args": list(map(str, args)), "exit_code": result.returncode,
                         "log": str(log.relative_to(ROOT)), "sha256": sha(log)})
        if result.returncode:
            raise RuntimeError("Audit failed: " + str(log))

    assert len(prior["scenarios"]) == 198
    rows = []
    for row in prior["scenarios"]:
        before = ROOT / row["path"]
        assert sha(before) == row["sha256"]
        directory = out / row["family"]
        directory.mkdir(exist_ok=True)
        after = directory / (row["scenario"] + ".json")
        run([auditor, before, after], row["family"] + "/" + row["scenario"])
        record = json.loads(after.read_text())
        assert record["schema"] == 31 and record["engine_source_hash"] == hashes["engine"]
        rows.append({"family": row["family"], "scenario": row["scenario"],
                     "previous": row["path"], "previous_sha256": row["sha256"],
                     "path": str(after.relative_to(ROOT)), "sha256": sha(after),
                     "checkpoints": len(record["checkpoints"])})
    print("Verified 198 complete old trajectories and new draw history", flush=True)
    old_match_path = ROOT / prior["featured_match"]["path"]
    assert sha(old_match_path) == prior["featured_match"]["sha256"]
    old_match = json.loads(old_match_path.read_text())
    assert old_match["match_source_hash"] == baseline["match_source_hash"]
    config, match_path = out / "featured-config.json", out / "featured-match.json"
    config.write_text(json.dumps(old_match["config"]))
    run([runner, "controlled-match", config, match_path], "match-execute")
    run([runner, "match-verify", match_path], "match-verify")
    new_match = json.loads(match_path.read_text())
    assert new_match["engine_source_hash"] == hashes["engine"]
    assert new_match["content_hash"] == old_match["content_hash"] == hashes["turns"]
    assert new_match["match_source_hash"] != old_match["match_source_hash"]
    assert len(new_match["events"]) == len(old_match["events"])
    games = checkpoints = 0
    for i, (old, new) in enumerate(zip(old_match["events"], new_match["events"])):
        if set(old) == {"Game"}:
            assert set(new) == {"Game"}
            before, after = out / f"match-{i}-old.json", out / f"match-{i}-audited.json"
            before.write_text(json.dumps(old["Game"]))
            run([auditor, before, after], f"match-{i}-audit")
            assert json.loads(after.read_text()) == new["Game"]
            games += 1
            checkpoints += len(new["Game"]["checkpoints"])
        else:
            assert new == old, "A match decision or result changed"
    headers = {"events", "engine_source_hash", "match_source_hash"}
    assert {k: v for k, v in old_match.items() if k not in headers} == {k: v for k, v in new_match.items() if k not in headers}
    assert (games, checkpoints) == (3, 1819)
    assert sources == source_hashes() and all(sha(ROOT / p) == h for p, h in guarded.items())
    result = {"scope": __doc__.strip(), "schema": 31, "engine_source_hash": hashes["engine"],
              "content_hash": hashes["turns"], "match_source_hash": new_match["match_source_hash"],
              "sources": sources, "guarded": guarded, "commands": commands, "scenarios": rows,
              "native_baseline": prior["native_baseline"],
              "featured_match": {"path": str(match_path.relative_to(ROOT)), "sha256": sha(match_path),
                                 "games": games, "game_checkpoints": checkpoints},
              "full_goal_complete": False, "bowmasters_implemented": False}
    (out / "verification.json").write_text(json.dumps(result, indent=2) + "\n")
    print("Verified three autonomous games, 1819 game checkpoints and every match decision", flush=True)


if __name__ == "__main__":
    main()
