"""Seal local Pashalik evidence and preserve prior native results across schema 35."""
import datetime
import json
import re
import shutil
import subprocess

from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes
from verify_pashalik_upgrade import compare_match, compare_record, match_source_hash


def save(path, value):
    with path.open('x') as out:
        json.dump(value, out, indent=2)
        out.write('\n')


def bound(path):
    return {'path': str(path.relative_to(ROOT)), 'sha256': sha(path)}


def read(path):
    return json.loads(path.read_text())


def main():
    prior_path = ROOT / 'artifacts/supplier-control-native-evidence.json'
    prior = read(prior_path)
    before_path = ROOT / 'artifacts/checkpoint-archives/before-pashalik/manifest.json'
    archived = read(before_path)
    for row in archived.values():
        assert sha(ROOT / row['path']) == row['sha256']
    preserved = {}
    for path, digest in {**prior['evidence'], **prior['runtime_sources']}.items():
        if sha(ROOT / path) != digest:
            assert path in archived and archived[path]['sha256'] == digest, path
            preserved[path] = archived[path]
    sources = source_hashes()
    frozen = ROOT / 'artifacts/pashalik-verified-binaries'
    for row in read(frozen / 'manifest.json').values():
        assert sha(ROOT / row['path']) == row['sha256']
    hashes = json.loads(subprocess.check_output([str(frozen / 'pashalik_content_hashes')], cwd=ROOT))
    assert hashes['prior_turns'] == prior['content_hash']
    assert hashes['engine'] != prior['engine_source_hash']

    upgrade_path = ROOT / 'artifacts/pashalik-upgrade-regression/verification.json'
    upgrade = read(upgrade_path)
    assert upgrade['sources'] == sources and upgrade['content_hashes'] == hashes and upgrade['schema'] == 35
    assert len(upgrade['scenarios']) == 247 and len(upgrade['commands']) == 496
    assert all(sha(ROOT / p) == h for p, h in upgrade['guarded'].items())
    assert all(c['exit_code'] == 0 and sha(ROOT / c['log']) == c['sha256'] for c in upgrade['commands'])
    old_native_path = ROOT / prior['combined_native_report']
    assert bound(old_native_path) == upgrade['native_baseline']
    native = read(old_native_path)
    mapping = {(r['family'], r['scenario']): r for r in upgrade['scenarios']}
    assert len(mapping) == len(native['scenarios']) == 247
    rows = []
    for row in native['scenarios']:
        upgraded = mapping[row['family'], row['scenario']]
        assert row['path'] == upgraded['previous'] and row['sha256'] == upgraded['previous_sha256']
        assert sha(ROOT / row['path']) == row['sha256']
        assert sha(ROOT / upgraded['path']) == upgraded['sha256']
        old, new = read(ROOT / row['path']), read(ROOT / upgraded['path'])
        compare_record(old, new, hashes)
        assert len(new['checkpoints']) == upgraded['checkpoints']
        rows.append({**row, 'previous_native_basis': row['path'], 'previous_native_basis_sha256': row['sha256'],
                     'path': upgraded['path'], 'sha256': upgraded['sha256']})
    assert sum(all(r['matches'].values()) for r in rows) == 232
    old_match = read(ROOT / 'artifacts/death-events-upgrade-regression/verification.json')['featured_match']
    new_match = upgrade['featured_match']
    for row in (old_match, new_match):
        assert sha(ROOT / row['path']) == row['sha256']
    assert upgrade['match_source_hash'] == match_source_hash()
    assert compare_match(read(ROOT / old_match['path']), read(ROOT / new_match['path']),
                         hashes, upgrade['match_source_hash']) == (3, 1819)
    assert new_match['games'] == 3 and new_match['game_checkpoints'] == 1819

    local_path = ROOT / 'artifacts/pashalik-views/verification.json'
    local = read(local_path)
    assert local['sources'] == sources and local['hashes'] == hashes
    assert len(local['scenarios']) == 14 and local['frames'] == 302
    assert local['sacrifice_activation_perspectives'] == 20 and local['trigger_target_perspectives'] == 16
    assert local['replacement_choice_perspectives'] == 2 and local['named_card_perspectives'] == 2
    assert all(sha(ROOT / p) == h for p, h in local['guarded'].items())
    for row in local['scenarios']:
        assert sha(ROOT / row['recording']) == row['recording_sha256']
        assert sha(ROOT / row['input']) == row['input_sha256']
        record = ROOT / row['recording']
        assert record.read_bytes() == (record.parent / 'repeat.json').read_bytes()
        assert len(row['perspectives']) == 2 * row['checkpoints']
        assert all(sha(ROOT / v['path']) == v['sha256'] for v in row['perspectives'])

    validation = ROOT / 'artifacts/pashalik-local'
    commands = read(validation / 'validation-commands.json')
    assert len(commands) == 4 and all(c['exit_code'] == 0 for c in commands)
    rust = (ROOT / commands[0]['log']).read_text()
    assert 'FAILED' not in rust
    rust_count = sum(map(int, re.findall(r'test result: ok\. (\d+) passed;', rust)))
    assert rust_count == 531, rust_count
    python_receipt = read(validation / 'python-command.json')
    assert python_receipt['exit_code'] == 0
    assert sha(ROOT / python_receipt['log']) == python_receipt['sha256']
    python = (ROOT / python_receipt['log']).read_text()
    assert 'Ran 217 tests' in python and '\nOK\n' in python
    design_path = ROOT / 'artifacts/pashalik-design/implementation.json'
    design = read(design_path)
    assert all(sha(ROOT / p) == h for p, h in design['sources'].items())
    assert sha(ROOT / design['reference_inspection']['path']) == design['reference_inspection']['sha256']
    clean = {}
    for engine, pin in design['pins'].items():
        repo = ROOT / '.tmp/references' / engine
        assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=repo, text=True).strip() == pin
        assert not subprocess.check_output(['git', 'diff', '--name-only', 'HEAD'], cwd=repo)
        clean[engine] = {'revision': pin, 'tracked_sources_unchanged': True}
    matrix = read(ROOT / 'data/card-matrix.json')
    assert len(matrix['cards']) == 1309 and sum(c['mechanic_review'] == 'reviewed' for c in matrix['cards']) == 66
    assert not matrix['whole_card_support_certified'] and len(matrix['referenced_metadata_only']) == 119

    combined_path = ROOT / 'artifacts/pashalik-combined-native.json'
    save(combined_path, {
        'scope': '247 prior native scenarios preserved by exact schema-35 trajectory comparison; 14 new local Pashalik scenarios have no native comparison yet.',
        'schema': 35, 'engine_source_hash': hashes['engine'], 'content_hash': hashes['turns'],
        'prior_native_baseline': bound(old_native_path), 'preservation_audit': bound(upgrade_path),
        'scenarios': rows, 'total': 247, 'exact_in_both': 232, 'explicit_discrepancy_scenarios': 15,
        'full_goal_complete': False, 'whole_card_or_deck_certified': False})

    paths = set((ROOT / 'crates').rglob('*.rs')) | set((ROOT / 'crates').rglob('Cargo.toml'))
    paths.update((ROOT / 'tools').glob('*pashalik*.py'))
    paths.update((ROOT / 'fixtures/pashalik').glob('*.json'))
    paths.update(ROOT / p for p in ('Cargo.toml', 'Cargo.lock', 'tools/test_revolt_upgrade.py', 'docs/STATUS.md',
                                   'data/card-matrix.json', 'data/card-mechanic-reviews.json'))
    archive = ROOT / 'artifacts/checkpoint-archives/pashalik-local'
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
    evidence = paths | {prior_path, manifest_path, before_path, combined_path}
    for path in (ROOT / 'artifacts').glob('pashalik-*'):
        if path.is_file():
            evidence.add(path)
        else:
            evidence.update(p for p in path.rglob('*') if p.is_file())
    receipt = {
        'verified_at_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(), 'scope': __doc__.strip(),
        'rules_schema': 35, 'engine_source_hash': hashes['engine'], 'content_hash': hashes['turns'], 'runtime_sources': sources,
        'local_verification': bound(local_path), 'prior_trajectory_audit': bound(upgrade_path),
        'combined_native_report': str(combined_path.relative_to(ROOT)),
        'combined_counts': {'total': 247, 'exact_in_both': 232, 'explicit_discrepancy_scenarios': 15},
        'validation': {'rust_all_features_tests': rust_count, 'python_tests': 217, 'local_new_scenarios': 14,
                       'desktop_perspectives': 302, 'strict_clippy': True, 'formatting': True, 'gui_build': True},
        'baseline': bound(prior_path), 'baseline_preservation': {'changed_originals_preserved': preserved},
        'native_source_integrity': clean, 'checkpoint_archive': bound(manifest_path),
        'evidence': {str(p.relative_to(ROOT)): sha(p) for p in sorted(evidence)},
        'new_pashalik_native_comparison_complete': False, 'manual_gui_acceptance': False,
        'full_goal_complete': False, 'whole_card_or_deck_certified': False,
        'next': ['Run the 14 Pashalik scenarios in both pinned native engines.',
                 'Add simultaneous departing death-watchers and replacement-source comparisons.',
                 'Dauthi permissions, upstream interaction translations and full M1–M7 acceptance.']}
    save(ROOT / 'artifacts/pashalik-local-evidence.json', receipt)
    assert all(sha(ROOT / p) == h for p, h in receipt['evidence'].items())
    assert source_hashes() == sources
    print(f"Sealed {len(receipt['evidence'])} files; {rust_count} Rust / 217 Python tests; 247 prior trajectories / 14 new local scenarios")


if __name__ == '__main__':
    main()
