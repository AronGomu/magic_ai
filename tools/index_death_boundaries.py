"""Seal local control/death acceptance and original reference inspection evidence."""
import datetime
import json
import shutil
from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes
from verify_death_boundary_references import verify
from verify_graveyard_replacement_references import verify as verify_prior


def save(path, value):
    with path.open('x') as f:
        json.dump(value, f, indent=2)
        f.write('\n')


def bound(path):
    return {'path': str(path.relative_to(ROOT)), 'sha256': sha(path)}


def main():
    baseline_path = ROOT / 'artifacts/supplier-native-evidence.json'
    baseline = json.loads(baseline_path.read_text())
    assert source_hashes() == baseline['runtime_sources']
    before_path = ROOT / 'artifacts/checkpoint-archives/before-death-boundaries/manifest.json'
    before = json.loads(before_path.read_text())['files']
    preserved = {}
    for path, digest in baseline['evidence'].items():
        if sha(ROOT / path) != digest:
            assert path in before and before[path]['sha256'] == digest
            assert sha(ROOT / before[path]['archive']) == digest
            preserved[path] = before[path]
    assert set(preserved) == {'docs/STATUS.md'}
    local_path = ROOT / 'artifacts/supplier-control-views/verification.json'
    local = json.loads(local_path.read_text())
    assert local['sources'] == baseline['runtime_sources']
    assert local['hashes']['engine'] == baseline['engine_source_hash']
    assert local['hashes']['turns'] == baseline['content_hash']
    assert local['frames'] == 120 and local['trigger_target_perspectives'] == 8
    assert local['replacement_choice_perspectives'] == local['discard_choice_perspectives'] == 0
    assert len(local['scenarios']) == 4
    assert all(sha(ROOT / p) == h for p, h in local['guarded'].items())
    assert {r['scenario'] for r in local['scenarios']} == {p.stem for p in (ROOT / 'fixtures/supplier-control').glob('*.json')}
    for row in local['scenarios']:
        assert sha(ROOT / row['input']) == row['input_sha256']
        record_path = ROOT / row['recording']
        assert sha(record_path) == row['recording_sha256']
        assert record_path.read_bytes() == (record_path.parent / 'repeat.json').read_bytes()
        record = json.loads(record_path.read_text())
        assert record['schema'] == 34 and record['engine_source_hash'] == baseline['engine_source_hash']
        assert record['content_hash'] == baseline['content_hash']
        assert len(record['checkpoints']) == row['checkpoints']
        expected = {(i, p) for i in range(row['checkpoints']) for p in ('one', 'two')}
        assert len(row['perspectives']) == len(expected)
        assert {(p['checkpoint'], p['player']) for p in row['perspectives']} == expected
        for p in row['perspectives']:
            assert sha(ROOT / p['path']) == p['sha256']
            frame = json.loads((ROOT / p['path']).read_text())
            seat = ('one', 'two').index(p['player'])
            assert frame['verified'] and frame['inspection'] is None
            assert frame['frame']['content']['Game']['observation'] == record['checkpoints'][p['checkpoint']]['observations'][seat]
    commands = json.loads((ROOT / 'artifacts/supplier-control-local/validation-commands.json').read_text())
    assert len(commands) == 4 and all(c['exit_code'] == 0 for c in commands)
    rust_log = (ROOT / commands[1]['log']).read_text()
    for count in (3, 7, 2):
        assert f'test result: ok. {count} passed; 0 failed;' in rust_log
    python = json.loads((ROOT / 'artifacts/supplier-control-local/python-command.json').read_text())
    assert python['exit_code'] == 0
    python_log = (ROOT / python['log']).read_text()
    assert 'Ran 209 tests' in python_log and '\nOK\n' in python_log
    assert verify() == {'xmage': 5, 'forge': 0}
    assert verify_prior() == {'xmage': 21, 'forge': 2}
    design_path = ROOT / 'artifacts/death-boundary-design/inspection.json'
    design = json.loads(design_path.read_text())
    assert all(sha(ROOT / p) == h for p, h in design['sources'].items())
    for row in design['searches'].values():
        assert sha(ROOT / row['path']) == row['sha256']
    assert not design['runtime_changed'] and design['shared_native_cases_added'] == 0
    combined = json.loads((ROOT / baseline['combined_native_report']).read_text())
    assert combined['total'] == 242 and combined['exact_in_both'] == 230
    assert combined['explicit_discrepancy_scenarios'] == 12

    paths = set(ROOT / p for p in [
        'docs/STATUS.md', 'crates/mtg-runner/tests/common/supplier_control.rs',
        'crates/mtg-runner/tests/supplier_control.rs', 'crates/mtg-runner/examples/supplier_control_fixtures.rs',
        'tools/verify_supplier_control_local.py', 'tools/run_death_boundary_references.py',
        'tools/verify_death_boundary_references.py', 'tools/test_death_boundary_references.py',
        'tools/inspect_death_boundaries.py', 'tools/index_death_boundaries.py',
    ])
    paths.update((ROOT / 'fixtures/supplier-control').glob('*.json'))
    archive = ROOT / 'artifacts/checkpoint-archives/death-boundaries'
    archive.mkdir(exist_ok=False)
    manifest = {}
    for path in sorted(paths):
        target = archive / path.relative_to(ROOT)
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(path, target)
        assert sha(path) == sha(target)
        manifest[str(path.relative_to(ROOT))] = bound(target)
    save(archive / 'manifest.json', manifest)
    for folder in ['artifacts/supplier-control-local', 'artifacts/supplier-control-views',
                   'artifacts/death-boundary-reference-original', 'artifacts/death-boundary-design']:
        paths.update(p for p in (ROOT / folder).rglob('*') if p.is_file())
    paths.add(archive / 'manifest.json')
    paths.add(before_path)
    report = {
        'verified_at_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
        'scope': __doc__.strip(), 'rules_schema': 34,
        'engine_source_hash': baseline['engine_source_hash'], 'content_hash': baseline['content_hash'],
        'runtime_sources': baseline['runtime_sources'], 'runtime_unchanged_from': bound(baseline_path),
        'baseline_preservation': {'entries': len(baseline['evidence']), 'archived_changed_metadata': preserved},
        'local_verification': bound(local_path), 'reference_inspection': bound(design_path),
        'validation': {'rust_tests': 12, 'new_rust_tests': 2, 'python_tests': 209,
                       'strict_clippy': True, 'workspace_format': True, 'new_original_xmage_methods': 5,
                       'prior_original_gust_method_reused': True},
        'combined_native_report': baseline['combined_native_report'],
        'combined_counts': {'total': 242, 'exact_in_both': 230, 'explicit_discrepancy_scenarios': 12},
        'new_local_cases': 4, 'new_shared_native_cases': 0,
        'checkpoint_archive': bound(archive / 'manifest.json'),
        'evidence': {str(p.relative_to(ROOT)): sha(p) for p in sorted(paths)},
        'full_goal_complete': False, 'whole_card_or_deck_certified': False,
        'next': [
            'Compare the four control-exchange Supplier cases in both native engines.',
            'Implement Pashalik Mons with its actual filtered death trigger and mana-plus-Goblin-sacrifice activation.',
            'Shared token/death-watcher and simultaneous departing replacement-source cases, Dauthi permissions, remaining upstream interactions and M1–M7 gates.',
        ],
    }
    save(ROOT / 'artifacts/death-boundaries-evidence.json', report)
    print(f"Sealed {len(paths)} evidence files; runtime unchanged; 4 local cases, 120 views, 5 new original methods")


if __name__ == '__main__':
    main()
