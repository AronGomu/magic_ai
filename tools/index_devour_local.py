"""Seal locally validated devour while retaining every prior native trajectory."""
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
    out = ROOT / 'artifacts/devour-local-evidence.json'
    archive = ROOT / 'artifacts/checkpoint-archives/devour-local'
    assert not out.exists() and not archive.exists()
    sources = source_hashes()
    upgrade_path = ROOT / 'artifacts/devour-upgrade-regression/first/verification.json'
    views_path = ROOT / 'artifacts/devour-views/verification.json'
    upgrade, views = read(upgrade_path), read(views_path)
    assert sources == upgrade['sources'] == views['sources']
    assert len(upgrade['scenarios']) == 321 and len(upgrade['commands']) == 644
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
    checks = read(ROOT/'artifacts/devour-local/commands.json')
    for row in checks:
        assert sha(ROOT/row['log']) == row['sha256']
        assert row['exit_code'] == row.get('expected_exit_code', 0)
    rust = (ROOT/'artifacts/devour-local/workspace-first.log').read_text()
    rust_tests = sum(map(int, re.findall(r'test result: ok\. (\d+) passed', rust)))
    assert rust_tests == 620 and 'FAILED' not in rust
    python = (ROOT/'artifacts/devour-local/python-first.log').read_text()
    assert 'Ran 302 tests' in python and '\nOK\n' in python
    binaries = ROOT/'artifacts/devour-verified-binaries'
    manifest = read(binaries/'manifest.json')
    assert len(manifest) == 6 and all(sha(binaries/p) == h for p,h in manifest.items())
    hashes = json.loads(subprocess.check_output([str(binaries/'devour_content_hashes')], cwd=ROOT))
    assert hashes == upgrade['content_hashes'] == views['hashes']
    prior_path = ROOT/'artifacts/radiation-native-evidence.json'
    prior = read(prior_path)
    before_path = ROOT/'artifacts/checkpoint-archives/before-devour/manifest.json'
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
    combined = ROOT/'artifacts/devour-combined-native.json'
    save(combined, {'scope':'321 previous native trajectories preserved exactly across schema 40/41. No new devour native comparisons.',
                   'schema':41, 'engine_source_hash':hashes['engine'], 'content_hash':hashes['turns'],
                   'prior_native_baseline':bound(ROOT/prior['combined_native_report']), 'upgrade':bound(upgrade_path),
                   'scenarios':rows, 'exact_in_both':previous['exact_in_both'], 'explicit_discrepancies':previous['explicit_discrepancies'],
                   'separate_chooser_finding':previous['separate_chooser_finding'], 'full_goal_complete':False, 'whole_card_or_deck_certified':False})
    reference = ROOT/'data/references/devour-fixtures.json'
    fixture = ROOT/'fixtures/devour/zulaportDies.json'
    case = read(fixture)
    assert case['source']['method'] == 'testDiesAndControllerDamage'
    save(reference, {'scope':'Two local translations of the already verified original Zulaport tests and six local devour boundaries. Shared native comparison pending.',
                     'original_test_receipt':bound(ROOT/'artifacts/death-boundary-reference-original/xmage/receipt.json'),
                     'original_fixtures':[bound(ROOT/'fixtures/devour'/name) for name in ('zulaportDies.json','zulaportDevoured.json')], 'inspection':bound(ROOT/'artifacts/devour-inspection/inspection.json'),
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
    for pattern in ('artifacts/devour-*', 'fixtures/devour', 'artifacts/checkpoint-archives/before-devour', 'artifacts/checkpoint-archives/devour-local'):
        for path in ROOT.glob(pattern):
            files.update(p for p in path.rglob('*') if p.is_file()) if path.is_dir() else files.add(path)
    files.update(ROOT.glob('tools/*devour*.py'))
    report = {'verified_at_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(), 'scope':__doc__.strip(),
              'schema':41, 'engine_source_hash':hashes['engine'], 'content_hash':hashes['turns'], 'runtime_sources':sources,
              'local_verification':bound(views_path), 'preservation_audit':bound(upgrade_path),
              'combined_native_report':str(combined.relative_to(ROOT)),
              'rust_tests':rust_tests, 'python_tests':302, 'ordinary_perspectives':views['frames'],
              'native_source_integrity':native, 'checkpoint_archive':bound(archive/'manifest.json'),
              'baseline_preservation':{'baseline':bound(prior_path), 'files_verified':len(prior['evidence']), 'changed_paths_archived':preserved},
              'validation':checks, 'evidence':{str(p.relative_to(ROOT)):sha(p) for p in sorted(files)},
              'new_native_comparison_complete':False, 'full_goal_complete':False, 'whole_card_or_deck_certified':False,
              'next':['Compare the eight devour cases against the pinned native engines.', 'Continue remaining reference translations and the M1–M7 contract.']}
    save(out,report)
    assert all(sha(ROOT/p)==h for p,h in report['evidence'].items())
    print(f'Sealed {len(files)} files; {rust_tests} Rust tests; 302 Python tests; 321 prior native trajectories; eight local devour cases')


if __name__ == '__main__':
    main()
