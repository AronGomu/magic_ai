"""Seal fourteen shared Pashalik scenarios without whole-card or full-plan qualification."""
import datetime
import json
import shutil
import subprocess
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes
from compare_pashalik import verify_native
from pashalik_projection import projection, check_diagnostics


def save(path, value):
    with path.open('x') as f:
        json.dump(value, f, indent=2)
        f.write('\n')


def bound(path):
    return {'path': str(path.relative_to(ROOT)), 'sha256': sha(path)}


def main():
    prior_path = ROOT / 'artifacts/pashalik-local-evidence.json'
    prior = json.loads(prior_path.read_text())
    sources = source_hashes()
    assert sources == prior['runtime_sources']
    before_path = ROOT / 'artifacts/checkpoint-archives/before-pashalik-native/manifest.json'
    archived = json.loads(before_path.read_text())
    preserved = {}
    for path, digest in prior['evidence'].items():
        if sha(ROOT / path) != digest:
            assert path in archived and archived[path]['sha256'] == digest
            assert sha(ROOT / archived[path]['path']) == digest
            preserved[path] = archived[path]
    local_path = ROOT / 'artifacts/pashalik-views/verification.json'
    local = json.loads(local_path.read_text())
    assert local['sources'] == sources and local['hashes']['engine'] == prior['engine_source_hash']
    assert local['hashes']['turns'] == prior['content_hash'] and local['frames'] == 302
    assert all(sha(ROOT / p) == h for p, h in local['guarded'].items())
    inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/pashalik').glob('*.json')}
    assert len(inputs) == len(local['scenarios']) == 14
    assert {r['scenario'] + '.json' for r in local['scenarios']} == set(inputs)
    for row in local['scenarios']:
        assert sha(ROOT / row['input']) == row['input_sha256'] == inputs[row['scenario'] + '.json']
        assert sha(ROOT / row['recording']) == row['recording_sha256']
        assert all(sha(ROOT / p['path']) == p['sha256'] for p in row['perspectives'])

    comparison_path = ROOT / 'artifacts/pashalik-comparison/first/comparison.json'
    comparison = json.loads(comparison_path.read_text())
    assert comparison['exact_in_both'] == len(comparison['cases']) == 14
    assert {r['scenario'] + '.json' for r in comparison['cases']} == set(inputs)
    assert comparison['local_baseline'] == str(local_path.relative_to(ROOT)) and comparison['local_baseline_sha256'] == sha(local_path)
    assert comparison['engine_source_hash'] == prior['engine_source_hash'] and comparison['content_hash'] == prior['content_hash']
    assert all(sha(ROOT / p) == h for p, h in comparison['sources'].items())
    native = {engine: verify_native(engine, attempt, inputs) for engine, attempt in (('xmage', 'second'), ('forge', 'third'))}
    clean = {}
    for engine, (base, receipt, digest) in native.items():
        assert comparison['native_receipts'][engine] == {'path': str((base / 'receipt.json').relative_to(ROOT)), 'sha256': digest}
        repo = ROOT / '.tmp/references' / engine
        assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=repo, text=True).strip() == receipt['revision']
        assert not subprocess.check_output(['git', 'diff', '--name-only', 'HEAD'], cwd=repo)
        clean[engine] = {'revision': receipt['revision'], 'tracked_sources_unchanged': True}
    for row in comparison['cases']:
        assert all(row['matches'].values()) and not any(row['differences'].values())
        assert sha(ROOT / row['rust_recording']) == row['rust_recording_sha256']
        record = json.loads((ROOT / row['rust_recording']).read_text())
        assert record['schema'] == 35 and record['engine_source_hash'] == prior['engine_source_hash'] and record['content_hash'] == prior['content_hash']
        expected = projection(record)
        assert sha(ROOT / row['projection']) == row['projection_sha256'] and json.loads((ROOT / row['projection']).read_text()) == expected
        for engine in native:
            result_path = ROOT / row['native'][engine]['path']
            assert sha(result_path) == row['native'][engine]['sha256']
            result = json.loads(result_path.read_text())
            assert result['projection'] == expected
            check_diagnostics(record, result['native_diagnostics'], engine)
    commands_path = ROOT / 'artifacts/pashalik-native-validation/commands.json'
    commands = json.loads(commands_path.read_text())
    assert len(commands) == 1 and all(c['exit_code'] == 0 and sha(ROOT / c['log']) == c['sha256'] for c in commands)
    python = (ROOT / 'artifacts/pashalik-native-validation/python-tests.log').read_text()
    assert 'Ran 222 tests' in python and '\nOK\n' in python
    design = json.loads((ROOT / 'artifacts/pashalik-native-design/adapter-notes.json').read_text())
    assert all(sha(ROOT / p) == h for p, h in design['sources'].items())
    assert not design['engine_sources_modified']
    matrix = json.loads((ROOT / 'data/card-matrix.json').read_text())
    assert len(matrix['cards']) == 1309 and sum(c['mechanic_review'] == 'reviewed' for c in matrix['cards']) == 66
    assert len(matrix['referenced_metadata_only']) == 119 and not matrix['whole_card_support_certified']

    previous_path = ROOT / prior['combined_native_report']
    previous = json.loads(previous_path.read_text())
    assert previous['engine_source_hash'] == prior['engine_source_hash'] and previous['content_hash'] == prior['content_hash']
    combined = list(previous['scenarios'])
    assert len(combined) == 247 and sum(all(r['matches'].values()) for r in combined) == 232
    for row in combined:
        assert sha(ROOT / row['path']) == row['sha256']
    for row in comparison['cases']:
        combined.append({'family': 'pashalik', 'scenario': row['scenario'], 'path': row['rust_recording'],
                         'sha256': row['rust_recording_sha256'], 'equal': True, 'matches': row['matches'], 'differences': row['differences']})
    assert len(combined) == 261 and sum(all(r['matches'].values()) for r in combined) == 246
    combined_path = ROOT / 'artifacts/pashalik-shared-combined-native.json'
    save(combined_path, {'scope': '247 prior complete trajectories retained, plus fourteen exact shared Pashalik scenarios',
                        'schema': 35, 'engine_source_hash': prior['engine_source_hash'], 'content_hash': prior['content_hash'],
                        'prior_native_baseline': bound(previous_path), 'new_comparison': bound(comparison_path),
                        'scenarios': combined, 'total': 261, 'exact_in_both': 246, 'explicit_discrepancy_scenarios': 15,
                        'full_goal_complete': False, 'whole_card_or_deck_certified': False})

    paths = set((ROOT / 'tools').glob('*pashalik*.py'))
    paths.update((ROOT / 'tools/adapters').glob('*/MagicAiPashalikAdapterTest.java'))
    paths.update((ROOT / 'fixtures/pashalik').glob('*.json'))
    paths.update(ROOT / p for p in ('tools/compare_damage_scenarios.py', 'docs/STATUS.md', 'data/card-matrix.json', 'data/card-mechanic-reviews.json',
                                   'data/references/pashalik-fixtures.json', 'crates/mtg-runner/tests/common/pashalik.rs',
                                   'crates/mtg-runner/tests/pashalik.rs', 'crates/mtg-runner/examples/pashalik_fixtures.rs'))
    archive = ROOT / 'artifacts/checkpoint-archives/pashalik-native'
    archive.mkdir(exist_ok=False)
    manifest = {}
    for path in sorted(paths):
        dest = archive / path.relative_to(ROOT)
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(path, dest)
        assert sha(path) == sha(dest)
        manifest[str(path.relative_to(ROOT))] = bound(dest)
    manifest_path = archive / 'manifest.json'
    save(manifest_path, manifest)
    evidence = paths | {prior_path, before_path, manifest_path, local_path}
    for path in (ROOT / 'artifacts').glob('pashalik-*'):
        if path.is_file():
            evidence.add(path)
        else:
            evidence.update(p for p in path.rglob('*') if p.is_file())
    receipt = {'verified_at_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(), 'scope': __doc__.strip(),
               'rules_schema': 35, 'engine_source_hash': prior['engine_source_hash'], 'content_hash': prior['content_hash'],
               'runtime_sources': sources, 'runtime_unchanged_from': bound(prior_path), 'local_verification': bound(local_path),
               'comparison': bound(comparison_path), 'combined_native_report': str(combined_path.relative_to(ROOT)),
               'combined_counts': {'total': 261, 'exact_in_both': 246, 'explicit_discrepancies': 15},
               'validation': {'prior_workspace_all_features_tests': 531, 'python_tests': 222,
                              'native_tests': {'xmage': 14, 'forge': 14}, 'sacrifice_and_replacement_callbacks_verified': True,
                              'retained_desktop_perspectives': 302, 'prior_strict_clippy_format_and_gui_build_retained': True},
               'native_source_integrity': clean, 'baseline_preservation': {'entries_verified': len(prior['evidence']), 'changed_originals_preserved': preserved},
               'checkpoint_archive': bound(manifest_path), 'evidence': {str(p.relative_to(ROOT)): sha(p) for p in sorted(evidence)},
               'full_goal_complete': False, 'whole_card_or_deck_certified': False,
               'next': ['Simultaneous departing death-watchers and replacement-source coverage.',
                        'Dauthi void counters and exile-play permission.',
                        'Remaining upstream mill-watcher/other interaction translations and full M1–M7 acceptance.']}
    save(ROOT / 'artifacts/pashalik-native-evidence.json', receipt)
    assert all(sha(ROOT / p) == h for p, h in receipt['evidence'].items())
    print(f"Sealed {len(receipt['evidence'])} evidence files: 261 scenarios, 246 exact, 15 retained discrepancies")


if __name__ == '__main__':
    main()
