"""Record simultaneous Pashalik death fixtures and check every ordinary desktop perspective.

Local replay/UI evidence only; no shared native or manual GUI acceptance claim.
"""
import json
import subprocess
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes


def main():
    out = ROOT / "artifacts/simultaneous-deaths-views"
    out.mkdir(exist_ok=False)
    runner, desktop = (ROOT / "artifacts/pashalik-verified-binaries" / name for name in ("mtg-runner", "mtg-desktop"))
    fixture_paths = sorted((ROOT / "fixtures/simultaneous-deaths").glob("*.json"))
    assert len(fixture_paths) == 9
    paths = [runner, desktop, Path(__file__).resolve(), ROOT / "crates/mtg-runner/tests/common/simultaneous_deaths.rs", *fixture_paths]
    guarded = {str(p.relative_to(ROOT)): sha(p) for p in paths}
    sources = source_hashes()
    hashes = json.loads(subprocess.check_output([str(ROOT / "artifacts/pashalik-verified-binaries/pashalik_content_hashes")], cwd=ROOT))
    context = {"guarded": guarded, "sources": sources, "hashes": hashes}
    (out / "run-context.json").write_text(json.dumps(context, indent=2) + "\n")
    rows = []
    frames = private = choices = targets = activations = names = orders = 0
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
        repeat = directory / "repeat.json"
        log = subprocess.run([str(runner), "rules-scenario", str(fixture), str(repeat)], cwd=ROOT, capture_output=True, timeout=180)
        (directory / "repeat.log").write_bytes(log.stdout + log.stderr)
        log.check_returncode()
        assert repeat.read_bytes() == recording.read_bytes()
        record = json.loads(recording.read_text())
        assert record["schema"] == 35 and record["engine_source_hash"] == hashes["engine"] and record["content_hash"] == hashes["turns"]
        perspectives = []
        for index, cp in enumerate(record["checkpoints"]):
            for seat, cli in enumerate(("one", "two")):
                raw = subprocess.check_output([str(desktop), str(recording), "--game", "1", "--checkpoint", str(index), "--player", cli], cwd=ROOT, timeout=180)
                frame = json.loads(raw)
                assert frame["verified"] and frame["inspection"] is None
                shown = frame["frame"]["content"]["Game"]
                assert shown["observation"] == cp["observations"][seat]
                sacrifice_prompts = cp.get("sacrifice_activation_prompts", [])
                if sacrifice_prompts:
                    activations += 1
                    actor = ("One", "Two")[seat]
                    if cp["priority_prompt"]["actor"] == actor:
                        assert shown["prompt"]["Priority"]["sacrifices"] == sacrifice_prompts
                    else:
                        assert shown["prompt"] is None and shown["next_decision"]["action"] is None
                prompt = cp.get("replacement_prompt")
                opening = cp.get("resolution_prompt")
                target = cp.get("trigger_target_prompt")
                order = cp.get("trigger_prompt")
                if prompt or opening or target or order:
                    if prompt:
                        expected = {"Replacement": prompt}
                        detail = prompt
                        choices += 1
                    elif order:
                        expected = {"Triggers": order}
                        detail = order
                        orders += 1
                    elif target:
                        expected = {"TriggerTarget": target}
                        detail = target
                        targets += 1
                    else:
                        expected = {"Resolution": opening}
                        kind, detail = next(iter(opening.items()))
                        if kind == "RevealHandDiscardNonland": private += 1
                        if kind == "NameCard": names += 1
                    actor = ("One", "Two")[seat]
                    assert shown["decision_actor"] == detail["actor"]
                    if detail["actor"] == actor:
                        assert shown["prompt"] == expected
                    else:
                        assert shown["prompt"] is None and shown["next_decision"]["action"] is None
                path = directory / f"{index:03}-{cli}.json"
                path.write_bytes(raw)
                perspectives.append({"checkpoint": index, "player": cli, "path": str(path.relative_to(ROOT)), "sha256": sha(path)})
                frames += 1
        rows.append({"scenario": fixture.stem, "input": str(fixture.relative_to(ROOT)), "input_sha256": sha(fixture),
                     "recording": str(recording.relative_to(ROOT)), "recording_sha256": sha(recording),
                     "checkpoints": len(record["checkpoints"]), "perspectives": perspectives})
    assert choices == 2 and private == 0 and targets == 18 and frames == 254
    assert activations == 24 and names == 0 and orders == 2
    assert source_hashes() == sources and all(sha(ROOT / p) == h for p, h in guarded.items())
    report = {**context, "scope": __doc__.strip(), "scenarios": rows, "frames": frames,
              "trigger_order_perspectives": orders, "sacrifice_activation_perspectives": activations, "named_card_perspectives": names, "trigger_target_perspectives": targets, "discard_choice_perspectives": private, "replacement_choice_perspectives": choices,
              "native_comparison_complete": False, "manual_gui_acceptance": False, "full_goal_complete": False}
    (out / "verification.json").write_text(json.dumps(report, indent=2) + "\n")
    print(f"Verified {len(rows)} local scenarios and {frames} desktop perspectives, including {targets} trigger-target views")


if __name__ == "__main__":
    main()
