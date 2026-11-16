"""Seal six native Dauthi replacement comparisons without changing the runtime."""
import datetime
import json
import shutil
import subprocess
from compare_damage_scenarios import ROOT, sha
from compare_dauthi_replacement import verify_native
from dauthi_replacement_projection import projection, check_diagnostics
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
    output = ROOT / 'artifacts/dauthi-replacement-evidence.json'
    combined_path = ROOT / 'artifacts/dauthi-replacement-combined-native.json'
    archive = ROOT / 'artifacts/checkpoint-archives/dauthi-replacement'
    assert not any(p.exists() for p in (output, combined_path, archive))
    prior_path = ROOT / 'artifacts/dauthi-boundary-evidence.json'
    prior = read(prior_path)
    sources = source_hashes()
    assert sources == prior['runtime_sources']
    fixture_binary = read(ROOT / 'artifacts/dauthi-replacement-verified-binaries/manifest.json')
    assert sha(ROOT / fixture_binary['binary']['path']) == fixture_binary['binary']['sha256']
    verify(fixture_binary['sources'])
    assert fixture_binary['runtime_baseline'] == bound(prior_path)
    assert sha(ROOT / fixture_binary['export_log']['path']) == fixture_binary['export_log']['sha256']
    before_path = ROOT / 'artifacts/checkpoint-archives/before-dauthi-replacement/manifest.json'
    originals = read(before_path)
    preserved = {}
    for path, digest in prior['evidence'].items():
        if sha(ROOT / path) != digest:
            assert originals[path]['sha256'] == digest
            assert sha(ROOT / originals[path]['path']) == digest
            preserved[path] = originals[path]
    local_path = ROOT / 'artifacts/dauthi-replacement-views/verification.json'
    local = read(local_path)
    assert local['sources'] == sources and local['hashes']['engine'] == prior['engine_source_hash']
    assert local['hashes']['turns'] == prior['content_hash']
    verify(local['guarded'])
    local_rows = [r for r in local['scenarios'] if r['scenario'].startswith('dauthiReplace')]
    inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/dauthi-replacement').glob('*.json')}
    assert len(local_rows) == len(inputs) == 6
    assert {r['scenario'] + '.json' for r in local_rows} == set(inputs)
    frames = sum(len(r['perspectives']) for r in local_rows)
    assert frames == 106
    for row in local_rows:
        assert sha(ROOT / row['input']) == row['input_sha256'] == inputs[row['scenario'] + '.json']
        assert sha(ROOT / row['recording']) == row['recording_sha256']
        verify({p['path']: p['sha256'] for p in row['perspectives']})
    comparison_path = ROOT / 'artifacts/dauthi-replacement-comparison/first/comparison.json'
    comparison = read(comparison_path)
    assert len(comparison['cases']) == comparison['exact_in_both'] == 6
    assert {r['scenario'] + '.json' for r in comparison['cases']} == set(inputs)
    assert comparison['local_baseline'] == str(local_path.relative_to(ROOT))
    assert comparison['local_baseline_sha256'] == sha(local_path)
    assert comparison['engine_source_hash'] == prior['engine_source_hash'] and comparison['content_hash'] == prior['content_hash']
    verify(comparison['sources'])
    native = {e: verify_native(e, a, inputs) for e, a in (('xmage', 'first'), ('forge', 'first'))}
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
    commands = read(ROOT / 'artifacts/dauthi-replacement-local/commands.json')
    assert len(commands) == 7
    for row in commands:
        assert row['exit_code'] == (1 if row['log'].endswith('focused-first.log') else 0) and sha(ROOT / row['log']) == row['sha256']
    python_log = (ROOT / 'artifacts/dauthi-replacement-local/python-first.log').read_text()
    assert 'Ran 264 tests' in python_log and '\nOK\n' in python_log
    previous_path = ROOT / prior['combined_native_report']
    previous = read(previous_path)
    assert previous['engine_source_hash'] == prior['engine_source_hash'] and previous['content_hash'] == prior['content_hash']
    rows = list(previous['scenarios'])
    assert len(rows) == 296 and sum(all(r['matches'].values()) for r in rows) == 281
    for row in rows:
        assert sha(ROOT / row['path']) == row['sha256']
    for row in comparison['cases']:
        rows.append({'family': 'dauthi-replacement', 'scenario': row['scenario'], 'path': row['rust_recording'],
                     'sha256': row['rust_recording_sha256'], 'equal': True, 'matches': row['matches'], 'differences': row['differences']})
    assert len(rows) == 302 and sum(all(r['matches'].values()) for r in rows) == 287
    save(combined_path, {'scope': '296 prior native comparisons retained, plus six exact Dauthi replacement scenarios.',
                        'schema': 38, 'engine_source_hash': prior['engine_source_hash'], 'content_hash': prior['content_hash'],
                        'prior_native_baseline': bound(previous_path), 'new_comparison': bound(comparison_path),
                        'scenarios': rows, 'exact_in_both': 287, 'explicit_discrepancies': 15,
                        'separate_chooser_finding': prior['separate_chooser_finding'], 'full_goal_complete': False, 'whole_card_or_deck_certified': False})
    paths = set((ROOT / 'tools').glob('*dauthi_replacement*.py'))
    paths.update((ROOT / 'tools/adapters').glob('*/MagicAiDauthiReplacementAdapterTest.java'))
    paths.update((ROOT / 'fixtures/dauthi-replacement').glob('*.json'))
    paths.update(ROOT / p for p in ('docs/STATUS.md', 'docs/SCENARIOS.md', 'data/references/dauthi-replacement-fixtures.json', 'crates/mtg-runner/tests/common/dauthi_replacement.rs', 'crates/mtg-runner/examples/dauthi_replacement_fixtures.rs'))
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
    for path in (ROOT / 'artifacts').glob('dauthi-replacement-*'):
        if path.is_file():
            files.add(path)
        else:
            files.update(p for p in path.rglob('*') if p.is_file())
    report = {'verified_at_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(), 'scope': __doc__,
              'schema': 38, 'engine_source_hash': prior['engine_source_hash'], 'content_hash': prior['content_hash'],
              'runtime_sources': sources, 'runtime_unchanged_from': bound(prior_path), 'local_verification': bound(local_path),
              'comparison': bound(comparison_path), 'combined_native_report': str(combined_path.relative_to(ROOT)),
              'combined_counts': {'scenarios': 302, 'exact_in_both': 287, 'explicit_discrepancies': 15},
              'validation': commands, 'retained_rust_tests': 577, 'python_tests': 264,
              'separate_chooser_finding': prior['separate_chooser_finding'], 'native_tests': {'xmage': 6, 'forge': 6}, 'ordinary_perspectives_retained': frames,
              'native_source_integrity': clean, 'baseline_preservation': preserved,
              'checkpoint_archive': str((archive / 'manifest.json').relative_to(ROOT)),
              'evidence': {str(p.relative_to(ROOT)): sha(p) for p in sorted(files)},
              'full_goal_complete': False, 'whole_card_or_deck_certified': False,
              'next': ['Native Dauthi tap-readiness, control-change and off-turn boundaries.', 'Remaining upstream mill-watcher/Zulaport translations and full M1–M7 acceptance.']}
    assert source_hashes() == sources
    save(output, report)
    verify(report['evidence'])
    print(f'Sealed {len(files)} evidence files: six new native comparisons; 302 total, 287 exact, 15 retained discrepancies')


if __name__ == '__main__':
    main()
