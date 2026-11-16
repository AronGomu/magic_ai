"""Record Leyline opening fixtures and check every ordinary desktop perspective.

Local replay/UI evidence only; no shared native or manual GUI acceptance claim.
"""
import json
import subprocess
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes


def main():
    out = ROOT / "artifacts/leyline-opening-shared-local"
    out.mkdir(exist_ok=False)
    runner, desktop = (ROOT / "artifacts/graveyard-replacement-verified-binaries" / name for name in ("mtg-runner", "mtg-desktop"))
    fixture_paths = sorted((ROOT / "fixtures/leyline-opening").glob("*.json"))
    assert len(fixture_paths) == 8
    paths = [runner, desktop, Path(__file__).resolve(), ROOT / "crates/mtg-runner/tests/common/leyline_opening.rs", *fixture_paths]
    guarded = {str(p.relative_to(ROOT)): sha(p) for p in paths}
    sources = source_hashes()
    hashes = json.loads(subprocess.check_output([str(ROOT / "artifacts/graveyard-replacement-verified-binaries/graveyard_replacement_content_hashes")], cwd=ROOT))
    context = {"guarded": guarded, "sources": sources, "hashes": hashes}
    (out / "run-context.json").write_text(json.dumps(context, indent=2) + "\n")
    rows = []
    frames = 0
    prompt_views = {'Mulligan': 0, 'Bottom': 0, 'BeginOnBattlefield': 0}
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
        assert record["schema"] == 33 and record["engine_source_hash"] == hashes["engine"] and record["content_hash"] == hashes["turns"]
        perspectives = []
        for index, cp in enumerate(record["checkpoints"]):
            for seat, cli in enumerate(("one", "two")):
                raw = subprocess.check_output([str(desktop), str(recording), "--game", "1", "--checkpoint", str(index), "--player", cli], cwd=ROOT, timeout=180)
                frame = json.loads(raw)
                assert frame["verified"] and frame["inspection"] is None
                shown = frame["frame"]["content"]["Game"]
                assert shown["observation"] == cp["observations"][seat]
                prompt = cp.get("opening_prompt")
                if prompt:
                    kind, detail = next(iter(prompt.items()))
                    prompt_views[kind] += 1
                    actor = ("One", "Two")[seat]
                    assert shown["decision_actor"] == detail["actor"]
                    if detail["actor"] == actor:
                        assert shown["prompt"] == {"Opening": prompt}
                    else:
                        assert shown["prompt"] is None and shown["next_decision"]["action"] is None
                view = shown["observation"]["state"]
                assert all(o["owner"] == ("One", "Two")[seat] and o["zone"] == "Hand" for o in view["own_hand"])
                assert all(o["zone"] not in ("Hand", "Library") for o in view["public_objects"])
                path = directory / f"{index:03}-{cli}.json"
                path.write_bytes(raw)
                perspectives.append({"checkpoint": index, "player": cli, "path": str(path.relative_to(ROOT)), "sha256": sha(path)})
                frames += 1
        rows.append({"scenario": fixture.stem, "input": str(fixture.relative_to(ROOT)), "input_sha256": sha(fixture),
                     "recording": str(recording.relative_to(ROOT)), "recording_sha256": sha(recording),
                     "checkpoints": len(record["checkpoints"]), "perspectives": perspectives})
    assert frames == 94 and prompt_views == {'Mulligan': 38, 'Bottom': 6, 'BeginOnBattlefield': 34}
    assert source_hashes() == sources and all(sha(ROOT / p) == h for p, h in guarded.items())
    report = {**context, "scope": __doc__.strip(), "scenarios": rows, "frames": frames,
              "prompt_perspectives": prompt_views,
              "native_comparison_complete": False, "manual_gui_acceptance": False, "full_goal_complete": False}
    (out / "verification.json").write_text(json.dumps(report, indent=2) + "\n")
    print(f"Verified {len(rows)} local scenarios and {frames} desktop perspectives, including {prompt_views}")


if __name__ == "__main__":
    main()
