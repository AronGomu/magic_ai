"""Seal eight native mill watcher comparisons without changing the runtime."""
import datetime
import json
import shutil
import subprocess
from compare_damage_scenarios import ROOT, sha
from compare_mill_watchers import verify_native
from mill_watchers_projection import projection, check_diagnostics
from run_featured_self_play import source_hashes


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
    output = ROOT / 'artifacts/mill-watchers-native-evidence.json'
    combined_path = ROOT / 'artifacts/mill-watchers-native-combined.json'
    archive = ROOT / 'artifacts/checkpoint-archives/mill-watchers-native'
    assert not any(p.exists() for p in (output, combined_path, archive))
    prior_path = ROOT / 'artifacts/mill-watchers-local-evidence.json'
    prior = read(prior_path)
    sources = source_hashes()
    assert sources == prior['runtime_sources']
    before_path = ROOT / 'artifacts/checkpoint-archives/before-mill-watchers-native/manifest.json'
    originals = read(before_path)
    preserved = {}
    for path, digest in prior['evidence'].items():
        if sha(ROOT / path) != digest:
            assert originals[path]['sha256'] == digest
            assert sha(ROOT / originals[path]['path']) == digest
            preserved[path] = originals[path]
    local_path = ROOT / 'artifacts/mill-watchers-views/verification.json'
    local = read(local_path)
    assert local['sources'] == sources and local['hashes']['engine'] == prior['engine_source_hash']
    assert local['hashes']['turns'] == prior['content_hash']
    verify(local['guarded'])
    local_rows = local['scenarios']
    inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/mill-watchers').glob('*.json')}
    assert len(local_rows) == len(inputs) == 8
    assert {r['scenario'] + '.json' for r in local_rows} == set(inputs)
    frames = sum(len(r['perspectives']) for r in local_rows)
    assert frames == 380
    for row in local_rows:
        assert sha(ROOT / row['input']) == row['input_sha256'] == inputs[row['scenario'] + '.json']
        assert sha(ROOT / row['recording']) == row['recording_sha256']
        verify({p['path']: p['sha256'] for p in row['perspectives']})
    comparison_path = ROOT / 'artifacts/mill-watchers-comparison/second/comparison.json'
    comparison = read(comparison_path)
    assert len(comparison['cases']) == comparison['exact_in_both'] == 8
    assert {r['scenario'] + '.json' for r in comparison['cases']} == set(inputs)
    assert comparison['local_baseline'] == str(local_path.relative_to(ROOT))
    assert comparison['local_baseline_sha256'] == sha(local_path)
    assert comparison['engine_source_hash'] == prior['engine_source_hash'] and comparison['content_hash'] == prior['content_hash']
    verify(comparison['sources'])
    native = {e: verify_native(e, a, inputs) for e, a in (('xmage', 'second'), ('forge', 'first'))}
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
        assert record['schema'] == 39 and record['engine_source_hash'] == prior['engine_source_hash'] and record['content_hash'] == prior['content_hash']
        expected = projection(record)
        assert sha(ROOT / row['projection']) == row['projection_sha256'] and read(ROOT / row['projection']) == expected
        for engine in native:
            result_path = ROOT / row['native'][engine]['path']
            assert sha(result_path) == row['native'][engine]['sha256']
            result = read(result_path)
            assert result['projection'] == expected
            assert check_diagnostics(record, result['native_diagnostics'], engine) == row['choices_verified'][engine]
    commands = read(ROOT / 'artifacts/mill-watchers-native-local/commands.json')
    assert len(commands) == 7
    for row in commands:
        assert row['exit_code'] == 0 and sha(ROOT / row['log']) == row['sha256']
    python_log = (ROOT / 'artifacts/mill-watchers-native-local/python-first.log').read_text()
    assert 'Ran 283 tests' in python_log and '\nOK\n' in python_log
    previous_path = ROOT / prior['combined_native_report']
    previous = read(previous_path)
    assert previous['engine_source_hash'] == prior['engine_source_hash'] and previous['content_hash'] == prior['content_hash']
    rows = list(previous['scenarios'])
    assert len(rows) == 305 and sum(all(r['matches'].values()) for r in rows) == 290
    for row in rows:
        assert sha(ROOT / row['path']) == row['sha256']
    for row in comparison['cases']:
        rows.append({'family': 'mill-watchers', 'scenario': row['scenario'], 'path': row['rust_recording'],
                     'sha256': row['rust_recording_sha256'], 'equal': True, 'matches': row['matches'], 'differences': row['differences']})
    assert len(rows) == 313 and sum(all(r['matches'].values()) for r in rows) == 298
    save(combined_path, {'scope': '305 prior native comparisons retained, plus eight exact mill watcher scenarios.',
                        'schema': 39, 'engine_source_hash': prior['engine_source_hash'], 'content_hash': prior['content_hash'],
                        'prior_native_baseline': bound(previous_path), 'new_comparison': bound(comparison_path),
                        'scenarios': rows, 'exact_in_both': 298, 'explicit_discrepancies': 15,
                        'separate_chooser_finding': prior['separate_chooser_finding'], 'full_goal_complete': False, 'whole_card_or_deck_certified': False})
    reference = read(ROOT / 'data/references/mill-watchers-fixtures.json')
    assert reference['native_comparison'] == bound(comparison_path)
    translated = [r for r in reference['original_cases'] if 'fixture' in r]
    assert len(translated) == 4
    for row in translated:
        assert row['shared_native_comparison'] == 'matched both native engines within the shared projection'
        assert row['comparison'] == bound(comparison_path)
        assert sha(ROOT / row['fixture']['path']) == row['fixture']['sha256']
        assert sha(ROOT / row['local_recording']['path']) == row['local_recording']['sha256']
    assert all(r['shared_native_comparison'] == 'pending' for r in reference['original_cases'] if 'fixture' not in r)
    first = read(ROOT / 'artifacts/mill-watchers-comparison/first/comparison.json')
    first_archive = read(ROOT / 'artifacts/mill-watchers-comparison/first/source-archive.json')
    assert first['exact_in_both'] == 4
    for path, digest in first['sources'].items():
        assert first_archive[path]['sha256'] == digest and sha(ROOT / first_archive[path]['path']) == digest
    paths = set((ROOT / 'tools').glob('*mill_watchers*.py'))
    paths.update((ROOT / 'tools/adapters').glob('*/MagicAiMillWatchersAdapterTest.java'))
    paths.update((ROOT / 'fixtures/mill-watchers').glob('*.json'))
    paths.update(ROOT / p for p in ('docs/STATUS.md', 'docs/SCENARIOS.md', 'data/references/mill-watchers-fixtures.json', 'crates/mtg-runner/tests/common/mill_watchers.rs', 'crates/mtg-runner/examples/mill_watchers_fixtures.rs'))
    archive.mkdir()
    manifest = {}
    for path in sorted(paths):
        dest = archive / path.relative_to(ROOT)
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(path, dest)
        assert sha(path) == sha(dest)
        manifest[str(path.relative_to(ROOT))] = bound(dest)
    save(archive / 'manifest.json', manifest)
    files = paths | {archive / 'manifest.json', prior_path, before_path, local_path, previous_path, combined_path}
    files.update(ROOT / v['path'] for v in manifest.values())
    files.update(ROOT / v['path'] for v in preserved.values())
    files.update(ROOT / preserved.get(p, {'path': p})['path'] for p in prior['evidence'])
    files.update(ROOT / p for p in sources)
    files.update(ROOT / p for p in comparison['sources'])
    for row in local_rows:
        files.add(ROOT / row['recording'])
        files.update(ROOT / p['path'] for p in row['perspectives'])
    for path in (ROOT / 'artifacts').glob('mill-watchers-*'):
        if path.is_file():
            files.add(path)
        else:
            files.update(p for p in path.rglob('*') if p.is_file())
    report = {'verified_at_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(), 'scope': __doc__,
              'schema': 39, 'engine_source_hash': prior['engine_source_hash'], 'content_hash': prior['content_hash'],
              'runtime_sources': sources, 'runtime_unchanged_from': bound(prior_path), 'local_verification': bound(local_path),
              'comparison': bound(comparison_path), 'combined_native_report': str(combined_path.relative_to(ROOT)),
              'combined_counts': {'scenarios': 313, 'exact_in_both': 298, 'explicit_discrepancies': 15},
              'validation': commands, 'retained_rust_tests': 592, 'python_tests': 283,
              'separate_chooser_finding': prior['separate_chooser_finding'], 'native_tests': {'xmage': 8, 'forge': 8}, 'ordinary_perspectives_retained': frames,
              'native_source_integrity': clean, 'baseline_preservation': preserved,
              'checkpoint_archive': str((archive / 'manifest.json').relative_to(ROOT)),
              'evidence': {str(p.relative_to(ROOT)): sha(p) for p in sorted(files)},
              'full_goal_complete': False, 'whole_card_or_deck_certified': False,
              'next': ['Implement radiation/combat triggers using the verified upstream Radroach damage test.', 'Implement Zulaport/devour translations and complete the M1–M7 acceptance contract.']}
    assert source_hashes() == sources
    save(output, report)
    verify(report['evidence'])
    print(f'Sealed {len(files)} evidence files: eight new native comparisons; 313 total, 298 exact, 15 retained discrepancies')


if __name__ == '__main__':
    main()
