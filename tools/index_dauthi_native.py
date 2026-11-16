"""Seal three Dauthi comparisons and a separate native chooser finding."""
import datetime
import json
import shutil
import subprocess
from compare_damage_scenarios import ROOT, sha
from compare_dauthi import verify_native
from dauthi_projection import projection, check_diagnostics
from run_featured_self_play import source_hashes
from verify_dauthi_choice import verify_probe, verify_rust_rejection


def read(path):
    return json.loads(path.read_text())


def bound(path):
    return {'path': str(path.relative_to(ROOT)), 'sha256': sha(path)}


def save(path, value):
    with path.open('x') as f:
        json.dump(value, f, indent=2)
        f.write('\n')


def verify(mapping):
    for path, digest in mapping.items():
        assert sha(ROOT / path) == digest, path


def main():
    output = ROOT / 'artifacts/dauthi-native-evidence.json'
    combined_path = ROOT / 'artifacts/dauthi-combined-native.json'
    archive = ROOT / 'artifacts/checkpoint-archives/dauthi-native'
    assert not any(p.exists() for p in (output, combined_path, archive))
    prior_path = ROOT / 'artifacts/dauthi-local-evidence.json'
    prior = read(prior_path)
    sources = source_hashes()
    assert sources == prior['runtime_sources']
    for name, digest in prior['frozen_binaries'].items():
        assert sha(ROOT / 'artifacts/dauthi-verified-binaries' / name) == digest
    before_path = ROOT / 'artifacts/checkpoint-archives/before-dauthi-native/manifest.json'
    originals = read(before_path)
    preserved = {}
    for path, digest in prior['evidence'].items():
        if sha(ROOT / path) != digest:
            assert originals[path]['sha256'] == digest
            assert sha(ROOT / originals[path]['path']) == digest
            preserved[path] = originals[path]
    local_path = ROOT / 'artifacts/dauthi-views/verification.json'
    local = read(local_path)
    assert local['sources'] == sources and local['hashes']['engine'] == prior['engine_source_hash']
    assert local['hashes']['turns'] == prior['content_hash']
    verify(local['guarded'])
    inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/dauthi').glob('*.json')}
    assert len(local['scenarios']) == len(inputs) == 3
    frames = sum(len(r['perspectives']) for r in local['scenarios'])
    assert frames == 88
    for row in local['scenarios']:
        assert sha(ROOT / row['input']) == row['input_sha256'] == inputs[row['scenario'] + '.json']
        assert sha(ROOT / row['recording']) == row['recording_sha256']
        verify({p['path']: p['sha256'] for p in row['perspectives']})
    comparison_path = ROOT / 'artifacts/dauthi-comparison/first/comparison.json'
    comparison = read(comparison_path)
    assert len(comparison['cases']) == comparison['exact_in_both'] == 3
    assert {r['scenario'] + '.json' for r in comparison['cases']} == set(inputs)
    assert comparison['local_baseline'] == str(local_path.relative_to(ROOT))
    assert comparison['local_baseline_sha256'] == sha(local_path)
    assert comparison['engine_source_hash'] == prior['engine_source_hash'] and comparison['content_hash'] == prior['content_hash']
    verify(comparison['sources'])
    native = {e: verify_native(e, a, inputs) for e, a in (('xmage', 'fourth'), ('forge', 'third'))}
    clean = {}
    for engine, (base, receipt, digest) in native.items():
        assert comparison['native_receipts'][engine] == bound(base / 'receipt.json')
        repo = ROOT / '.tmp/references' / engine
        assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=repo, text=True).strip() == receipt['revision']
        assert not subprocess.check_output(['git', 'diff', '--name-only', 'HEAD'], cwd=repo)
        clean[engine] = {'revision': receipt['revision'], 'tracked_sources_unchanged': True}
    for row in comparison['cases']:
        assert row['matches'] == {'xmage': True, 'forge': True} and not any(row['differences'].values())
        assert sha(ROOT / row['rust_recording']) == row['rust_recording_sha256']
        record = read(ROOT / row['rust_recording'])
        assert record['schema'] == 38 and record['engine_source_hash'] == prior['engine_source_hash'] and record['content_hash'] == prior['content_hash']
        expected = projection(record)
        assert sha(ROOT / row['projection']) == row['projection_sha256'] and read(ROOT / row['projection']) == expected
        for engine in native:
            result_path = ROOT / row['native'][engine]['path']
            assert sha(result_path) == row['native'][engine]['sha256']
            result = read(result_path)
            assert result['projection'] == expected
            assert check_diagnostics(record, result['native_diagnostics'], engine) == row['choices_verified'][engine]
    verify_probe()
    verify_rust_rejection()
    finding_path = ROOT / 'artifacts/dauthi-native-design/finding.json'
    verify(read(finding_path)['sources'])
    commands = read(ROOT / 'artifacts/dauthi-native-local/commands.json')
    assert len(commands) == 2
    for row in commands:
        assert row['exit_code'] == 0 and sha(ROOT / row['log']) == row['sha256']
    python_log = (ROOT / 'artifacts/dauthi-native-local/python-first.log').read_text()
    assert 'Ran 252 tests' in python_log and '\nOK\n' in python_log
    previous_path = ROOT / 'artifacts/witch-phase-combined-native.json'
    previous = read(previous_path)
    upgrade_path = ROOT / 'artifacts/dauthi-upgrade-regression/first/verification.json'
    upgrade = read(upgrade_path)
    assert upgrade['native_baseline'] == bound(previous_path)
    assert upgrade['schema'] == 38 and upgrade['engine_source_hash'] == prior['engine_source_hash']
    upgraded = {(r['family'], r['scenario']): r for r in upgrade['scenarios']}
    assert len(previous['scenarios']) == len(upgraded) == 289
    rows = []
    for original in previous['scenarios']:
        assert sha(ROOT / original['path']) == original['sha256']
        new = upgraded[(original['family'], original['scenario'])]
        assert new['previous'] == original['path'] and new['previous_sha256'] == original['sha256']
        assert sha(ROOT / new['path']) == new['sha256']
        rows.append({**original, 'path': new['path'], 'sha256': new['sha256'],
                     'previous_native_basis': original['path'], 'previous_native_basis_sha256': original['sha256']})
    assert sum(all(r['matches'].values()) for r in rows) == 274
    for row in comparison['cases']:
        rows.append({'family': 'dauthi', 'scenario': row['scenario'], 'path': row['rust_recording'],
                     'sha256': row['rust_recording_sha256'], 'equal': True, 'matches': row['matches'], 'differences': row['differences']})
    assert len(rows) == 292 and sum(all(r['matches'].values()) for r in rows) == 277
    save(combined_path, {'scope': '289 prior native comparisons retained through the sealed schema-38 preservation audit, plus three Dauthi scenarios. Separate chooser finding is not included in scenario counts.',
                        'schema': 38, 'engine_source_hash': prior['engine_source_hash'], 'content_hash': prior['content_hash'],
                        'prior_native_baseline': bound(previous_path), 'preservation_audit': bound(upgrade_path),
                        'new_comparison': bound(comparison_path), 'separate_chooser_finding': bound(finding_path),
                        'scenarios': rows, 'exact_in_both': 277, 'explicit_discrepancies': 15,
                        'full_goal_complete': False, 'whole_card_or_deck_certified': False})
    paths = set((ROOT / 'tools').glob('*dauthi*.py'))
    paths.update((ROOT / 'tools/adapters').glob('*/MagicAiDauthi*.java'))
    paths.update((ROOT / 'fixtures/dauthi').glob('*.json'))
    paths.update(ROOT / p for p in ('docs/STATUS.md', 'docs/SCENARIOS.md', 'data/references/dauthi-fixtures.json'))
    archive.mkdir()
    manifest = {}
    for path in sorted(paths):
        dest = archive / path.relative_to(ROOT)
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(path, dest)
        assert sha(path) == sha(dest)
        manifest[str(path.relative_to(ROOT))] = bound(dest)
    save(archive / 'manifest.json', manifest)
    files = paths | {archive / 'manifest.json', prior_path, before_path, local_path, previous_path, combined_path, upgrade_path}
    files.update(ROOT / v['path'] for v in manifest.values())
    files.update(ROOT / v['path'] for v in preserved.values())
    files.update(ROOT / p for p in sources)
    files.update(ROOT / p for p in comparison['sources'])
    # Carry the entire sealed local evidence forward, substituting archived documents.
    files.update(ROOT / preserved.get(p, {'path': p})['path'] for p in prior['evidence'])
    for name in ('dauthi-native', 'dauthi-comparison', 'dauthi-choice-probe', 'dauthi-native-design', 'dauthi-native-local'):
        files.update(p for p in (ROOT / 'artifacts' / name).rglob('*') if p.is_file())
    report = {'verified_at_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(), 'scope': __doc__,
              'schema': 38, 'engine_source_hash': prior['engine_source_hash'], 'content_hash': prior['content_hash'],
              'runtime_sources': sources, 'runtime_unchanged_from': bound(prior_path), 'local_verification': bound(local_path),
              'comparison': bound(comparison_path), 'combined_native_report': str(combined_path.relative_to(ROOT)),
              'combined_counts': {'scenarios': 292, 'exact_in_both': 277, 'explicit_discrepancies': 15},
              'separate_chooser_finding': bound(finding_path), 'validation': commands,
              'retained_rust_tests': 577, 'python_tests': 252, 'native_tests': {'xmage': 3, 'forge': 3},
              'native_chooser_tests': 2, 'ordinary_perspectives_retained': frames,
              'native_source_integrity': clean, 'baseline_preservation': preserved,
              'checkpoint_archive': str((archive / 'manifest.json').relative_to(ROOT)),
              'evidence': {str(p.relative_to(ROOT)): sha(p) for p in sorted(files)},
              'full_goal_complete': False, 'whole_card_or_deck_certified': False,
              'next': ['Extend native Dauthi permission/replacement/readiness boundary coverage.',
                       'Remaining upstream mill-watcher/Zulaport translations and full M1–M7 acceptance.']}
    assert source_hashes() == sources
    save(output, report)
    verify(report['evidence'])
    print(f'Sealed {len(files)} evidence files: 292 scenarios, 277 exact, 15 retained discrepancies; one separate chooser finding')


if __name__ == '__main__':
    main()
