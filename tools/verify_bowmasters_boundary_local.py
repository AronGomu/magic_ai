"""Record local Bowmasters boundary fixtures and verify every ordinary desktop perspective.

This does not run or claim shared native comparisons or manual GUI acceptance.
"""
import json
import subprocess
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes


def main():
    out = ROOT / "artifacts/bowmasters-boundaries-local"
    out.mkdir(exist_ok=False)
    runner, desktop = (ROOT / "target/debug" / name for name in ("mtg-runner", "mtg-desktop"))
    fixture_paths = sorted((ROOT / "fixtures/bowmasters-boundaries").glob("*.json"))
    assert len(fixture_paths) == 6
    paths = [runner, desktop, Path(__file__).resolve(), ROOT / "crates/mtg-runner/tests/common/bowmasters_boundaries.rs", *fixture_paths]
    guarded = {str(p.relative_to(ROOT)): sha(p) for p in paths}
    sources = source_hashes()
    hashes = json.loads(subprocess.check_output([str(ROOT / "target/debug/examples/bowmasters_boundary_content_hashes")], cwd=ROOT))
    context = {"guarded": guarded, "sources": sources, "hashes": hashes}
    (out / "run-context.json").write_text(json.dumps(context, indent=2) + "\n")
    rows = []
    frames = private = choices = 0
    for fixture in fixture_paths:
        directory = out / fixture.stem
        directory.mkdir()
        recording = directory / "recording.json"
        log = subprocess.run([str(runner), "rules-scenario", str(fixture), str(recording)], cwd=ROOT, capture_output=True, timeout=180)
        (directory / "execute.log").write_bytes(log.stdout + log.stderr)
        log.check_returncode()
        log = subprocess.run([str(runner), "rules-verify", str(recording)], cwd=ROOT, capture_output=True, timeout=180)
        (directory / "verify.log").write_bytes(log.stdout + log.stderr)
        log.check_returncode()
        record = json.loads(recording.read_text())
        assert record["schema"] == 32 and record["engine_source_hash"] == hashes["engine"] and record["content_hash"] == hashes["turns"]
        perspectives = []
        for index, cp in enumerate(record["checkpoints"]):
            for seat, cli in enumerate(("one", "two")):
                raw = subprocess.check_output([str(desktop), str(recording), "--game", "1", "--checkpoint", str(index), "--player", cli], cwd=ROOT, timeout=180)
                frame = json.loads(raw)
                assert frame["verified"] and frame["inspection"] is None
                shown = frame["frame"]["content"]["Game"]
                assert shown["observation"] == cp["observations"][seat]
                prompt = cp["resolution_prompt"]
                if prompt:
                    kind, detail = next(iter(prompt.items()))
                    actor = ("One", "Two")[seat]
                    if detail["actor"] == actor:
                        assert shown["prompt"] == {"Resolution": prompt}
                    else:
                        assert shown["prompt"] is None and shown["next_decision"]["action"] is None
                    if kind == "HandToTop": private += 1
                    if kind == "Amass": choices += 1
                path = directory / f"{index:03}-{cli}.json"
                path.write_bytes(raw)
                perspectives.append({"checkpoint": index, "player": cli, "path": str(path.relative_to(ROOT)), "sha256": sha(path)})
                frames += 1
        rows.append({"scenario": fixture.stem, "input": str(fixture.relative_to(ROOT)), "input_sha256": sha(fixture),
                     "recording": str(recording.relative_to(ROOT)), "recording_sha256": sha(recording),
                     "checkpoints": len(record["checkpoints"]), "perspectives": perspectives})
    assert choices == 0 and private == 8
    assert source_hashes() == sources and all(sha(ROOT / p) == h for p, h in guarded.items())
    report = {**context, "scope": __doc__.strip(), "scenarios": rows, "frames": frames,
              "private_brainstorm_perspectives": private, "army_choice_perspectives": choices,
              "native_comparison_complete": False, "manual_gui_acceptance": False, "full_goal_complete": False}
    (out / "verification.json").write_text(json.dumps(report, indent=2) + "\n")
    print(f"Verified {len(rows)} local scenarios and {frames} desktop perspectives, including {choices} Army-choice and {private} private Brainstorm views")


if __name__ == "__main__":
    main()
