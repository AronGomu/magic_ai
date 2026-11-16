"""Verify ordinary desktop replay perspectives after the Reaver/Zombie Army fixture addition."""
import json
import subprocess
from pathlib import Path

from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes


def main():
    out = ROOT / "artifacts/bowmasters-boundaries-desktop-regression"
    out.mkdir(exist_ok=False)
    audit_path = ROOT / "artifacts/bowmasters-boundaries-upgrade-regression/verification.json"
    audit = json.loads(audit_path.read_text())
    desktop = ROOT / "target/debug/mtg-desktop"
    guarded = {str(p.relative_to(ROOT)): sha(p) for p in (audit_path, desktop, Path(__file__).resolve())}
    assert source_hashes() == audit["sources"]
    files = []

    def frame(path, name, *args):
        raw = subprocess.check_output([str(desktop), str(path), *map(str, args)], cwd=ROOT, text=True, timeout=180)
        value = json.loads(raw)
        assert value["verified"] and value["inspection"] is None
        destination = out / (name + ".json")
        destination.write_text(raw)
        files.append({"path": str(destination.relative_to(ROOT)), "sha256": sha(destination)})
        return value

    match_path = ROOT / audit["featured_match"]["path"]
    assert sha(match_path) == audit["featured_match"]["sha256"]
    match = json.loads(match_path.read_text())
    initial = frame(match_path, "match-initial", "--frame", 0)
    count = initial["frame"]["frame_count"]
    assert count == 1830
    final = frame(match_path, "match-final", "--frame", count - 1)
    assert final["frame"]["at_end"] and final["frame"]["content"]["Match"]["score"] == match["result"]
    game = next(e["Game"] for e in match["events"] if "Game" in e)
    index, checkpoint = next((i, c) for i, c in enumerate(game["checkpoints"])
                             if c["observations"][0]["turn"] and c["observations"][0]["turn"].get("draws_this_draw_step"))
    history = checkpoint["observations"][0]["turn"]["draws_this_draw_step"]
    assert history != [0, 0]
    for player_index, cli in enumerate(("one", "two")):
        visible = frame(match_path, "draw-step-" + cli, "--game", 1, "--checkpoint", index, "--player", cli)
        observation = visible["frame"]["content"]["Game"]["observation"]
        assert observation == checkpoint["observations"][player_index]
        assert observation["turn"]["draws_this_draw_step"] == history
    surgical = next(r for r in audit["scenarios"] if r["scenario"] == "surgicalZero")
    path = ROOT / surgical["path"]
    assert sha(path) == surgical["sha256"]
    record = json.loads(path.read_text())
    index, cp = next((i, c) for i, c in enumerate(record["checkpoints"])
                     if isinstance(c["resolution_prompt"], dict) and "SearchNameAndExile" in c["resolution_prompt"])
    for player_index, (player, cli) in enumerate((("One", "one"), ("Two", "two"))):
        visible = frame(path, "private-search-" + cli, "--game", 1, "--checkpoint", index, "--player", cli)
        shown = visible["frame"]["content"]["Game"]
        assert shown["observation"] == cp["observations"][player_index]
        if cp["resolution_prompt"]["SearchNameAndExile"]["actor"] == player:
            assert shown["prompt"] == {"Resolution": cp["resolution_prompt"]}
        else:
            assert shown["prompt"] is None and shown["next_decision"]["action"] is None
    assert source_hashes() == audit["sources"]
    assert all(sha(ROOT / p) == h for p, h in guarded.items())
    (out / "verification.json").write_text(json.dumps({"scope": __doc__.strip(), "guarded": guarded,
        "sources": audit["sources"], "schema": 32, "files": files, "featured_frame_count": count,
        "public_draw_history": history, "private_search_perspectives": 2, "inspection": None,
        "manual_gui_acceptance": False}, indent=2) + "\n")
    print("Verified six ordinary desktop frames, including both draw-history and private-search perspectives")


if __name__ == "__main__":
    main()
