"""Seal local death events/Supplier evidence; new shared-native comparisons remain pending."""
import datetime
import json
import re
import shutil
import subprocess
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes
from verify_supplier_references import verify as verify_original


def save(path, value):
    with path.open('x') as f:
        json.dump(value, f, indent=2)
        f.write('\n')


def bound(path):
    return {'path': str(path.relative_to(ROOT)), 'sha256': sha(path)}


def main():
    prior_path = ROOT / 'artifacts/leyline-opening-evidence.json'
    prior = json.loads(prior_path.read_text())
    before_paths = [ROOT / 'artifacts/checkpoint-archives' / p / 'manifest.json'
                    for p in ('before-death-events', 'before-death-events-python')]
    archived = {}
    for path in before_paths:
        archived.update(json.loads(path.read_text()))
    for row in archived.values():
        assert sha(ROOT / row['path']) == row['sha256']
    preserved = {}
    for path, digest in {**prior['evidence'], **prior['runtime_sources']}.items():
        if sha(ROOT / path) != digest:
            assert path in archived and archived[path]['sha256'] == digest, path
            preserved[path] = archived[path]
    sources = source_hashes()
    frozen = ROOT / 'artifacts/death-events-verified-binaries'
    for row in json.loads((frozen / 'manifest.json').read_text()).values():
        assert sha(ROOT / row['path']) == row['sha256']
    hashes = json.loads(subprocess.check_output([str(frozen / 'death_event_content_hashes')], cwd=ROOT))
    assert hashes['prior_turns'] == prior['content_hash'] and hashes['engine'] != prior['engine_source_hash']
    upgrade_path = ROOT / 'artifacts/death-events-upgrade-regression/verification.json'
    upgrade = json.loads(upgrade_path.read_text())
    assert upgrade['sources'] == sources and upgrade['content_hashes'] == hashes and upgrade['schema'] == 34
    assert len(upgrade['scenarios']) == 232 and upgrade['featured_match']['game_checkpoints'] == 1819
    assert upgrade['featured_match']['games'] == 3
    assert all(sha(ROOT / p) == h for p, h in upgrade['guarded'].items())
    assert all(c['exit_code'] == 0 and sha(ROOT / c['log']) == c['sha256'] for c in upgrade['commands'])
    assert sha(ROOT / upgrade['featured_match']['path']) == upgrade['featured_match']['sha256']
    local_path = ROOT / 'artifacts/death-events-local/verification.json'
    local = json.loads(local_path.read_text())
    assert local['sources'] == sources and local['hashes'] == hashes
    assert len(local['scenarios']) == 10 and local['frames'] == 268 and local['replacement_choice_perspectives'] == 8
    assert all(sha(ROOT / p) == h for p, h in local['guarded'].items())
    for row in local['scenarios']:
        assert sha(ROOT / row['recording']) == row['recording_sha256'] and sha(ROOT / row['input']) == row['input_sha256']
        assert (ROOT / row['recording']).read_bytes() == (ROOT / row['recording']).with_name('repeat.json').read_bytes()
        assert len(row['perspectives']) == 2 * row['checkpoints']
        assert all(sha(ROOT / v['path']) == v['sha256'] for v in row['perspectives'])
    commands_path = ROOT / 'artifacts/death-events-validation-commands.json'
    commands = json.loads(commands_path.read_text())
    assert len(commands) == 5 and all(c['exit_code'] == 0 and sha(ROOT / c['log']) == c['sha256'] for c in commands)
    rust = (ROOT / 'artifacts/death-events-workspace-tests-second.log').read_text()
    assert 'FAILED' not in rust
    rust_count = sum(map(int, re.findall(r'test result: ok\. (\d+) passed;', rust)))
    assert rust_count == 520, rust_count
    python = (ROOT / 'artifacts/death-events-python-tests-second.log').read_text()
    assert 'Ran 203 tests' in python and '\nOK\n' in python
    originals = verify_original()
    design_path = ROOT / 'artifacts/death-events-design/implementation.json'
    design = json.loads(design_path.read_text())
    assert all(sha(ROOT / p) == h for p, h in design['sources'].items())
    clean = {}
    for engine, pin in design['pins'].items():
        repo = ROOT / '.tmp/references' / engine
        assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=repo, text=True).strip() == pin
        assert not subprocess.check_output(['git', 'diff', '--name-only', 'HEAD'], cwd=repo)
        clean[engine] = {'revision': pin, 'tracked_sources_unchanged': True}
    matrix = json.loads((ROOT / 'data/card-matrix.json').read_text())
    assert len(matrix['cards']) == 1309 and sum(c['mechanic_review'] == 'reviewed' for c in matrix['cards']) == 65
    assert not matrix['whole_card_support_certified'] and len(matrix['referenced_metadata_only']) == 119

    old_native_path = ROOT / prior['combined_native_report']
    assert sha(old_native_path) == upgrade['native_baseline']['sha256']
    native = json.loads(old_native_path.read_text())
    mapping = {(r['family'], r['scenario']): r for r in upgrade['scenarios']}
    assert len(mapping) == len(native['scenarios']) == 232
    rows = []
    for row in native['scenarios']:
        upgraded = mapping[row['family'], row['scenario']]
        assert row['path'] == upgraded['previous'] and row['sha256'] == upgraded['previous_sha256']
        assert sha(ROOT / row['path']) == row['sha256'] and sha(ROOT / upgraded['path']) == upgraded['sha256']
        rows.append({**row, 'previous_native_basis': row['path'], 'previous_native_basis_sha256': row['sha256'],
                     'path': upgraded['path'], 'sha256': upgraded['sha256']})
    assert sum(all(r['matches'].values()) for r in rows) == 220
    combined_path = ROOT / 'artifacts/death-events-combined-native.json'
    save(combined_path, {'scope': '232 prior scenarios preserved exactly through the schema-34 full-trajectory audit; new Supplier cases are not native-qualified yet.',
                        'schema': 34, 'engine_source_hash': hashes['engine'], 'content_hash': hashes['turns'],
                        'prior_native_baseline': bound(old_native_path), 'preservation_audit': bound(upgrade_path),
                        'scenarios': rows, 'total': 232, 'exact_in_both': 220, 'explicit_discrepancy_scenarios': 12,
                        'full_goal_complete': False, 'whole_card_or_deck_certified': False})

    paths = set((ROOT / 'crates').rglob('*.rs')) | set((ROOT / 'crates').rglob('Cargo.toml'))
    paths.update((ROOT / 'tools').glob('*death_events*.py'))
    paths.update((ROOT / 'tools').glob('*supplier*.py'))
    paths.update((ROOT / 'fixtures/supplier').glob('*.json'))
    paths.update(ROOT / p for p in ('Cargo.toml', 'Cargo.lock', 'tools/test_revolt_upgrade.py', 'docs/STATUS.md',
                                   'data/card-matrix.json', 'data/card-mechanic-reviews.json', 'data/references/supplier-fixtures.json'))
    archive = ROOT / 'artifacts/checkpoint-archives/death-events-local'
    archive.mkdir(exist_ok=False)
    manifest = {}
    for path in sorted(paths):
        dest = archive / 'sources' / path.relative_to(ROOT)
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(path, dest)
        assert sha(path) == sha(dest)
        manifest[str(path.relative_to(ROOT))] = bound(dest)
    manifest_path = archive / 'manifest.json'
    save(manifest_path, manifest)
    evidence = paths | {prior_path, manifest_path, *before_paths}
    for pattern in ('death-events*', 'supplier-reference-original', 'supplier-red-tests.log'):
        for path in (ROOT / 'artifacts').glob(pattern):
            if path.is_file():
                evidence.add(path)
            else:
                evidence.update(p for p in path.rglob('*') if p.is_file())
    receipt = {'verified_at_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(), 'scope': __doc__.strip(),
               'rules_schema': 34, 'engine_source_hash': hashes['engine'], 'content_hash': hashes['turns'], 'runtime_sources': sources,
               'local_verification': bound(local_path), 'prior_trajectory_audit': bound(upgrade_path),
               'combined_native_report': str(combined_path.relative_to(ROOT)), 'combined_counts': {'total': 232, 'exact_in_both': 220, 'explicit_discrepancies': 12},
               'validation': {'rust_all_features_tests': rust_count, 'python_tests': 203, 'local_new_scenarios': 10,
                              'desktop_perspectives': 268, 'new_original_reference_tests': originals, 'strict_clippy': True, 'formatting': True, 'gui_build': True},
               'baseline': bound(prior_path), 'baseline_preservation': {'changed_originals_preserved': preserved},
               'native_source_integrity': clean, 'checkpoint_archive': bound(manifest_path),
               'evidence': {str(p.relative_to(ROOT)): sha(p) for p in sorted(evidence)},
               'new_death_events_native_comparison_complete': False, 'manual_gui_acceptance': False,
               'full_goal_complete': False, 'whole_card_or_deck_certified': False,
               'next': ['Run shared Supplier scenarios through both real native engines.',
                        'Add native token/death-watcher and simultaneous departing replacement-source scenarios.',
                        'Dauthi void counters/exile permission, upstream interaction translations and full M1–M7 acceptance.']}
    save(ROOT / 'artifacts/death-events-local-evidence.json', receipt)
    assert all(sha(ROOT / p) == h for p, h in receipt['evidence'].items())
    print(f"Sealed {len(receipt['evidence'])} files; {rust_count} Rust tests; 232 prior trajectories plus ten local Supplier scenarios")


if __name__ == '__main__':
    main()
