"""Seal control/death comparisons, preserving the Forge replacement-actor difference."""
import datetime
import json
import shutil
import subprocess
from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes
from compare_supplier_control import verify_native, differences
from supplier_control_projection import projection, check_diagnostics


def save(path, value):
    with path.open('x') as f:
        json.dump(value, f, indent=2)
        f.write('\n')


def bound(path):
    return {'path': str(path.relative_to(ROOT)), 'sha256': sha(path)}


def main():
    prior_path = ROOT / 'artifacts/death-boundaries-evidence.json'
    prior = json.loads(prior_path.read_text())
    assert source_hashes() == prior['runtime_sources']
    before_path = ROOT / 'artifacts/checkpoint-archives/before-supplier-control-native/manifest.json'
    before = json.loads(before_path.read_text())
    preserved = {}
    for path, digest in prior['evidence'].items():
        if sha(ROOT / path) != digest:
            assert path in before and before[path]['sha256'] == digest
            assert sha(ROOT / before[path]['path']) == digest
            preserved[path] = before[path]
    assert set(preserved) == {'docs/STATUS.md'}
    comparison_path = ROOT / 'artifacts/supplier-control-comparison/second/comparison.json'
    comparison = json.loads(comparison_path.read_text())
    assert comparison['engine_source_hash'] == prior['engine_source_hash']
    assert comparison['content_hash'] == prior['content_hash']
    assert comparison['exact_in_both'] == 2 and comparison['projection_exact_in_both'] == 5
    assert len(comparison['cases']) == 5
    assert all(sha(ROOT / p) == h for p, h in comparison['sources'].items())
    families = ('supplier-control', 'supplier-control-overlap')
    native = {}
    frames = 0
    for family in families:
        binding = comparison['local_baselines'][family]
        assert sha(ROOT / binding['path']) == binding['sha256']
        audit = json.loads((ROOT / binding['path']).read_text())
        assert audit['sources'] == prior['runtime_sources']
        assert audit['hashes']['engine'] == prior['engine_source_hash']
        assert audit['hashes']['turns'] == prior['content_hash']
        assert all(sha(ROOT / p) == h for p, h in audit['guarded'].items())
        frames += audit['frames']
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures' / family).glob('*.json')}
        assert {r['scenario'] + '.json' for r in audit['scenarios']} == set(inputs)
        for row in audit['scenarios']:
            assert sha(ROOT / row['input']) == row['input_sha256']
            record = ROOT / row['recording']
            assert sha(record) == row['recording_sha256']
            assert record.read_bytes() == (record.parent / 'repeat.json').read_bytes()
            assert len(row['perspectives']) == row['checkpoints'] * 2
            assert all(sha(ROOT / p['path']) == p['sha256'] for p in row['perspectives'])
        native[family] = {engine: verify_native(engine, 'first', inputs, family=family) for engine in ('xmage', 'forge')}
        for engine, (base, receipt, digest) in native[family].items():
            assert comparison['native_receipts'][family][engine] == {'path': str((base / 'receipt.json').relative_to(ROOT)), 'sha256': digest}
            repo = ROOT / '.tmp/references' / engine
            assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=repo, text=True).strip() == receipt['revision']
            assert not subprocess.check_output(['git', 'diff', '--name-only', 'HEAD'], cwd=repo)
    assert frames == 152
    divergent = {'supplierNewControllerLeylineController', 'supplierNewControllerRip', 'supplierNewControllerOverlap'}
    for row in comparison['cases']:
        record = json.loads((ROOT / row['rust_recording']).read_text())
        assert sha(ROOT / row['rust_recording']) == row['rust_recording_sha256']
        expected = projection(record)
        assert sha(ROOT / row['projection']) == row['projection_sha256']
        assert json.loads((ROOT / row['projection']).read_text()) == expected
        for engine in ('xmage', 'forge'):
            path = ROOT / row['native'][engine]['path']
            assert sha(path) == row['native'][engine]['sha256']
            result = json.loads(path.read_text())
            assert result['projection'] == expected and row['projection_matches'][engine]
            diagnostic = check_diagnostics(record, result['native_diagnostics'], engine)
            assert row['native_diagnostics'][engine] == diagnostic
            wanted = [{'path': '$.native_diagnostics.replacement_calls[1].actor', 'rust': 'One', 'native': 'Two'}] if engine == 'forge' and row['scenario'] in divergent else []
            assert row['differences'][engine] == diagnostic['differences'] == wanted
            assert row['matches'][engine] == (not wanted)
    commands_path = ROOT / 'artifacts/supplier-control-native-validation/commands.json'
    commands = json.loads(commands_path.read_text())
    assert len(commands) == 4 and all(c['exit_code'] == 0 for c in commands)
    rust = (ROOT / commands[0]['log']).read_text()
    assert all(f'test result: ok. {n} passed; 0 failed;' in rust for n in (3, 7, 2, 1))
    python = (ROOT / commands[3]['log']).read_text()
    assert 'Ran 214 tests' in python and '\nOK\n' in python
    matrix = json.loads((ROOT / 'data/card-matrix.json').read_text())
    assert len(matrix['cards']) == 1309 and sum(c['mechanic_review'] == 'reviewed' for c in matrix['cards']) == 65
    assert not matrix['whole_card_support_certified']

    previous_path = ROOT / prior['combined_native_report']
    previous = json.loads(previous_path.read_text())
    assert previous['total'] == 242 and previous['exact_in_both'] == 230
    combined = list(previous['scenarios'])
    assert all(sha(ROOT / row['path']) == row['sha256'] for row in combined)
    for row in comparison['cases']:
        combined.append({'family': row['family'], 'scenario': row['scenario'], 'path': row['rust_recording'],
                         'sha256': row['rust_recording_sha256'], 'equal': True, 'matches': row['matches'],
                         'projection_matches': row['projection_matches'], 'differences': row['differences']})
    assert len(combined) == 247 and sum(all(r['matches'].values()) for r in combined) == 232
    combined_path = ROOT / 'artifacts/supplier-control-combined-native.json'
    save(combined_path, {'scope': '242 prior scenarios preserved plus five real control/death scenarios. Three Forge replacement actor differences retained despite equal state projections.',
                        'schema': 34, 'engine_source_hash': prior['engine_source_hash'], 'content_hash': prior['content_hash'],
                        'prior_native_baseline': bound(previous_path), 'new_comparison': bound(comparison_path),
                        'scenarios': combined, 'total': 247, 'exact_in_both': 232, 'explicit_discrepancy_scenarios': 15,
                        'full_goal_complete': False, 'whole_card_or_deck_certified': False})

    paths = set((ROOT / 'tools').glob('*supplier_control*.py'))
    paths.update((ROOT / 'tools/adapters').glob('*/MagicAiSupplierControl*AdapterTest.java'))
    for family in families:
        paths.update((ROOT / 'fixtures' / family).glob('*.json'))
    paths.update(ROOT / p for p in ('docs/STATUS.md', 'data/references/supplier-control-fixtures.json',
                                   'crates/mtg-runner/tests/common/supplier_control_overlap.rs',
                                   'crates/mtg-runner/tests/supplier_control_overlap.rs',
                                   'crates/mtg-runner/examples/supplier_control_overlap_fixture.rs'))
    archive = ROOT / 'artifacts/checkpoint-archives/supplier-control-native'
    archive.mkdir(exist_ok=False)
    manifest = {}
    for path in sorted(paths):
        dest = archive / path.relative_to(ROOT)
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(path, dest)
        assert sha(path) == sha(dest)
        manifest[str(path.relative_to(ROOT))] = bound(dest)
    save(archive / 'manifest.json', manifest)
    for folder in ('supplier-control-native', 'supplier-control-overlap-native', 'supplier-control-comparison',
                   'supplier-control-overlap-views', 'supplier-control-diagnosis', 'supplier-control-native-validation'):
        paths.update(p for p in (ROOT / 'artifacts' / folder).rglob('*') if p.is_file())
    paths.update((archive / 'manifest.json', before_path, combined_path))
    save(ROOT / 'artifacts/supplier-control-native-evidence.json', {
        'verified_at_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(), 'scope': __doc__.strip(),
        'rules_schema': 34, 'engine_source_hash': prior['engine_source_hash'], 'content_hash': prior['content_hash'],
        'runtime_sources': prior['runtime_sources'], 'runtime_unchanged_from': bound(prior_path),
        'baseline_preservation': {'entries': len(prior['evidence']), 'archived_changed_metadata': preserved},
        'comparison': bound(comparison_path), 'combined_native_report': str(combined_path.relative_to(ROOT)),
        'combined_counts': {'total': 247, 'exact_in_both': 232, 'explicit_discrepancy_scenarios': 15},
        'validation': {'rust_tests': 13, 'new_rust_tests': 1, 'python_tests': 214, 'strict_clippy': True,
                       'workspace_format': True, 'native_scenarios_each_engine': 5, 'ordinary_desktop_views': 152},
        'checkpoint_archive': bound(archive / 'manifest.json'),
        'evidence': {str(p.relative_to(ROOT)): sha(p) for p in sorted(paths)},
        'full_goal_complete': False, 'whole_card_or_deck_certified': False,
        'next': ['Implement Pashalik Mons filtered death triggers and complete mana-plus-Goblin-sacrifice activation.',
                 'Shared token/death and simultaneous departing replacement-source coverage, Dauthi permissions, remaining upstream interactions and all M1–M7 gates.'],
    })
    print(f'Sealed {len(paths)} evidence files; 247 native scenarios, 232 exact, 15 explicit discrepancies')


if __name__ == '__main__':
    main()
