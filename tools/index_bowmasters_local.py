"""Seal the completed local checkpoint without replacing any prior evidence."""
import datetime
import hashlib
import json
import re
import shutil
import subprocess
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes
from verify_bowmasters_reference import verify as verify_reference


def save(path, value):
    with path.open("x") as f:
        json.dump(value, f, indent=2)
        f.write("\n")


def main():
    hashes = json.loads(subprocess.check_output([str(ROOT / "target/debug/examples/bowmasters_content_hashes")], cwd=ROOT))
    sources = source_hashes()
    reports = [ROOT / ("artifacts/" + p + "/verification.json") for p in
               ("bowmasters-upgrade-regression", "bowmasters-local", "bowmasters-desktop-regression")]
    audit, local, desktop = (json.loads(p.read_text()) for p in reports)
    for report in (audit, local, desktop):
        assert report["sources"] == sources
        assert all(sha(ROOT / p) == h for p, h in report["guarded"].items())
    assert audit["content_hashes"] == local["hashes"] == hashes
    assert len(audit["scenarios"]) == 198 and len(local["scenarios"]) == 10
    assert audit["featured_match"]["game_checkpoints"] == 1819
    assert local["frames"] == 300 and desktop["featured_frame_count"] == 1830
    for row in audit["scenarios"]:
        assert sha(ROOT / row["path"]) == row["sha256"]
        assert sha(ROOT / row["previous"]) == row["previous_sha256"]
    for row in local["scenarios"]:
        assert sha(ROOT / row["recording"]) == row["recording_sha256"]
        assert sha(ROOT / row["input"]) == row["input_sha256"]
        for frame in row["perspectives"]:
            assert sha(ROOT / frame["path"]) == frame["sha256"]
    for row in desktop["files"]:
        assert sha(ROOT / row["path"]) == row["sha256"]
    assert sha(ROOT / audit["featured_match"]["path"]) == audit["featured_match"]["sha256"]
    reference_path = ROOT / "artifacts/bowmasters-reference-inspection.json"
    reference = verify_reference(json.loads(reference_path.read_text()))

    workspace_log = ROOT / "artifacts/bowmasters-workspace-tests.log"
    workspace_text = workspace_log.read_text()
    rust_count = sum(map(int, re.findall(r"test result: ok\. (\d+) passed;", workspace_text)))
    assert rust_count == 472 and "test result: FAILED" not in workspace_text
    python_log = ROOT / "artifacts/bowmasters-python-tests.log"
    assert "Ran 173 tests" in python_log.read_text() and "\nOK\n" in python_log.read_text()
    human_log = ROOT / "artifacts/bowmasters-human-fixed-tests.log"
    assert "test decisions::tests::human_amass_requires_one_army_and_submits_the_selected_identity ... ok" in human_log.read_text()
    gui_log = ROOT / "artifacts/bowmasters-gui-tests.log"
    assert "test result: ok. 5 passed; 0 failed" in gui_log.read_text()
    assert "Finished `dev` profile" in (ROOT / "artifacts/bowmasters-clippy.log").read_text()
    assert not (ROOT / "artifacts/bowmasters-format.log").read_text()

    baseline_path = ROOT / "artifacts/draws-evidence.json"
    baseline = json.loads(baseline_path.read_text())
    previous_archive_path = ROOT / "artifacts/checkpoint-archives/draws/manifest.json"
    previous_archive = json.loads(previous_archive_path.read_text())
    for rows in (previous_archive["sources"], previous_archive["binaries"]):
        for row in rows.values():
            assert sha(ROOT / row["path"]) == row["sha256"]
    unchanged, preserved = {}, {}
    for path, digest in baseline["evidence"].items():
        if (ROOT / path).exists() and sha(ROOT / path) == digest:
            unchanged[path] = digest
        else:
            row = previous_archive["sources"][path]
            assert row["sha256"] == digest and sha(ROOT / row["path"]) == digest
            preserved[path] = row
    preservation_path = ROOT / "artifacts/bowmasters-baseline-preservation.json"
    save(preservation_path, {"baseline": str(baseline_path.relative_to(ROOT)), "baseline_sha256": sha(baseline_path),
                            "unchanged": unchanged, "changed_originals_preserved": preserved,
                            "prior_archive": str(previous_archive_path.relative_to(ROOT)), "prior_archive_sha256": sha(previous_archive_path)})

    archive = ROOT / "artifacts/checkpoint-archives/bowmasters-local"
    archive.mkdir(exist_ok=False)
    source_paths = set(ROOT / p for p in sources)
    source_paths.update((ROOT / "crates").rglob("*.rs"))
    source_paths.update((ROOT / "fixtures/bowmasters").glob("*.json"))
    source_paths.update((ROOT / "tools").glob("*bowmasters*.py"))
    source_paths.update(ROOT / p for p in ("docs/STATUS.md", "docs/PLAN_2026_11_14_rust_mtg.md", "README.md",
                                         "tools/test_draw_upgrade.py", "tools/test_revolt_upgrade.py",
                                         "tools/compare_damage_scenarios.py", "tools/adapters/xmage/MagicAiBowmastersBoundaryTest.java"))
    manifest = {"scope": "Local Bowmasters/amass checkpoint; native shared comparisons remain pending", "sources": {}, "binaries": {}}
    for path in sorted(source_paths):
        relative = path.relative_to(ROOT)
        destination = archive / "sources" / relative
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(path, destination)
        digest = sha(path)
        assert sha(destination) == digest
        manifest["sources"][str(relative)] = {"path": str(destination.relative_to(ROOT)), "sha256": digest}
    (archive / "binaries").mkdir()
    for relative in ("target/debug/mtg-runner", "target/debug/mtg-desktop", "target/debug/examples/bowmasters_content_hashes", "target/debug/examples/bowmasters_fixtures"):
        path = ROOT / relative
        destination = archive / "binaries" / path.name
        shutil.copy2(path, destination)
        digest = sha(path)
        assert sha(destination) == digest
        manifest["binaries"][relative] = {"path": str(destination.relative_to(ROOT)), "sha256": digest}
    manifest_path = archive / "manifest.json"
    save(manifest_path, manifest)

    files = set(source_paths)
    files.update((ROOT / "artifacts").glob("bowmasters-*.log"))
    files.update((ROOT / "artifacts").glob("amass-*.log"))
    for directory in ("bowmasters-upgrade-regression", "bowmasters-local", "bowmasters-desktop-regression",
                      "bowmasters-fixture-attempts", "bowmasters-human-first-attempt"):
        files.update(p for p in (ROOT / "artifacts" / directory).rglob("*") if p.is_file())
    files.update((preservation_path, manifest_path, previous_archive_path, baseline_path, reference_path,
                  ROOT / "artifacts/bowmasters-reference-inspection.json", ROOT / audit["native_baseline"]["path"]))
    evidence = {str(p.relative_to(ROOT)): sha(p) for p in sorted(files)}
    receipt = {
        "verified_at_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "scope": "Local Bowmasters, Army subtypes and resumable non-target amass; complete prior replay preservation",
        "full_goal_complete": False, "whole_card_or_deck_certified": False,
        "bowmasters_local_implemented": True, "bowmasters_native_comparison_complete": False,
        "rules_schema": 32, "engine_source_hash": hashes["engine"], "content_hash": hashes["turns"],
        "match_source_hash": audit["match_source_hash"], "runtime_sources": sources,
        "validation": {"workspace_tests": rust_count, "python_tests": 173, "new_clickable_army_test": 1,
                       "gui_regressions": 5, "strict_clippy": True, "formatting": True,
                       "local_scenarios": 10, "local_desktop_perspectives": 300,
                       "prior_scenarios": 198, "autonomous_games": 3, "game_checkpoints": 1819,
                       "native_reference_receipts_rechecked": reference},
        "upgrade_audit": str(reports[0].relative_to(ROOT)), "local_verification": str(reports[1].relative_to(ROOT)),
        "desktop_regression": str(reports[2].relative_to(ROOT)), "featured_match": audit["featured_match"],
        "native_baseline": audit["native_baseline"], "checkpoint_archive": str(manifest_path.relative_to(ROOT)),
        "baseline_preservation": str(preservation_path.relative_to(ROOT)), "evidence": evidence,
        "next": "Shared Bowmasters adapters/projections on pinned XMage and Forge, with explicit discrepancy review",
    }
    assert sources == source_hashes() and all(sha(ROOT / p) == h for p, h in evidence.items())
    receipt_path = ROOT / "artifacts/bowmasters-local-evidence.json"
    save(receipt_path, receipt)
    print(f"Sealed {len(evidence)} evidence files, {len(manifest['sources'])} archived sources, four binaries; "
          f"preserved {len(unchanged)} unchanged prior files and {len(preserved)} exact original sources")


if __name__ == "__main__":
    main()
