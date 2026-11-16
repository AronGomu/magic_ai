"""Seal eight shared Leyline opening scenarios, preserving all prior evidence."""
import datetime
import json
import shutil
import subprocess
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes
from compare_leyline_opening import verify_native
from leyline_opening_projection import projection, native_projection, check_diagnostics
from run_leyline_opening_references import verify as verify_original


def save(path, value):
    with path.open('x') as f:
        json.dump(value, f, indent=2)
        f.write('\n')


def bound(path):
    return {'path': str(path.relative_to(ROOT)), 'sha256': sha(path)}


def main():
    prior_path = ROOT / 'artifacts/graveyard-replacement-native-evidence.json'
    prior = json.loads(prior_path.read_text())
    sources = source_hashes()
    assert sources == prior['runtime_sources']
    before = ROOT / 'artifacts/checkpoint-archives/before-leyline-opening/manifest.json'
    archived = json.loads(before.read_text())
    preserved = {}
    for p, h in prior['evidence'].items():
        if sha(ROOT / p) == h:
            continue
        assert p in archived and archived[p]['sha256'] == h and sha(ROOT / archived[p]['path']) == h, p
        preserved[p] = archived[p]
    frozen = ROOT / 'artifacts/graveyard-replacement-verified-binaries'
    for row in json.loads((frozen / 'manifest.json').read_text()).values():
        assert sha(ROOT / row['path']) == row['sha256']
    hashes = json.loads(subprocess.check_output([str(frozen / 'graveyard_replacement_content_hashes')], cwd=ROOT))
    assert hashes['engine'] == prior['engine_source_hash'] and hashes['turns'] == prior['content_hash']
    local_path = ROOT / 'artifacts/leyline-opening-shared-local/verification.json'
    local = json.loads(local_path.read_text())
    assert local['sources'] == sources and local['hashes'] == hashes and local['frames'] == 94
    assert local['prompt_perspectives'] == dict(Mulligan=38, Bottom=6, BeginOnBattlefield=34)
    assert all(sha(ROOT / p) == h for p, h in local['guarded'].items())
    inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/leyline-opening').glob('*.json')}
    assert len(inputs) == len(local['scenarios']) == 8
    assert {r['scenario'] + '.json' for r in local['scenarios']} == set(inputs)
    for row in local['scenarios']:
        assert sha(ROOT / row['recording']) == row['recording_sha256']
        assert sha(ROOT / row['input']) == row['input_sha256'] == inputs[row['scenario'] + '.json']
        assert len(row['perspectives']) == 2 * row['checkpoints']
        assert {(v['checkpoint'], v['player']) for v in row['perspectives']} == {(i, p) for i in range(row['checkpoints']) for p in ('one', 'two')}
        for view in row['perspectives']:
            assert sha(ROOT / view['path']) == view['sha256']
    comparison_path = ROOT / 'artifacts/leyline-opening-comparison/first/comparison.json'
    comparison = json.loads(comparison_path.read_text())
    assert comparison['exact_in_both'] == len(comparison['cases']) == 8
    assert {r['scenario'] + '.json' for r in comparison['cases']} == set(inputs)
    assert comparison['local_baseline'] == str(local_path.relative_to(ROOT)) and comparison['local_baseline_sha256'] == sha(local_path)
    assert comparison['engine_source_hash'] == hashes['engine'] and comparison['content_hash'] == hashes['turns']
    assert all(sha(ROOT / p) == h for p, h in comparison['sources'].items())
    natives = {e: verify_native(e, a, inputs) for e, a in [('xmage', 'second'), ('forge', 'first')]}
    clean = {}
    for engine, (base, receipt, receipt_hash) in natives.items():
        assert comparison['native_receipts'][engine] == {'path': str((base / 'receipt.json').relative_to(ROOT)), 'sha256': receipt_hash}
        repo = ROOT / '.tmp/references' / engine
        revision = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=repo, text=True).strip()
        assert revision == receipt['revision']
        assert not subprocess.check_output(['git', 'diff', '--name-only', 'HEAD'], cwd=repo)
        clean[engine] = {'revision': revision, 'tracked_sources_unchanged': True}
    for row in comparison['cases']:
        assert all(row['matches'].values()) and not any(row['differences'].values())
        assert sha(ROOT / row['rust_recording']) == row['rust_recording_sha256']
        record = json.loads((ROOT / row['rust_recording']).read_text())
        expected = projection(record)
        assert sha(ROOT / row['projection']) == row['projection_sha256']
        assert json.loads((ROOT / row['projection']).read_text()) == expected
        for engine in natives:
            path = ROOT / row['native'][engine]['path']
            assert sha(path) == row['native'][engine]['sha256']
            native = json.loads(path.read_text())
            assert native_projection(native) == expected
            check_diagnostics(record, native['native_diagnostics'], engine)
    commands_path = ROOT / 'artifacts/leyline-opening-validation-commands.json'
    commands = json.loads(commands_path.read_text())
    assert len(commands) == 4 and all(c['exit_code'] == 0 and sha(ROOT / c['log']) == c['sha256'] for c in commands)
    assert 'test result: ok. 1 passed; 0 failed' in (ROOT / 'artifacts/leyline-opening-shared-tests.log').read_text()
    py = (ROOT / 'artifacts/leyline-opening-python-tests.log').read_text()
    assert 'Ran 198 tests' in py and '\nOK\n' in py
    original = verify_original()
    matrix = json.loads((ROOT / 'data/card-matrix.json').read_text())
    assert len(matrix['cards']) == 1309 and sum(r['mechanic_review'] == 'reviewed' for r in matrix['cards']) == 64
    assert len(matrix['referenced_metadata_only']) == 119 and not matrix['whole_card_support_certified']

    previous_path = ROOT / 'artifacts/graveyard-replacement-combined-native.json'
    previous = json.loads(previous_path.read_text())
    assert previous['engine_source_hash'] == hashes['engine'] and previous['content_hash'] == hashes['turns']
    combined = list(previous['scenarios'])
    assert len(combined) == 224 and sum(all(r['matches'].values()) for r in combined) == 212
    for row in combined:
        assert sha(ROOT / row['path']) == row['sha256']
    for row in comparison['cases']:
        combined.append({'family': 'leyline-opening', 'scenario': row['scenario'], 'path': row['rust_recording'],
                         'sha256': row['rust_recording_sha256'], 'equal': True, 'matches': row['matches'], 'differences': row['differences']})
    assert len(combined) == 232 and sum(all(r['matches'].values()) for r in combined) == 220
    combined_path = ROOT / 'artifacts/leyline-opening-combined-native.json'
    save(combined_path, {'scope': '224 unchanged prior scenarios plus eight composition-invariant Leyline opening scenarios',
                        'schema': 33, 'engine_source_hash': hashes['engine'], 'content_hash': hashes['turns'],
                        'prior_native_baseline': bound(previous_path), 'new_comparison': bound(comparison_path),
                        'scenarios': combined, 'total': 232, 'exact_in_both': 220, 'explicit_discrepancy_scenarios': 12,
                        'full_goal_complete': False, 'whole_card_or_deck_certified': False})

    paths = set((ROOT / 'tools').glob('*leyline_opening*.py'))
    paths.update((ROOT / 'tools/adapters').glob('*/MagicAiLeylineOpeningAdapterTest.java'))
    paths.update((ROOT / 'fixtures/leyline-opening').glob('*.json'))
    paths.update(ROOT / p for p in ('docs/STATUS.md', 'data/card-matrix.json', 'data/card-mechanic-reviews.json',
                                   'data/references/leyline-opening-fixtures.json', 'crates/mtg-runner/tests/common/leyline_opening.rs',
                                   'crates/mtg-runner/tests/leyline_opening.rs', 'crates/mtg-runner/examples/leyline_opening_fixtures.rs'))
    archive = ROOT / 'artifacts/checkpoint-archives/leyline-opening'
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
    evidence = paths | {prior_path, before, manifest_path}
    for path in (ROOT / 'artifacts').glob('leyline-opening*'):
        if path.is_file():
            evidence.add(path)
        else:
            evidence.update(p for p in path.rglob('*') if p.is_file())
    receipt = {'verified_at_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(), 'scope': __doc__.strip(),
               'rules_schema': 33, 'engine_source_hash': hashes['engine'], 'content_hash': hashes['turns'],
               'runtime_sources': sources, 'runtime_unchanged_from': bound(prior_path), 'local_verification': bound(local_path),
               'comparison': bound(comparison_path), 'combined_native_report': str(combined_path.relative_to(ROOT)),
               'combined_counts': {'total': 232, 'exact_in_both': 220, 'explicit_discrepancies': 12},
               'validation': {'prior_workspace_all_features_tests': 506, 'prior_shared_fixture_tests': 1,
                              'new_shared_fixture_tests': 1, 'python_tests': 198, 'native_tests': {'xmage': 8, 'forge': 8},
                              'new_original_reference_tests': original, 'desktop_perspectives': 94, 'strict_clippy': True, 'formatting': True},
               'native_source_integrity': clean, 'baseline_preservation': {'entries_verified': len(prior['evidence']), 'changed_originals_preserved': preserved},
               'checkpoint_archive': bound(manifest_path), 'evidence': {str(p.relative_to(ROOT)): sha(p) for p in sorted(evidence)},
               'full_goal_complete': False, 'whole_card_or_deck_certified': False,
               'next': ['Shared token/death-watcher and simultaneous departing replacement-source scenarios.',
                        'Dauthi void counters and exile-play permission.',
                        'Remaining upstream interaction translations and full M1–M7 acceptance.']}
    save(ROOT / 'artifacts/leyline-opening-evidence.json', receipt)
    assert all(sha(ROOT / p) == h for p, h in receipt['evidence'].items())
    print(f"Sealed {len(receipt['evidence'])} evidence files: 232 scenarios, 220 exact, 12 retained discrepancies")


if __name__ == '__main__':
    main()
