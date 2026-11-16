"""Seal bounded local Dauthi evidence without claiming a new native comparison."""
import json
import re
import shutil
import subprocess
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes
from verify_dauthi_original import verify as verify_original


def read(path):
    return json.loads(path.read_text())


def save(path, value):
    with path.open('x') as f:
        json.dump(value, f, indent=2)
        f.write('\n')


def main():
    output = ROOT / 'artifacts/dauthi-local-evidence.json'
    archive = ROOT / 'artifacts/checkpoint-archives/dauthi-local'
    assert not output.exists() and not archive.exists()
    sources = source_hashes()
    upgrade_path = ROOT / 'artifacts/dauthi-upgrade-regression/first/verification.json'
    views_path = ROOT / 'artifacts/dauthi-views/verification.json'
    upgrade, views = read(upgrade_path), read(views_path)
    assert sources == upgrade['sources'] == views['sources']
    assert len(upgrade['scenarios']) == 289 and len(upgrade['commands']) == 294
    assert upgrade['featured_match']['games'] == 3 and upgrade['featured_match']['game_checkpoints'] == 1819
    assert len(views['scenarios']) == 3 and views['frames'] == 88
    for context in (upgrade, views):
        assert all(sha(ROOT / p) == digest for p, digest in context['guarded'].items())
    for row in upgrade['commands']:
        assert row['exit_code'] == 0 and sha(ROOT / row['log']) == row['sha256']
    for row in upgrade['scenarios']:
        assert sha(ROOT / row['path']) == row['sha256']
        assert sha(ROOT / row['previous']) == row['previous_sha256']
    assert sha(ROOT / upgrade['featured_match']['path']) == upgrade['featured_match']['sha256']
    for row in views['scenarios']:
        assert sha(ROOT / row['input']) == row['input_sha256']
        assert sha(ROOT / row['recording']) == row['recording_sha256']
        assert all(sha(ROOT / p['path']) == p['sha256'] for p in row['perspectives'])
    original = verify_original()
    checks = read(ROOT / 'artifacts/dauthi-local/commands.json')
    for row in checks:
        assert sha(ROOT / row['log']) == row['sha256']
        assert row['exit_code'] == (1 if row['log'].endswith('/python-first.log') else 0)
    rust_log = (ROOT / 'artifacts/dauthi-local/workspace-first.log').read_text()
    assert sum(map(int, re.findall(r'test result: ok\. (\d+) passed', rust_log))) == 577
    assert 'FAILED' not in rust_log
    python_log = (ROOT / 'artifacts/dauthi-local/python-second.log').read_text()
    assert 'Ran 246 tests' in python_log and '\nOK\n' in python_log
    binaries = ROOT / 'artifacts/dauthi-verified-binaries'
    binary_hashes = read(binaries / 'manifest.json')
    assert len(binary_hashes) == 7 and all(sha(binaries / p) == h for p, h in binary_hashes.items())
    hashes = json.loads(subprocess.check_output([str(binaries / 'dauthi_content_hashes')], cwd=ROOT))
    assert hashes == upgrade['content_hashes'] == views['hashes']
    prior_path = ROOT / 'artifacts/witch-phase-evidence.json'
    prior = read(prior_path)
    before = ROOT / 'artifacts/checkpoint-archives/before-dauthi'
    old_sources = read(before / 'manifest.json')['files']
    assert all(sha(before / p) == h for p, h in old_sources.items())
    preserved = {}
    for path, digest in prior['evidence'].items():
        if sha(ROOT / path) != digest:
            assert old_sources[path] == digest and sha(before / path) == digest, path
            preserved[path] = {'path': str((before / path).relative_to(ROOT)), 'sha256': digest}
    rejections = read(ROOT / 'artifacts/dauthi-audit-rejections/verification.json')
    assert (rejections['valid_runs'], rejections['tampered_inputs_rejected']) == (1, 5)
    for row in rejections['commands']:
        assert sha(ROOT / row['input']) == row['input_sha256']
        assert sha(ROOT / row['log']) == row['log_sha256']
        assert row['output_created'] == (row['name'] == 'valid')
    clean = {}
    for engine, revision in [('xmage', '688ee53a9a2dc4646bf0588cd900f2ab91ca45e8'), ('forge', '75a77f431f84c32dda05c43a44980acbaef872f0')]:
        repo = ROOT / '.tmp/references' / engine
        assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=repo, text=True).strip() == revision
        assert not subprocess.check_output(['git', 'diff', '--name-only', 'HEAD'], cwd=repo)
        clean[engine] = {'revision': revision, 'tracked_sources_unchanged': True}
    paths = [ROOT / p for p in sources]
    paths += list((ROOT / 'crates').rglob('*.rs'))
    paths += [ROOT / 'docs/STATUS.md', ROOT / 'docs/SCENARIOS.md', ROOT / 'docs/PLAN_2026_11_14_rust_mtg.md',
              ROOT / 'data/references/dauthi-fixtures.json', ROOT / 'tools/test_revolt_upgrade.py']
    paths += [p for p in (ROOT / 'tools').glob('*dauthi*.py')]
    paths = sorted(set(paths))
    archive.mkdir()
    archived = {}
    for path in paths:
        relative = path.relative_to(ROOT)
        dest = archive / relative
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(path, dest)
        archived[str(relative)] = sha(dest)
    save(archive / 'manifest.json', {'files': archived})
    evidence_paths = paths + [prior_path, before / 'manifest.json']
    for directory in ['artifacts/dauthi-local', 'artifacts/dauthi-reference-original', 'artifacts/dauthi-design',
                      'artifacts/dauthi-verified-binaries', 'artifacts/dauthi-upgrade-regression', 'artifacts/dauthi-views',
                      'artifacts/dauthi-audit-rejections', 'artifacts/dauthi-audit-preflight', 'fixtures/dauthi',
                      'artifacts/checkpoint-archives/dauthi-local', 'artifacts/checkpoint-archives/before-dauthi',
                      'artifacts/checkpoint-archives/dauthi-resume-unvalidated']:
        evidence_paths += [p for p in (ROOT / directory).rglob('*') if p.is_file()]
    evidence = {str(p.relative_to(ROOT)): sha(p) for p in sorted(set(evidence_paths))}
    assert source_hashes() == sources
    save(output, {'scope': __doc__.strip(), 'schema': 38, 'engine_source_hash': hashes['engine'], 'content_hash': hashes['turns'],
                  'runtime_sources': sources, 'frozen_binaries': binary_hashes, 'validation_commands': checks,
                  'rust_tests_passed': 577, 'python_tests_passed': 246, 'original_reference_tests': original,
                  'prior_trajectory_count': 289, 'autonomous_games': 3, 'autonomous_checkpoints': 1819,
                  'ordinary_player_perspectives': 88, 'new_native_comparison_count': 0,
                  'retained_native_inventory': {'scenarios': 289, 'exact_in_both': 274, 'discrepancies': 15,
                                                'path': prior['combined_native_report']},
                  'reference_sources': clean, 'preserved_prior_evidence': preserved,
                  'historical_upgrade_report': str(upgrade_path.relative_to(ROOT)),
                  'local_replay_report': str(views_path.relative_to(ROOT)), 'evidence': evidence,
                  'next': 'Dauthi native adapters and differential comparisons, including the mandatory-choice boundary',
                  'native_comparison_complete': False, 'whole_card_or_deck_certified': False, 'full_goal_complete': False})
    print(f'Sealed {len(evidence)} evidence files; 577 Rust / 246 Python tests; native Dauthi comparisons remain pending')


if __name__ == '__main__':
    main()
