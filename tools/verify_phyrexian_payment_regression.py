"""Reexecute the revolt checkpoint; only executable/source fingerprints may differ.

No normalizer removes state or decision fields. This is a development regression
audit of the payment foundation, not Surgical Extraction qualification.
"""
import copy
import json
import subprocess
from pathlib import Path

from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes


def main():
    out = ROOT / "artifacts/phyrexian-payment-regression"
    out.mkdir(exist_ok=False)
    runner = ROOT / "target/debug/mtg-runner"
    executable = sha(runner)
    script = Path(__file__)
    script_hash = sha(script)
    sources = source_hashes()
    baseline_path = ROOT / "artifacts/revolt-evidence.json"
    baseline = json.loads(baseline_path.read_text())
    audit_path = ROOT / "artifacts/revolt-upgrade-verified/verification.json"
    comparison_path = ROOT / "artifacts/differential/revolt-comparison.json"
    for path in [audit_path, comparison_path]:
        assert sha(path) == baseline["evidence"][str(path.relative_to(ROOT))]
    audit = json.loads(audit_path.read_text())
    rows = [(r["family"], r["scenario"], r["path"], r["sha256"]) for r in audit["scenarios"]]
    comparison = json.loads(comparison_path.read_text())
    rows += [("revolt", r["scenario"], r["rust_recording"], r["rust_recording_sha256"])
             for r in comparison["cases"]]
    assert len(rows) == 189
    new_engine = None

    def run(*args):
        result = subprocess.run([str(runner), *map(str, args)], cwd=ROOT,
                                capture_output=True, text=True, timeout=120)
        if result.returncode:
            raise RuntimeError(result.stderr)

    def compare_record(old, new):
        nonlocal new_engine
        assert old["schema"] == new["schema"] == 29
        assert old["engine_source_hash"] == baseline["engine_source_hash"]
        if new_engine is None:
            new_engine = new["engine_source_hash"]
        assert new["engine_source_hash"] == new_engine != old["engine_source_hash"]
        checked = copy.deepcopy(new)
        checked["engine_source_hash"] = old["engine_source_hash"]
        assert checked == old, "A case, decision, full-state hash, observation, prompt or content hash changed"

    verified = []
    for family, name, path, digest in rows:
        assert sha(ROOT / path) == digest
        old = json.loads((ROOT / path).read_text())
        directory = out / family
        directory.mkdir(exist_ok=True)
        case, recording = directory / f"{name}.input.json", directory / f"{name}.json"
        case.write_text(json.dumps(old["case"]))
        run("rules-scenario", case, recording)
        run("rules-verify", recording)
        compare_record(old, json.loads(recording.read_text()))
        verified.append({"previous": path, "previous_sha256": digest,
                         "path": str(recording.relative_to(ROOT)), "sha256": sha(recording),
                         "checkpoints": len(old["checkpoints"])})
    previous_match = ROOT / baseline["featured_match"]["path"]
    assert sha(previous_match) == baseline["featured_match"]["sha256"]
    old_match = json.loads(previous_match.read_text())
    config, match = out / "featured-config.json", out / "featured-match.json"
    config.write_text(json.dumps(old_match["config"]))
    run("controlled-match", config, match)
    run("match-verify", match)
    new_match = json.loads(match.read_text())
    checked = copy.deepcopy(new_match)
    assert checked["engine_source_hash"] == new_engine
    assert old_match["match_source_hash"] == baseline["match_source_hash"]
    assert checked["match_source_hash"] != old_match["match_source_hash"]
    for key in ["engine_source_hash", "match_source_hash"]:
        checked[key] = old_match[key]
    assert len(checked["events"]) == len(old_match["events"])
    games = frames = 0
    for old, new in zip(old_match["events"], checked["events"]):
        if "Game" in old:
            compare_record(old["Game"], new["Game"])
            new["Game"]["engine_source_hash"] = old["Game"]["engine_source_hash"]
            games += 1
            frames += len(old["Game"]["checkpoints"])
    assert checked == old_match, "Autonomous match behavior changed"
    assert sources == source_hashes() and executable == sha(runner)
    assert sha(script) == script_hash
    report = {"scope": "Payment foundation regression, all complete prior trajectories",
              "baseline_evidence": {"path": str(baseline_path.relative_to(ROOT)), "sha256": sha(baseline_path)},
              "engine_source_hash": new_engine, "sources": sources,
              "script_sha256": script_hash,
              "runner_sha256": executable, "scenarios": verified,
              "featured_match": {"path": str(match.relative_to(ROOT)), "sha256": sha(match),
                                 "games": games, "frames": frames},
              "full_goal_complete": False, "surgical_implemented": False}
    (out / "verification.json").write_text(json.dumps(report, indent=2) + "\n")
    print(f"Verified {len(verified)} complete trajectories and {games} autonomous games ({frames} frames)")


if __name__ == "__main__":
    main()
