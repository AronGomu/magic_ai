"""Reexecute all 313 prior schema-39 trajectories with schema-40 radiation support.

Only validated schema, engine, catalogue and match-source headers may differ.
Full states, views, prompts, decisions and match outcomes must remain exact.
"""
import copy
import hashlib
import json
import subprocess
from pathlib import Path

from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes

OLD_ENGINE = "af0cbaf7d3c23653b69712b34722c95faa31e723bd5b07ee48b4bce3b5541f32"
OLD_CONTENT = "317015d0ed33e13a10be1e02529c625b466c78c02cab4f1a6e3b830bbfdc99b8"
OLD_MATCH = "51e92ed6bf48cada485477b17e921cd86b4eb83c95d3521924b2794ec17c6015"
DAMAGE = "31035fa5a3dc9ab3b515362e46684beea12e92285e2bb0bb6d2e37b286b7ac78"


def match_source_hash():
    # Same ordered source identity contract as matches.rs::source_hash().
    paths = ["crates/mtg-runner/src/" + n + ".rs" for n in ("matches", "seeded", "session", "recording")]
    paths += ["crates/mtg-cards/src/lib.rs", "crates/mtg-policy/src/match_play.rs"]
    raw = json.dumps([(ROOT / p).read_text() for p in paths], ensure_ascii=False, separators=(",", ":")).encode()
    return hashlib.sha256(raw).hexdigest()


def compare_record(old, new, hashes):
    assert hashes["prior_turns"] == OLD_CONTENT and hashes["damage"] == DAMAGE
    assert old["schema"] == 39 and new["schema"] == 40
    assert old["engine_source_hash"] == OLD_ENGINE
    assert new["engine_source_hash"] == hashes["engine"] != OLD_ENGINE
    damage = old["case"]["flow"] == "DamageBoundary"
    assert old["content_hash"] == (DAMAGE if damage else OLD_CONTENT)
    assert new["content_hash"] == hashes["damage" if damage else "turns"]
    checked = copy.deepcopy(new)
    for key in ("schema", "engine_source_hash", "content_hash"):
        checked[key] = old[key]
    assert checked == old, "A case, decision, full-state hash, observation or prompt changed"


def compare_match(old, new, hashes, current_match):
    assert old["engine_source_hash"] == OLD_ENGINE
    assert new["engine_source_hash"] == hashes["engine"] != OLD_ENGINE
    assert old["match_source_hash"] == OLD_MATCH and new["match_source_hash"] == current_match == OLD_MATCH
    assert old["content_hash"] == OLD_CONTENT and new["content_hash"] == hashes["turns"]
    checked = copy.deepcopy(new)
    for key in ("engine_source_hash", "match_source_hash", "content_hash"):
        checked[key] = old[key]
    assert len(old["events"]) == len(checked["events"])
    games = checkpoints = 0
    for before, after in zip(old["events"], checked["events"]):
        if "Game" in before:
            compare_record(before["Game"], after["Game"], hashes)
            for key in ("schema", "engine_source_hash", "content_hash"):
                after["Game"][key] = before["Game"][key]
            games += 1
            checkpoints += len(before["Game"]["checkpoints"])
    assert checked == old, "Autonomous match behavior changed"
    return games, checkpoints


