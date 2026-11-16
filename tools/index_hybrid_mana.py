"""Seal hybrid payment support without claiming Fracturing Gust/native qualification."""
import datetime
import json
import re
import shutil
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes


def save(path, value):
    with path.open("x") as f:
        json.dump(value, f, indent=2)
        f.write("\n")


def main():
    prior_path = ROOT / "artifacts/simultaneous-deaths-evidence.json"
    prior = json.loads(prior_path.read_text())
    before = ROOT / "artifacts/checkpoint-archives/before-hybrid-mana"
    originals = json.loads((before / "manifest.json").read_text())["files"]
    preserved = {}
    for path, digest in (prior["evidence"] | prior["runtime_sources"]).items():
        if sha(ROOT / path) != digest:
            assert originals[path] == digest and sha(before / path) == digest, path
            preserved[path] = str((before / path).relative_to(ROOT))
    audit_path = ROOT / "artifacts/hybrid-upgrade-regression/verification.json"
    audit = json.loads(audit_path.read_text())
    assert audit["sources"] == source_hashes()
    assert len(audit["scenarios"]) == 270
    assert audit["featured_match"]["games"] == 3 and audit["featured_match"]["game_checkpoints"] == 1819
    assert all(c["exit_code"] == 0 and sha(ROOT / c["log"]) == c["sha256"] for c in audit["commands"])
    assert all(sha(ROOT / p) == h for p, h in audit["guarded"].items())
    commands = json.loads((ROOT / "artifacts/hybrid-mana-local/commands.json").read_text())
    assert all(c["exit_code"] == 0 and sha(ROOT / c["log"]) == c["sha256"] for c in commands)
    tests = (ROOT / "artifacts/hybrid-mana-local/workspace-tests-third.log").read_text()
    rust_count = sum(map(int, re.findall(r"test result: ok\. (\d+) passed", tests)))
    assert rust_count >= 541 and "test result: FAILED" not in tests
    python = (ROOT / "artifacts/hybrid-mana-local/python-tests-second.log").read_text()
    assert "Ran 230 tests" in python and "\nOK\n" in python
    hashes = audit["content_hashes"]
    assert hashes["turns"] == hashes["prior_turns"] == prior["content_hash"]
    design_path = ROOT / "artifacts/hybrid-mana-design/implementation.json"
    design = json.loads(design_path.read_text())
    assert all(sha(ROOT / p) == h for p, h in design["sources"].items())
    old_inventory_path = ROOT / prior["combined_native_report"]
    old = json.loads(old_inventory_path.read_text())
    rows = []
    for original, upgraded in zip(old["scenarios"], audit["scenarios"]):
        assert (original["family"], original["scenario"]) == (upgraded["family"], upgraded["scenario"])
        assert original["path"] == upgraded["previous"] and original["sha256"] == upgraded["previous_sha256"]
        row = dict(original)
        row.update(path=upgraded["path"], sha256=upgraded["sha256"], previous_native_basis=original["path"], previous_native_basis_sha256=original["sha256"])
        assert sha(ROOT / row["path"]) == row["sha256"]
        rows.append(row)
    exact = sum(all(r["matches"].values()) for r in rows)
    assert exact == 255
    combined = ROOT / "artifacts/hybrid-combined-native.json"
    save(combined, {"scope": "270 prior native comparisons retained through exact full-trajectory replay; no new hybrid native comparison", "schema": 36,
        "engine_source_hash": hashes["engine"], "content_hash": hashes["turns"],
        "prior_native_baseline": {"path": str(old_inventory_path.relative_to(ROOT)), "sha256": sha(old_inventory_path)},
        "upgrade_audit": {"path": str(audit_path.relative_to(ROOT)), "sha256": sha(audit_path)},
        "scenarios": rows, "exact_in_both": exact, "explicit_discrepancies": 270-exact,
        "full_goal_complete": False, "whole_card_or_deck_certified": False})
    files = set()
    for base in ("artifacts/hybrid-mana-local", "artifacts/hybrid-mana-design", "artifacts/hybrid-upgrade-regression", "artifacts/hybrid-verified-binaries"):
        files.update(p for p in (ROOT / base).rglob("*") if p.is_file())
    files.update(ROOT / p for p in source_hashes())
    files.update([combined, prior_path, before / "manifest.json", ROOT / "docs/STATUS.md"])
    files.update(ROOT / p for p in preserved.values())
    paths = list((ROOT / "crates").rglob("*.rs")) + list((ROOT / "tools").glob("*.py")) + [ROOT / "docs/STATUS.md"]
    changed = [p for p in paths if originals.get(str(p.relative_to(ROOT))) != sha(p)]
    archive = ROOT / "artifacts/checkpoint-archives/hybrid-mana"
    archive.mkdir()
    manifest = {}
    for path in changed:
        relative = path.relative_to(ROOT)
        copy = archive / relative
        copy.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(path, copy)
        manifest[str(relative)] = {"path": str(copy.relative_to(ROOT)), "sha256": sha(copy)}
        files.update([path, copy])
    save(archive / "manifest.json", manifest)
    files.add(archive / "manifest.json")
    report = {"verified_at_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "scope": __doc__, "rules_schema": 36, "engine_source_hash": hashes["engine"], "content_hash": hashes["turns"],
        "runtime_sources": source_hashes(), "validation": commands, "rust_tests": rust_count, "python_tests": 230,
        "upgrade_audit": str(audit_path.relative_to(ROOT)), "combined_native_report": str(combined.relative_to(ROOT)),
        "combined_counts": {"scenarios": 270, "exact_in_both": 255, "explicit_discrepancies": 15},
        "baseline_preservation": preserved, "checkpoint_archive": str((archive / "manifest.json").relative_to(ROOT)),
        "evidence": {str(p.relative_to(ROOT)): sha(p) for p in sorted(files)},
        "full_goal_complete": False, "whole_card_or_deck_certified": False,
        "next": "Batch artifact/enchantment destruction and destroyed-count life gain; Fracturing Gust and all four preserved upstream translations remain pending."}
    save(ROOT / "artifacts/hybrid-mana-evidence.json", report)
    print(f"Sealed {len(files)} evidence files; {rust_count} Rust tests, 230 Python tests; 270 prior trajectories preserved")


if __name__ == "__main__":
    main()
