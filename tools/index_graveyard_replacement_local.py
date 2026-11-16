"""Seal a local-only graveyard replacement checkpoint without claiming card qualification."""
import datetime
import json
import re
import shutil
import subprocess
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes
from verify_graveyard_replacement_references import verify as verify_reference
from verify_graveyard_replacement_upgrade import match_source_hash


def save(path, value):
    with path.open("x") as f:
        json.dump(value, f, indent=2)
        f.write("\n")


def bound(path):
    return {"path": str(path.relative_to(ROOT)), "sha256": sha(path)}


def main():
    sources = source_hashes()
    frozen_path = ROOT / "artifacts/graveyard-replacement-verified-binaries/manifest.json"
    frozen = json.loads(frozen_path.read_text())
    for row in frozen.values():
        assert sha(ROOT / row["path"]) == row["sha256"]
    hashes = json.loads(subprocess.check_output([str(ROOT / "artifacts/graveyard-replacement-verified-binaries/graveyard_replacement_content_hashes")], cwd=ROOT))
    audit_path = ROOT / "artifacts/graveyard-replacement-upgrade-regression/verification.json"
    local_path = ROOT / "artifacts/graveyard-replacement-local/verification.json"
    audit, local = [json.loads(p.read_text()) for p in (audit_path, local_path)]
    assert audit["content_hashes"] == local["hashes"] == hashes
    assert audit["match_source_hash"] == match_source_hash()
    assert len(audit["scenarios"]) == 214 and len(local["scenarios"]) == 2 and local["frames"] == 16
    assert (audit["featured_match"]["games"], audit["featured_match"]["game_checkpoints"]) == (3, 1819)
    for report in (audit, local):
        assert report["sources"] == sources
        assert all(sha(ROOT / p) == h for p, h in report["guarded"].items())
    for row in audit["scenarios"]:
        assert sha(ROOT / row["path"]) == row["sha256"]
        assert sha(ROOT / row["previous"]) == row["previous_sha256"]
    for row in local["scenarios"]:
        assert sha(ROOT / row["recording"]) == row["recording_sha256"]
        assert sha(ROOT / row["input"]) == row["input_sha256"]
        assert all(sha(ROOT / p["path"]) == p["sha256"] for p in row["perspectives"])
    assert sha(ROOT / audit["featured_match"]["path"]) == audit["featured_match"]["sha256"]
    commands_path = ROOT / "artifacts/graveyard-replacement-validation-commands.json"
    commands = json.loads(commands_path.read_text())
    assert all(r["exit_code"] == 0 and sha(ROOT / r["log"]) == r["sha256"] for r in commands)
    rust = (ROOT / "artifacts/graveyard-replacement-workspace-tests.log").read_text()
    assert "test result: FAILED" not in rust
    rust_count = sum(map(int, re.findall(r"test result: ok\. (\d+) passed;", rust)))
    assert rust_count >= 486
    py = (ROOT / "artifacts/graveyard-replacement-python-tests.log").read_text()
    python_count = int(re.search(r"Ran (\d+) tests", py)[1])
    assert python_count >= 189 and "\nOK\n" in py
    assert not (ROOT / "artifacts/graveyard-replacement-format.log").read_text()
    references = verify_reference()

    prior_path = ROOT / "artifacts/bowmasters-boundaries-evidence.json"
    prior = json.loads(prior_path.read_text())
    archive_maps = []
    for relative in ("bowmasters-boundaries", "before-zone-replacements", "graveyard-replacement-preimplementation", "zone-replacements-before-replay-ui-fix"):
        mapping = json.loads((ROOT / "artifacts/checkpoint-archives" / relative / "manifest.json").read_text())
        archive_maps.append(mapping.get("sources", mapping))
        if "binaries" in mapping: archive_maps.append(mapping["binaries"])
    preserved = {}
    for name, digest in prior["evidence"].items():
        path = ROOT / name
        if path.exists() and sha(path) == digest: continue
        row = next((m[name] for m in archive_maps if name in m and m[name]["sha256"] == digest), None)
        assert row is not None, name
        assert sha(ROOT / row["path"]) == digest
        preserved[name] = row
    preservation_path = ROOT / "artifacts/graveyard-replacement-baseline-preservation.json"
    save(preservation_path, {"baseline": bound(prior_path), "entries_verified": len(prior["evidence"]), "changed_originals_preserved": preserved})

    archive = ROOT / "artifacts/checkpoint-archives/graveyard-replacement-local"
    archive.mkdir(exist_ok=False)
    paths = set(ROOT / p for p in sources)
    paths.update((ROOT / "crates").rglob("*.rs"))
    paths.update((ROOT / "fixtures/graveyard-replacements").glob("*.json"))
    paths.update((ROOT / "tools").glob("*graveyard_replacement*.py"))
    paths.update(ROOT / p for p in ("docs/STATUS.md", "docs/PLAN_2026_11_14_rust_mtg.md", "tools/test_revolt_upgrade.py"))
    manifest = {"sources": {}, "frozen_binaries": bound(frozen_path)}
    for path in sorted(paths):
        relative = path.relative_to(ROOT)
        dest = archive / "sources" / relative
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(path, dest)
        assert sha(path) == sha(dest)
        manifest["sources"][str(relative)] = bound(dest)
    manifest_path = archive / "manifest.json"
    save(manifest_path, manifest)
    evidence = set(paths) | {manifest_path, prior_path}
    # Do not redirect this indexer's output into a matching file: all bound logs
    # must be closed before hashing. The evidence index cannot hash itself.
    for path in (ROOT / "artifacts").glob("graveyard-replacement*"):
        if path.is_file(): evidence.add(path)
        else: evidence.update(p for p in path.rglob("*") if p.is_file())
    receipt = {
        "verified_at_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "scope": __doc__.strip(), "rules_schema": 33,
        "engine_source_hash": hashes["engine"], "content_hash": hashes["turns"],
        "match_source_hash": audit["match_source_hash"], "runtime_sources": sources,
        "validation": {"workspace_all_features_tests": rust_count, "python_tests": python_count,
                       "formatting": True, "strict_clippy": True, "gui_build": True,
                       "prior_scenarios": 214, "autonomous_games": 3, "game_checkpoints": 1819,
                       "new_local_scenarios": 2, "desktop_perspectives": 16,
                       "original_reference_tests_reverified": references},
        "upgrade_audit": bound(audit_path), "local_verification": bound(local_path),
        "featured_match": audit["featured_match"], "baseline_preservation": bound(preservation_path),
        "checkpoint_archive": bound(manifest_path),
        "evidence": {str(p.relative_to(ROOT)): sha(p) for p in sorted(evidence)},
        "full_goal_complete": False, "whole_card_or_deck_certified": False,
        "replacement_native_comparison_complete": False,
        "next": ["Translate shared replacement scenarios into both pinned native adapters.",
                 "Implement Dauthi Voidwalker's counters and exile-play permission.",
                 "Translate remaining upstream death/discard/sacrifice and layer interactions; complete M1-M7 gates."],
    }
    output = ROOT / "artifacts/graveyard-replacement-local-evidence.json"
    save(output, receipt)
    assert all(sha(ROOT / p) == h for p, h in receipt["evidence"].items())
    print(f"Sealed {len(receipt['evidence'])} evidence files; {rust_count} Rust / {python_count} Python tests")


if __name__ == "__main__":
    main()
