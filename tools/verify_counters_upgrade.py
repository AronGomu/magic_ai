"""Reexecute Surgical's 198 scenarios and autonomous match after counter support.

Only the engine source fingerprint may change. Empty counters must not change
serialized states, observations, prompts, decisions, content or match behavior.
Existing recordings and native results are preserved, never rewritten.
"""
import copy
import json
import subprocess
from pathlib import Path

from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes


def compare_record(old, new, prior_engine, current_engine):
    assert prior_engine != current_engine
    assert old["schema"] == new["schema"] == 30
    assert old["engine_source_hash"] == prior_engine
    assert new["engine_source_hash"] == current_engine
    checked = copy.deepcopy(new)
    checked["engine_source_hash"] = prior_engine
    assert checked == old, "A case, content hash, full state, observation, prompt or decision changed"


def compare_match(old, new, prior_engine, current_engine):
    assert old["engine_source_hash"] == prior_engine
    assert new["engine_source_hash"] == current_engine
    checked = copy.deepcopy(new)
    checked["engine_source_hash"] = prior_engine
    assert len(checked["events"]) == len(old["events"])
    games = checkpoints = 0
    for before, after in zip(old["events"], checked["events"]):
        if "Game" in before:
            compare_record(before["Game"], after["Game"], prior_engine, current_engine)
            after["Game"]["engine_source_hash"] = prior_engine
            games += 1
            checkpoints += len(before["Game"]["checkpoints"])
    assert checked == old, "Autonomous match behavior or content changed"
    return games, checkpoints


def main():
    out = ROOT / "artifacts/counters-upgrade-regression"
    out.mkdir(exist_ok=False)
    runner = ROOT / "target/debug/mtg-runner"
    helper = ROOT / "target/debug/examples/surgical_content_hashes"
    script = Path(__file__).resolve()
    guarded = {str(p.relative_to(ROOT)): sha(p) for p in (runner, helper, script)}
    sources = source_hashes()
    baseline_path = ROOT / "artifacts/surgical-evidence.json"
    baseline_hash = sha(baseline_path)
    baseline = json.loads(baseline_path.read_text())
    native_path = ROOT / baseline["combined_native_report"]
    assert sha(native_path) == baseline["evidence"][str(native_path.relative_to(ROOT))]
    prior = json.loads(native_path.read_text())
    hashes = json.loads(subprocess.check_output([str(helper)], cwd=ROOT))
    assert hashes["turns"] == baseline["content_hash"]
    current_engine, prior_engine = hashes["engine"], baseline["engine_source_hash"]
    assert current_engine != prior_engine
    assert len(prior["scenarios"]) == 198
    assert len({(r["family"], r["scenario"]) for r in prior["scenarios"]}) == 198
    (out / "run-context.json").write_text(json.dumps({
        "sources": sources, "guarded": guarded, "baseline_sha256": baseline_hash,
        "engine": current_engine, "content_hashes": hashes,
    }, indent=2) + "\n")

    def run(*args):
        result = subprocess.run([str(runner), *map(str, args)], cwd=ROOT,
                                capture_output=True, text=True, timeout=180)
        if result.returncode:
            raise RuntimeError(result.stderr)

    rows = []
    for row in prior["scenarios"]:
        path = ROOT / row["path"]
        assert sha(path) == row["sha256"]
        old = json.loads(path.read_text())
        directory = out / row["family"]
        directory.mkdir(exist_ok=True)
        case, record = directory / (row["scenario"] + ".input.json"), directory / (row["scenario"] + ".json")
        with case.open("x") as f:
            json.dump(old["case"], f)
        run("rules-scenario", case, record)
        run("rules-verify", record)
        compare_record(old, json.loads(record.read_text()), prior_engine, current_engine)
        rows.append({"family": row["family"], "scenario": row["scenario"],
                     "previous": row["path"], "previous_sha256": row["sha256"],
                     "path": str(record.relative_to(ROOT)), "sha256": sha(record),
                     "checkpoints": len(old["checkpoints"])})
    previous_match = ROOT / baseline["featured_match"]["path"]
    assert sha(previous_match) == baseline["featured_match"]["sha256"]
    old_match = json.loads(previous_match.read_text())
    config, match = out / "featured-config.json", out / "featured-match.json"
    config.write_text(json.dumps(old_match["config"]))
    run("controlled-match", config, match)
    run("match-verify", match)
    games, checkpoints = compare_match(old_match, json.loads(match.read_text()), prior_engine, current_engine)
    assert (games, checkpoints) == (3, 1819)
    assert sources == source_hashes()
    assert all(sha(ROOT / p) == h for p, h in guarded.items())
    assert sha(baseline_path) == baseline_hash
    report = {"scope": __doc__.strip(), "baseline_sha256": baseline_hash,
              "baseline": str(baseline_path.relative_to(ROOT)),
              "sources": sources, "guarded": guarded, "engine_source_hash": current_engine,
              "content_hashes": hashes, "schema": 30, "scenarios": rows,
              "native_baseline": {"path": str(native_path.relative_to(ROOT)), "sha256": sha(native_path),
                                  "exact": prior["exact_in_both"],
                                  "explicit_discrepancies": prior["explicit_discrepancy_scenarios"]},
              "featured_match": {"path": str(match.relative_to(ROOT)), "sha256": sha(match),
                                 "games": games, "game_checkpoints": checkpoints},
              "full_goal_complete": False, "bowmasters_implemented": False}
    (out / "verification.json").write_text(json.dumps(report, indent=2) + "\n")
    print(f"Verified {len(rows)} complete trajectories and {games} autonomous games ({checkpoints} game checkpoints)")


if __name__ == "__main__":
    main()
