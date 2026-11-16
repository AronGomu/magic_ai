"""Seal locally validated radiation while retaining every prior native trajectory."""
import datetime
import json
import re
import shutil
import subprocess
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes


def read(p):
    return json.loads(p.read_text())


def save(p, value):
    p.parent.mkdir(parents=True, exist_ok=True)
    with p.open('x') as f:
        json.dump(value, f, indent=2)
        f.write('\n')


def bound(p):
    return {'path': str(p.relative_to(ROOT)), 'sha256': sha(p)}


def main():
    out = ROOT / 'artifacts/radiation-local-evidence.json'
    archive = ROOT / 'artifacts/checkpoint-archives/radiation-local'
    assert not out.exists() and not archive.exists()
    sources = source_hashes()
    upgrade_path = ROOT / 'artifacts/radiation-upgrade-regression/first/verification.json'
    views_path = ROOT / 'artifacts/radiation-views/verification.json'
    upgrade, views = read(upgrade_path), read(views_path)
    assert sources == upgrade['sources'] == views['sources']
    assert len(upgrade['scenarios']) == 313 and len(upgrade['commands']) == 628
    assert (upgrade['featured_match']['games'], upgrade['featured_match']['game_checkpoints']) == (3,1819)
    assert len(views['scenarios']) == 8
    assert views['frames'] == sum(2*r['checkpoints'] for r in views['scenarios'])
    for context in (upgrade, views):
        assert all(sha(ROOT/p) == h for p,h in context['guarded'].items())
    for row in upgrade['commands']:
        assert row['exit_code'] == 0 and sha(ROOT/row['log']) == row['sha256']
    for row in upgrade['scenarios']:
        assert sha(ROOT/row['path']) == row['sha256']
        assert sha(ROOT/row['previous']) == row['previous_sha256']
    assert sha(ROOT/upgrade['featured_match']['path']) == upgrade['featured_match']['sha256']
    for row in views['scenarios']:
        assert sha(ROOT/row['input']) == row['input_sha256']
        assert sha(ROOT/row['recording']) == row['recording_sha256']
        assert all(sha(ROOT/p['path']) == p['sha256'] for p in row['perspectives'])
    checks = read(ROOT/'artifacts/radiation-local/commands.json')
    for row in checks:
        assert sha(ROOT/row['log']) == row['sha256']
        assert row['exit_code'] == row.get('expected_exit_code', 0)
    rust = (ROOT/'artifacts/radiation-local/workspace-first.log').read_text()
    rust_tests = sum(map(int, re.findall(r'test result: ok\. (\d+) passed', rust)))
    assert rust_tests == 606 and 'FAILED' not in rust
    python = (ROOT/'artifacts/radiation-local/python-first.log').read_text()
    assert 'Ran 289 tests' in python and '\nOK\n' in python
    binaries = ROOT/'artifacts/radiation-verified-binaries'
    manifest = read(binaries/'manifest.json')
    assert len(manifest) == 6 and all(sha(binaries/p) == h for p,h in manifest.items())
    hashes = json.loads(subprocess.check_output([str(binaries/'radiation_content_hashes')], cwd=ROOT))
    assert hashes == upgrade['content_hashes'] == views['hashes']
    prior_path = ROOT/'artifacts/mill-watchers-native-evidence.json'
    prior = read(prior_path)
    before_path = ROOT/'artifacts/checkpoint-archives/before-radiation/manifest.json'
    before = read(before_path)
    assert all(sha(ROOT/v['path']) == v['sha256'] for v in before.values())
    preserved = {}
    for path, h in prior['evidence'].items():
        if sha(ROOT/path) != h:
            assert before[path]['sha256'] == h and sha(ROOT/before[path]['path']) == h, path
            preserved[path] = before[path]
    native = {}
    for engine, pin in read(ROOT/'data/reference-engines.json').items():
        if engine not in ('xmage','forge'): continue
        repo = ROOT/'.tmp/references'/engine
        assert subprocess.check_output(['git','rev-parse','HEAD'], cwd=repo, text=True).strip() == pin['revision']
        assert not subprocess.check_output(['git','diff','--name-only','HEAD'], cwd=repo)
        native[engine] = {'revision':pin['revision'], 'tracked_sources_unchanged':True}
    previous = read(ROOT/prior['combined_native_report'])
    rows = []
    for row,new in zip(previous['scenarios'], upgrade['scenarios']):
        assert (row['family'],row['scenario']) == (new['family'],new['scenario'])
        assert (row['path'],row['sha256']) == (new['previous'],new['previous_sha256'])
        rows.append({**row, 'path':new['path'], 'sha256':new['sha256'],
                     'previous_native_basis':row['path'], 'previous_native_basis_sha256':row['sha256']})
    combined = ROOT/'artifacts/radiation-combined-native.json'
    save(combined, {'scope':'313 previous native trajectories preserved exactly across schema 39/40. No new radiation native comparisons.',
                   'schema':40, 'engine_source_hash':hashes['engine'], 'content_hash':hashes['turns'],
                   'prior_native_baseline':bound(ROOT/prior['combined_native_report']), 'upgrade':bound(upgrade_path),
                   'scenarios':rows, 'exact_in_both':previous['exact_in_both'], 'explicit_discrepancies':previous['explicit_discrepancies'],
                   'separate_chooser_finding':previous['separate_chooser_finding'], 'full_goal_complete':False, 'whole_card_or_deck_certified':False})
    reference = ROOT/'data/references/radiation-fixtures.json'
    fixture = ROOT/'fixtures/radiation/radroachDamage.json'
    case = read(fixture)
    assert case['source']['method'] == 'test_Damage'
    save(reference, {'scope':'One local translation of the already verified original Radroach damage test and seven local radiation boundaries. Shared native comparison pending.',
                     'original_test_receipt':bound(ROOT/'artifacts/mill-combat-reference-original/xmage/receipt.json'),
                     'original_fixture':bound(fixture), 'inspection':bound(ROOT/'artifacts/radiation-inspection/inspection.json'),
                     'local_scenarios':[{'name':r['scenario'], 'fixture':bound(ROOT/r['input']), 'recording':bound(ROOT/r['recording'])} for r in views['scenarios']],
                     'native_comparison_complete':False, 'whole_card_or_deck_certified':False})
    paths = sorted((ROOT/'crates').rglob('*.rs')) + sorted((ROOT/'crates').rglob('Cargo.toml'))
    paths += [ROOT/'Cargo.toml', ROOT/'Cargo.lock', ROOT/'docs/STATUS.md', reference, ROOT/'tools/test_revolt_upgrade.py']
    archived = {}
    for path in paths:
        dest = archive/path.relative_to(ROOT)
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(path,dest)
        archived[str(path.relative_to(ROOT))] = bound(dest)
    save(archive/'manifest.json', archived)
    files = {ROOT/p for p in prior['evidence'] if p not in preserved}
    files.update(ROOT/v['path'] for v in preserved.values())
    files.update([prior_path, before_path, combined, upgrade_path, views_path, reference, ROOT/'docs/STATUS.md', Path(__file__).resolve()])
    files.update(ROOT/p for p in sources)
    files.update(paths)
    for pattern in ('artifacts/radiation-*', 'fixtures/radiation', 'artifacts/checkpoint-archives/before-radiation', 'artifacts/checkpoint-archives/radiation-local'):
        for path in ROOT.glob(pattern):
            files.update(p for p in path.rglob('*') if p.is_file()) if path.is_dir() else files.add(path)
    files.update(ROOT.glob('tools/*radiation*.py'))
    report = {'verified_at_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(), 'scope':__doc__.strip(),
              'schema':40, 'engine_source_hash':hashes['engine'], 'content_hash':hashes['turns'], 'runtime_sources':sources,
              'local_verification':bound(views_path), 'preservation_audit':bound(upgrade_path),
              'combined_native_report':str(combined.relative_to(ROOT)),
              'rust_tests':rust_tests, 'python_tests':289, 'ordinary_perspectives':views['frames'],
              'native_source_integrity':native, 'checkpoint_archive':bound(archive/'manifest.json'),
              'baseline_preservation':{'baseline':bound(prior_path), 'files_verified':len(prior['evidence']), 'changed_paths_archived':preserved},
              'validation':checks, 'evidence':{str(p.relative_to(ROOT)):sha(p) for p in sorted(files)},
              'new_native_comparison_complete':False, 'full_goal_complete':False, 'whole_card_or_deck_certified':False,
              'next':['Compare the eight radiation cases against the pinned native engines.', 'Implement remaining Zulaport/devour translations and complete the M1–M7 contract.']}
    save(out,report)
    assert all(sha(ROOT/p)==h for p,h in report['evidence'].items())
    print(f'Sealed {len(files)} files; {rust_tests} Rust tests; 289 Python tests; 313 prior native trajectories; eight local radiation cases')


if __name__ == '__main__':
    main()
