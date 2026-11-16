"""Seal Gust batch destruction and fifteen native comparisons; Witch phases remain local-only."""
import datetime
import json
import re
import shutil
import subprocess
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from compare_gust import verify_native
from gust_projection import projection, check_diagnostics
from run_featured_self_play import source_hashes


def read(path):
    return json.loads(path.read_text())


def save(path, value):
    with path.open('x') as f:
        json.dump(value, f, indent=2)
        f.write('\n')


def bound(path):
    return {'path': str(path.relative_to(ROOT)), 'sha256': sha(path)}


def verify_hashes(mapping):
    for path, digest in mapping.items():
        assert sha(ROOT / path) == digest, path


def main():
    output = ROOT / 'artifacts/fracturing-gust-evidence.json'
    combined = ROOT / 'artifacts/gust-combined-native.json'
    archive = ROOT / 'artifacts/checkpoint-archives/fracturing-gust'
    assert not any(p.exists() for p in (output, combined, archive))
    prior_path = ROOT / 'artifacts/hybrid-mana-evidence.json'
    prior = read(prior_path)
    before = ROOT / 'artifacts/checkpoint-archives/before-fracturing-gust'
    originals = read(before / 'manifest.json')['files']
    preserved = {}
    for path, digest in (prior['evidence'] | prior['runtime_sources']).items():
        if sha(ROOT / path) != digest:
            assert originals[path] == digest and sha(before / path) == digest, path
            preserved[path] = str((before / path).relative_to(ROOT))
    sources = source_hashes()
    audit_path = ROOT / 'artifacts/gust-upgrade-regression/verification.json'
    audit = read(audit_path)
    hashes = audit['content_hashes']
    assert audit['schema'] == 37 and audit['sources'] == sources
    assert hashes['prior_turns'] == prior['content_hash']
    assert len(audit['scenarios']) == 270 and len(audit['commands']) == 542
    assert audit['featured_match']['games'] == 3 and audit['featured_match']['game_checkpoints'] == 1819
    assert bound(ROOT / audit['featured_match']['path'])['sha256'] == audit['featured_match']['sha256']
    verify_hashes(audit['guarded'])
    commands = read(ROOT / 'artifacts/fracturing-gust-local/commands.json')
    for command in commands + audit['commands']:
        assert command['exit_code'] == 0 and sha(ROOT / command['log']) == command['sha256']
    rust_log = (ROOT / 'artifacts/fracturing-gust-local/workspace-tests-first.log').read_text()
    rust_count = sum(map(int, re.findall(r'test result: ok\. (\d+) passed', rust_log)))
    assert rust_count == 556 and 'test result: FAILED' not in rust_log
    python_path = ROOT / 'artifacts/fracturing-gust-local/python-tests-second.log'
    assert any(c['log'] == str(python_path.relative_to(ROOT)) for c in commands)
    assert 'Ran 238 tests' in python_path.read_text() and '\nOK\n' in python_path.read_text()
    binaries = ROOT / 'artifacts/gust-verified-binaries'
    for name, digest in read(binaries / 'manifest.json').items():
        assert sha(binaries / name) == digest
    assert json.loads(subprocess.check_output([str(binaries / 'gust_content_hashes')], cwd=ROOT)) == hashes
    local_path = ROOT / 'artifacts/gust-views/verification.json'
    local = read(local_path)
    assert local['sources'] == sources and local['hashes'] == hashes
    assert len(local['scenarios']) == 19 and local['frames'] == 526
    verify_hashes(local['guarded'])
    for row in local['scenarios']:
        assert sha(ROOT / row['input']) == row['input_sha256']
        assert sha(ROOT / row['recording']) == row['recording_sha256']
        assert len(row['perspectives']) == row['checkpoints'] * 2
        verify_hashes({p['path']: p['sha256'] for p in row['perspectives']})
    comparison_path = ROOT / 'artifacts/gust-comparison/first/comparison.json'
    comparison = read(comparison_path)
    assert comparison['exact_in_both'] == len(comparison['cases']) == 15
    assert comparison['local_baseline'] == str(local_path.relative_to(ROOT))
    assert comparison['local_baseline_sha256'] == sha(local_path)
    assert comparison['engine_source_hash'] == hashes['engine'] and comparison['content_hash'] == hashes['turns']
    verify_hashes(comparison['sources'])
    inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/gust').glob('gust*.json')}
    assert len(inputs) == 15 and {r['scenario'] + '.json' for r in comparison['cases']} == set(inputs)
    native = {engine: verify_native(engine, 'first', inputs) for engine in ('xmage', 'forge')}
    clean = {}
    for engine, (base, receipt, digest) in native.items():
        assert comparison['native_receipts'][engine] == bound(base / 'receipt.json')
        assert digest == sha(base / 'receipt.json')
        repo = ROOT / '.tmp/references' / engine
        assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=repo, text=True).strip() == receipt['revision']
        assert not subprocess.check_output(['git', 'diff', '--name-only', 'HEAD'], cwd=repo)
        clean[engine] = {'revision': receipt['revision'], 'tracked_sources_unchanged': True}
    for row in comparison['cases']:
        assert row['matches'] == {'xmage': True, 'forge': True} and not any(row['differences'].values())
        assert sha(ROOT / row['rust_recording']) == row['rust_recording_sha256']
        record = read(ROOT / row['rust_recording'])
        assert record['schema'] == 37 and record['engine_source_hash'] == hashes['engine'] and record['content_hash'] == hashes['turns']
        expected = projection(record)
        assert sha(ROOT / row['projection']) == row['projection_sha256'] and read(ROOT / row['projection']) == expected
        for engine in native:
            result_path = ROOT / row['native'][engine]['path']
            assert sha(result_path) == row['native'][engine]['sha256']
            result = read(result_path)
            assert result['projection'] == expected
            assert check_diagnostics(record, result['native_diagnostics'], engine) == row['choices_verified'][engine]
    design = read(ROOT / 'artifacts/fracturing-gust-design/implementation.json')
    verify_hashes(design['sources'])
    matrix = read(ROOT / 'data/card-matrix.json')
    assert len(matrix['cards']) == 1309 and sum(c['mechanic_review'] == 'reviewed' for c in matrix['cards']) == 67
    assert len(matrix['referenced_metadata_only']) == 119 and not matrix['whole_card_support_certified']
    old_path = ROOT / prior['combined_native_report']
    old = read(old_path)
    assert audit['native_baseline'] == bound(old_path)
    assert len(old['scenarios']) == 270
    rows = []
    for original, upgraded in zip(old['scenarios'], audit['scenarios']):
        assert (original['family'], original['scenario']) == (upgraded['family'], upgraded['scenario'])
        assert original['path'] == upgraded['previous'] and original['sha256'] == upgraded['previous_sha256']
        assert sha(ROOT / original['path']) == original['sha256']
        row = dict(original)
        row.update(path=upgraded['path'], sha256=upgraded['sha256'], previous_native_basis=original['path'], previous_native_basis_sha256=original['sha256'])
        assert sha(ROOT / row['path']) == row['sha256']
        rows.append(row)
    for row in comparison['cases']:
        rows.append({'family': 'gust', 'scenario': row['scenario'], 'path': row['rust_recording'],
                     'sha256': row['rust_recording_sha256'], 'equal': True, 'matches': row['matches'], 'differences': row['differences']})
    assert len(rows) == 285 and sum(all(r['matches'].values()) for r in rows) == 270
    save(combined, {'scope': '270 prior native comparisons retained through exact replay, plus fifteen new Gust comparisons; four Witch phase cases excluded.',
                    'schema': 37, 'engine_source_hash': hashes['engine'], 'content_hash': hashes['turns'],
                    'prior_native_baseline': bound(old_path), 'upgrade_audit': bound(audit_path), 'new_comparison': bound(comparison_path),
                    'scenarios': rows, 'exact_in_both': 270, 'explicit_discrepancies': 15,
                    'full_goal_complete': False, 'whole_card_or_deck_certified': False})
    files = {combined, prior_path, before / 'manifest.json', ROOT / 'data/reference-engines.json'}
    for base in ('artifacts/fracturing-gust-local', 'artifacts/fracturing-gust-design', 'artifacts/gust-upgrade-regression',
                 'artifacts/gust-verified-binaries', 'artifacts/gust-views', 'artifacts/gust-native', 'artifacts/gust-comparison', 'fixtures/gust'):
        files.update(p for p in (ROOT / base).rglob('*') if p.is_file())
    files.update(ROOT / p for p in sources)
    files.update(ROOT / p for p in preserved.values())
    files.update(ROOT / p for p in design['sources'])
    files.update(ROOT / p for p in comparison['sources'])
    candidates = list((ROOT / 'crates').rglob('*.rs')) + list((ROOT / 'tools').glob('*.py'))
    candidates += list((ROOT / 'tools/adapters').glob('*/MagicAiGustAdapterTest.java'))
    candidates += [ROOT / p for p in ('docs/STATUS.md', 'data/card-matrix.json', 'data/card-mechanic-reviews.json', 'data/references/gust-fixtures.json')]
    changed = {p for p in candidates if originals.get(str(p.relative_to(ROOT))) != sha(p)}
    changed.update((ROOT / 'fixtures/gust').glob('*.json'))
    archive.mkdir()
    manifest = {}
    for path in sorted(changed):
        relative = path.relative_to(ROOT)
        copy = archive / relative
        copy.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(path, copy)
        assert sha(path) == sha(copy)
        manifest[str(relative)] = bound(copy)
        files.update([path, copy])
    save(archive / 'manifest.json', manifest)
    files.add(archive / 'manifest.json')
    assert source_hashes() == sources
    report = {'verified_at_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(), 'scope': __doc__,
              'rules_schema': 37, 'engine_source_hash': hashes['engine'], 'content_hash': hashes['turns'],
              'runtime_sources': sources, 'validation': commands, 'rust_tests': rust_count, 'python_tests': 238,
              'local_scenarios': 19, 'ordinary_perspectives': 526, 'native_tests': {'xmage': 15, 'forge': 15},
              'native_source_integrity': clean, 'local_verification': bound(local_path), 'comparison': bound(comparison_path),
              'upgrade_audit': str(audit_path.relative_to(ROOT)), 'combined_native_report': str(combined.relative_to(ROOT)),
              'combined_counts': {'scenarios': 285, 'exact_in_both': 270, 'explicit_discrepancies': 15},
              'baseline_preservation': preserved, 'checkpoint_archive': str((archive / 'manifest.json').relative_to(ROOT)),
              'evidence': {str(p.relative_to(ROOT)): sha(p) for p in sorted(files)},
              'full_goal_complete': False, 'whole_card_or_deck_certified': False,
              'next': ['Native comparison of four local Witch Hunt phase fixtures.', 'Dauthi exile-play permissions, remaining upstream translations and full M1–M7 acceptance.']}
    save(output, report)
    verify_hashes(report['evidence'])
    print(f'Sealed {len(files)} evidence files: 556 Rust tests, 238 Python tests; 285 native scenarios, 270 exact, 15 retained discrepancies')


if __name__ == '__main__':
    main()