def main():
    out = ROOT / "artifacts/radiation-upgrade-regression/first"
    out.mkdir(parents=True, exist_ok=False)
    baseline_path = ROOT / "artifacts/mill-watchers-native-evidence.json"
    baseline = json.loads(baseline_path.read_text())
    prior_path = ROOT / baseline["combined_native_report"]
    assert sha(prior_path) == baseline["evidence"][str(prior_path.relative_to(ROOT))]
    prior = json.loads(prior_path.read_text())
    runner = ROOT / "artifacts/radiation-verified-binaries/mtg-runner"
    helper = ROOT / "artifacts/radiation-verified-binaries/radiation_content_hashes"
    sources = source_hashes()
    previous_upgrade_path = ROOT / "artifacts/mill-watchers-upgrade-regression/first/verification.json"
    paths = [Path(__file__).resolve(), runner, helper, baseline_path, prior_path, previous_upgrade_path,
             ROOT / "crates/mtg-runner/examples/radiation_content_hashes.rs"]
    guarded = {str(p.relative_to(ROOT)): sha(p) for p in paths}
    hashes = json.loads(subprocess.check_output([str(helper)], cwd=ROOT))
    current_match = match_source_hash()
    (out / "run-context.json").write_text(json.dumps({"sources": sources, "guarded": guarded, "hashes": hashes,
                                                    "match_source_hash": current_match}, indent=2) + "\n")
    commands = []

    def run(args, label):
        result = subprocess.run([str(runner), *map(str, args)], cwd=ROOT, capture_output=True, timeout=180)
        log = out / (label + ".log")
        log.parent.mkdir(parents=True, exist_ok=True)
        with log.open("xb") as f:
            f.write(result.stdout + result.stderr)
        commands.append({"args": list(map(str, args)), "exit_code": result.returncode,
                         "log": str(log.relative_to(ROOT)), "sha256": sha(log)})
        (out / "commands.json").write_text(json.dumps(commands, indent=2) + "\n")
        if result.returncode:
            raise RuntimeError("Audit failed: " + str(log))

    assert len(prior["scenarios"]) == 313
    assert len({(r["family"], r["scenario"]) for r in prior["scenarios"]}) == 313
    rows = []
    for row in prior["scenarios"]:
        path = ROOT / row["path"]
        assert sha(path) == row["sha256"]
        old = json.loads(path.read_text())
        directory = out / row["family"]
        directory.mkdir(exist_ok=True)
        case, recording = directory / (row["scenario"] + ".input.json"), directory / (row["scenario"] + ".json")
        with case.open("x") as f:
            json.dump(old["case"], f)
        run(["rules-scenario", case, recording], row["family"] + "/" + row["scenario"] + "-execute")
        run(["rules-verify", recording], row["family"] + "/" + row["scenario"] + "-verify")
        compare_record(old, json.loads(recording.read_text()), hashes)
        rows.append({"family": row["family"], "scenario": row["scenario"], "previous": row["path"],
                     "previous_sha256": row["sha256"], "path": str(recording.relative_to(ROOT)),
                     "sha256": sha(recording), "checkpoints": len(old["checkpoints"])})
    featured = json.loads(previous_upgrade_path.read_text())["featured_match"]
    previous_match = ROOT / featured["path"]
    assert sha(previous_match) == featured["sha256"]
    old_match = json.loads(previous_match.read_text())
    config, match = out / "featured-config.json", out / "featured-match.json"
    config.write_text(json.dumps(old_match["config"]))
    run(["controlled-match", config, match], "match-execute")
    run(["match-verify", match], "match-verify")
    games, checkpoints = compare_match(old_match, json.loads(match.read_text()), hashes, current_match)
    assert (games, checkpoints) == (3, 1819)
    assert source_hashes() == sources
    assert all(sha(ROOT / p) == h for p, h in guarded.items())
    report = {"scope": __doc__.strip(), "schema": 40, "engine_source_hash": hashes["engine"],
              "content_hashes": hashes, "match_source_hash": current_match, "sources": sources, "guarded": guarded,
              "commands": commands, "scenarios": rows, "native_baseline": {"path": str(prior_path.relative_to(ROOT)), "sha256": sha(prior_path)},
              "featured_match": {"path": str(match.relative_to(ROOT)), "sha256": sha(match),
                                 "games": games, "game_checkpoints": checkpoints},
              "full_goal_complete": False, "new_radiation_native_comparison_complete": False}
    (out / "verification.json").write_text(json.dumps(report, indent=2) + "\n")
    print(f"Verified {len(rows)} prior complete trajectories and {games} autonomous games ({checkpoints} game checkpoints)")


if __name__ == "__main__":
    main()
