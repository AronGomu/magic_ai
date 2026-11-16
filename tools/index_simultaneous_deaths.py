"""Seal nine simultaneous-death cases; departing replacement sources remain open."""
import datetime
import json
import shutil
import subprocess
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes
from compare_simultaneous_deaths import verify_native
from simultaneous_deaths_projection import projection, check_diagnostics, normalize_native_projection


def save(path, value):
    with path.open('x') as f:
        json.dump(value, f, indent=2)
        f.write('\n')


def bound(path):
    return {'path': str(path.relative_to(ROOT)), 'sha256': sha(path)}


def main():
    prior_path = ROOT / 'artifacts/pashalik-native-evidence.json'
    prior = json.loads(prior_path.read_text())
    sources = source_hashes()
    assert sources == prior['runtime_sources']
    before_path = ROOT / 'artifacts/checkpoint-archives/before-simultaneous-deaths/manifest.json'
    archived = json.loads(before_path.read_text())
    preserved = {}
    for path, digest in prior['evidence'].items():
        if sha(ROOT / path) != digest:
            assert path in archived and archived[path]['sha256'] == digest
            assert sha(ROOT / archived[path]['path']) == digest
            preserved[path] = archived[path]
    local_path = ROOT / 'artifacts/simultaneous-deaths-views/verification.json'
    local = json.loads(local_path.read_text())
    assert local['sources'] == sources and local['hashes']['engine'] == prior['engine_source_hash']
    assert local['hashes']['turns'] == prior['content_hash'] and local['frames'] == 254
    assert all(sha(ROOT / p) == h for p, h in local['guarded'].items())
    inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/simultaneous-deaths').glob('*.json')}
    assert len(inputs) == len(local['scenarios']) == 9
    assert {r['scenario'] + '.json' for r in local['scenarios']} == set(inputs)
    for row in local['scenarios']:
        assert sha(ROOT / row['input']) == row['input_sha256'] == inputs[row['scenario'] + '.json']
        assert sha(ROOT / row['recording']) == row['recording_sha256']
        assert all(sha(ROOT / p['path']) == p['sha256'] for p in row['perspectives'])

    comparison_path = ROOT / 'artifacts/simultaneous-deaths-comparison/second/comparison.json'
    comparison = json.loads(comparison_path.read_text())
    assert comparison['exact_in_both'] == len(comparison['cases']) == 9
    assert {r['scenario'] + '.json' for r in comparison['cases']} == set(inputs)
    assert comparison['local_baseline'] == str(local_path.relative_to(ROOT)) and comparison['local_baseline_sha256'] == sha(local_path)
    assert comparison['engine_source_hash'] == prior['engine_source_hash'] and comparison['content_hash'] == prior['content_hash']
    assert all(sha(ROOT / p) == h for p, h in comparison['sources'].items())
    native = {engine: verify_native(engine, attempt, inputs) for engine, attempt in (('xmage', 'first'), ('forge', 'second'))}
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
            assert normalize_native_projection(result['projection']) == expected
            check_diagnostics(record, result['native_diagnostics'], engine)
    commands = json.loads((ROOT / 'artifacts/simultaneous-deaths-validation/commands.json').read_text())
    local_commands = json.loads((ROOT / 'artifacts/simultaneous-deaths-local/commands.json').read_text())
    assert len(commands) == len(local_commands) == 3
    assert all(c['exit_code'] == 0 and sha(ROOT / c['log']) == c['sha256'] for c in commands + local_commands)
    assert 'Ran 227 tests' in (ROOT / commands[-1]['log']).read_text()
    assert '\nOK\n' in (ROOT / commands[-1]['log']).read_text()
    assert 'test result: ok. 1 passed; 0 failed;' in (ROOT / local_commands[0]['log']).read_text()
    prompt_path = ROOT / 'artifacts/simultaneous-deaths-local/prompt-queries.json'
    prompts = json.loads(prompt_path.read_text())
    prompt_command = json.loads((ROOT / 'artifacts/simultaneous-deaths-local/prompt-command.json').read_text())
    helper = ROOT / 'artifacts/simultaneous-deaths-local/simultaneous_deaths_prompts'
    assert prompt_command['exit_code'] == 0 and sha(helper) == prompt_command['helper_sha256']
    assert json.loads(subprocess.check_output([str(helper), 'fixtures/simultaneous-deaths'], cwd=ROOT)) == prompts
    assert len(prompts['queries']) == 9 and prompts['engine_source_hash'] == prior['engine_source_hash']
    assert prompts['content_hash'] == prior['content_hash']
    design = json.loads((ROOT / 'artifacts/simultaneous-deaths-design/implementation.json').read_text())
    assert all(sha(ROOT / p) == h for p, h in design['sources'].items())
    matrix = json.loads((ROOT / 'data/card-matrix.json').read_text())
    assert len(matrix['cards']) == 1309 and sum(c['mechanic_review'] == 'reviewed' for c in matrix['cards']) == 66
    assert len(matrix['referenced_metadata_only']) == 119 and not matrix['whole_card_support_certified']

    previous_path = ROOT / prior['combined_native_report']
    previous = json.loads(previous_path.read_text())
    assert previous['engine_source_hash'] == prior['engine_source_hash'] and previous['content_hash'] == prior['content_hash']
    combined = list(previous['scenarios'])
    assert len(combined) == 261 and sum(all(r['matches'].values()) for r in combined) == 246
    for row in combined:
        assert sha(ROOT / row['path']) == row['sha256']
    for row in comparison['cases']:
        combined.append({'family': 'simultaneous-deaths', 'scenario': row['scenario'], 'path': row['rust_recording'],
                         'sha256': row['rust_recording_sha256'], 'equal': True, 'matches': row['matches'], 'differences': row['differences']})
    assert len(combined) == 270 and sum(all(r['matches'].values()) for r in combined) == 255
    combined_path = ROOT / 'artifacts/simultaneous-deaths-combined-native.json'
    save(combined_path, {'scope': '261 prior trajectories retained, plus nine exact normalized simultaneous-death scenarios',
                        'schema': 35, 'engine_source_hash': prior['engine_source_hash'], 'content_hash': prior['content_hash'],
                        'prior_native_baseline': bound(previous_path), 'new_comparison': bound(comparison_path),
                        'scenarios': combined, 'total': 270, 'exact_in_both': 255, 'explicit_discrepancy_scenarios': 15,
                        'full_goal_complete': False, 'whole_card_or_deck_certified': False})

    paths = set((ROOT / 'tools').glob('*simultaneous_deaths*.py'))
    paths.update((ROOT / 'tools/adapters').glob('*/MagicAiSimultaneousDeathsAdapterTest.java'))
    paths.update((ROOT / 'fixtures/simultaneous-deaths').glob('*.json'))
    paths.update(ROOT / p for p in ('tools/compare_damage_scenarios.py', 'tools/pashalik_projection.py', 'docs/STATUS.md', 'data/card-matrix.json', 'data/card-mechanic-reviews.json',
                                   'data/references/simultaneous-deaths-fixtures.json', 'crates/mtg-runner/tests/common/simultaneous_deaths.rs',
                                   'crates/mtg-runner/tests/simultaneous_deaths.rs', 'crates/mtg-runner/examples/simultaneous_deaths_fixtures.rs', 'crates/mtg-runner/examples/simultaneous_deaths_prompts.rs'))
    archive = ROOT / 'artifacts/checkpoint-archives/simultaneous-deaths'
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
    for path in (ROOT / 'artifacts').glob('simultaneous-deaths*'):
        if path.is_file():
            evidence.add(path)
        else:
            evidence.update(p for p in path.rglob('*') if p.is_file())
    receipt = {'verified_at_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(), 'scope': __doc__.strip(),
               'rules_schema': 35, 'engine_source_hash': prior['engine_source_hash'], 'content_hash': prior['content_hash'],
               'runtime_sources': sources, 'runtime_unchanged_from': bound(prior_path), 'local_verification': bound(local_path),
               'comparison': bound(comparison_path), 'combined_native_report': str(combined_path.relative_to(ROOT)),
               'combined_counts': {'total': 270, 'exact_in_both': 255, 'explicit_discrepancies': 15},
               'validation': {'prior_workspace_all_features_tests': 531, 'new_rust_integration_tests': 1, 'python_tests': 227,
                              'native_tests': {'xmage': 9, 'forge': 9}, 'divided_damage_and_replacement_callbacks_verified': True,
                              'new_desktop_perspectives': 254, 'prior_strict_clippy_format_and_gui_build_retained': True},
               'native_source_integrity': clean, 'baseline_preservation': {'entries_verified': len(prior['evidence']), 'changed_originals_preserved': preserved},
               'checkpoint_archive': bound(manifest_path), 'evidence': {str(p.relative_to(ROOT)): sha(p) for p in sorted(evidence)},
               'full_goal_complete': False, 'whole_card_or_deck_certified': False,
               'next': ['Departing replacement sources: implement batch destruction/hybrid mana and translate Fracturing Gust tests.',
                        'Dauthi void counters and exile-play permission.',
                        'Remaining upstream mill-watcher/other interaction translations and full M1–M7 acceptance.']}
    save(ROOT / 'artifacts/simultaneous-deaths-evidence.json', receipt)
    assert all(sha(ROOT / p) == h for p, h in receipt['evidence'].items())
    print(f"Sealed {len(receipt['evidence'])} evidence files: 270 scenarios, 255 exact, 15 retained discrepancies")


if __name__ == '__main__':
    main()
