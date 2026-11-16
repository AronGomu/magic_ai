"""Seal local mill watchers; preserve native evidence without claiming new comparisons."""
import datetime
import json
import re
import shutil
import subprocess
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes
from verify_pending_references import verify as verify_original


def read(p): return json.loads(p.read_text())
def save(p, v):
    p.parent.mkdir(parents=True, exist_ok=True)
    with p.open('x') as f:
        json.dump(v, f, indent=2)
        f.write('\n')
def bound(p): return {'path':str(p.relative_to(ROOT)), 'sha256':sha(p)}


def main():
    out=ROOT/'artifacts/mill-watchers-local-evidence.json'
    archive=ROOT/'artifacts/checkpoint-archives/mill-watchers-local'
    assert not out.exists() and not archive.exists()
    sources=source_hashes()
    upgrade_path=ROOT/'artifacts/mill-watchers-upgrade-regression/first/verification.json'
    views_path=ROOT/'artifacts/mill-watchers-views/verification.json'
    upgrade,views=read(upgrade_path),read(views_path)
    assert sources==upgrade['sources']==views['sources']
    assert len(upgrade['scenarios'])==305 and len(upgrade['commands'])==612
    assert (upgrade['featured_match']['games'],upgrade['featured_match']['game_checkpoints'])==(3,1819)
    assert len(views['scenarios'])==8
    assert views['frames']==sum(2*r['checkpoints'] for r in views['scenarios'])
    for context in (upgrade,views):
        assert all(sha(ROOT/p)==h for p,h in context['guarded'].items())
    for row in upgrade['commands']:
        assert row['exit_code']==0 and sha(ROOT/row['log'])==row['sha256']
    for row in upgrade['scenarios']:
        assert sha(ROOT/row['path'])==row['sha256']
        assert sha(ROOT/row['previous'])==row['previous_sha256']
    assert sha(ROOT/upgrade['featured_match']['path'])==upgrade['featured_match']['sha256']
    for row in views['scenarios']:
        assert sha(ROOT/row['input'])==row['input_sha256']
        assert sha(ROOT/row['recording'])==row['recording_sha256']
        assert all(sha(ROOT/p['path'])==p['sha256'] for p in row['perspectives'])
    checks=read(ROOT/'artifacts/mill-watchers-local/commands.json')
    for row in checks:
        assert sha(ROOT/row['log'])==row['sha256']
        assert row['exit_code']==row.get('expected_exit_code',0)
    rust=(ROOT/'artifacts/mill-watchers-local/workspace-third.log').read_text()
    rust_tests=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',rust)))
    assert rust_tests==592 and 'FAILED' not in rust
    python=(ROOT/'artifacts/mill-watchers-local/python-first.log').read_text()
    assert 'Ran 276 tests' in python and '\nOK\n' in python
    binaries=ROOT/'artifacts/mill-watchers-verified-binaries'
    manifest=read(binaries/'manifest.json')
    assert len(manifest)==6 and all(sha(binaries/p)==h for p,h in manifest.items())
    hashes=json.loads(subprocess.check_output([str(binaries/'mill_watchers_content_hashes')],cwd=ROOT))
    assert hashes==upgrade['content_hashes']==views['hashes']
    original=verify_original()
    assert len(original['pending_cases'])==7
    mappings={('GlowingOneTest','test_MillSelf'):'glowingMillSelf',('GlowingOneTest','test_MillOpponent'):'glowingMillOpponent',
              ('InfestingRadroachTest','test_MillSelf'):'radroachMillSelf',('InfestingRadroachTest','test_MillOpponent'):'radroachMillOpponent'}
    dispositions=[]
    for row in original['pending_cases']:
        row=dict(row)
        name=mappings.get((row['class'].rsplit('.',1)[-1],row['method']))
        if name:
            fixture=ROOT/'fixtures/mill-watchers'/f'{name}.json'
            case=read(fixture)
            assert case['source']['method']==row['method'] and case['source']['file'].endswith(row['class'].split('.')[-1]+'.java')
            row['rust_translation']='locally verified; shared native comparison pending'
            row['fixture']=bound(fixture)
            row['local_recording']=bound(ROOT/next(r['recording'] for r in views['scenarios'] if r['scenario']==name))
        dispositions.append(row)
    reference=ROOT/'data/references/mill-watchers-fixtures.json'
    save(reference,{'scope':'Four local upstream mill translations plus four local boundaries. Radiation, native comparison and whole-card qualification remain pending.',
                    'original_test_evidence':bound(ROOT/'artifacts/mill-watchers-inspection/original-tests.json'),
                    'original_cases':dispositions,'local_scenarios':[{'name':r['scenario'],'fixture':bound(ROOT/r['input']),'recording':bound(ROOT/r['recording'])} for r in views['scenarios']],
                    'whole_card_or_deck_certified':False})
    prior_path=ROOT/'artifacts/dauthi-review-evidence.json'
    prior=read(prior_path)
    before_path=ROOT/'artifacts/checkpoint-archives/before-mill-watchers/manifest.json'
    before=read(before_path)
    assert all(sha(ROOT/v['path'])==v['sha256'] for v in before.values())
    preserved={}
    for path,h in prior['evidence'].items():
        if sha(ROOT/path)!=h:
            assert before[path]['sha256']==h and sha(ROOT/before[path]['path'])==h,path
            preserved[path]=before[path]
    native={}
    for engine,pin in read(ROOT/'data/reference-engines.json').items():
        if engine not in ('xmage','forge'): continue
        repo=ROOT/'.tmp/references'/engine
        assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=repo,text=True).strip()==pin['revision']
        assert not subprocess.check_output(['git','diff','--name-only','HEAD'],cwd=repo)
        native[engine]={'revision':pin['revision'],'tracked_sources_unchanged':True}
    prior_native=read(ROOT/prior['combined_native_report'])
    rows=[]
    for row,new in zip(prior_native['scenarios'],upgrade['scenarios']):
        assert (row['family'],row['scenario'])==(new['family'],new['scenario'])
        assert (row['path'],row['sha256'])==(new['previous'],new['previous_sha256'])
        rows.append({**row,'path':new['path'],'sha256':new['sha256'],
                     'previous_native_basis':row['path'],'previous_native_basis_sha256':row['sha256']})
    combined=ROOT/'artifacts/mill-watchers-combined-native.json'
    save(combined,{'scope':'305 prior native scenarios preserved by exact schema-38/39 trajectory comparison; no new native mill comparisons.',
                   'schema':39,'engine_source_hash':hashes['engine'],'content_hash':hashes['turns'],
                   'prior_native_baseline':bound(ROOT/prior['combined_native_report']),'upgrade':bound(upgrade_path),
                   'scenarios':rows,'exact_in_both':prior_native['exact_in_both'],'explicit_discrepancies':prior_native['explicit_discrepancies'],
                   'separate_chooser_finding':prior_native['separate_chooser_finding'],'full_goal_complete':False,'whole_card_or_deck_certified':False})
    paths={ROOT/p for p in sources}|set((ROOT/'crates').rglob('*.rs'))|set((ROOT/'tools').glob('*mill_watchers*.py'))
    paths|={ROOT/'tools/test_revolt_upgrade.py',ROOT/'docs/STATUS.md',reference}
    archive.mkdir()
    archived={}
    for p in sorted(paths):
        dest=archive/p.relative_to(ROOT);dest.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(p,dest)
        assert sha(dest)==sha(p)
        archived[str(p.relative_to(ROOT))]=bound(dest)
    save(archive/'manifest.json',archived)
    files=paths|{archive/'manifest.json',prior_path,before_path,combined,upgrade_path,views_path}
    files|={ROOT/v['path'] for v in archived.values()}|{ROOT/v['path'] for v in before.values()}
    files|={ROOT/preserved.get(p,{'path':p})['path'] for p in prior['evidence']}
    for directory in ['mill-watchers-local','mill-watchers-verified-binaries','mill-watchers-upgrade-regression','mill-watchers-views']:
        files|={p for p in (ROOT/'artifacts'/directory).rglob('*') if p.is_file()}
    files|=set((ROOT/'fixtures/mill-watchers').glob('*.json'))
    report={'scope':__doc__,'verified_at_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),
            'schema':39,'engine_source_hash':hashes['engine'],'content_hash':hashes['turns'],'runtime_sources':sources,
            'rust_tests':rust_tests,'python_tests':276,'validation':checks,'local_scenarios':8,'ordinary_replay_perspectives':views['frames'],
            'original_translations_locally_verified':4,'new_native_comparison_count':0,'combined_native_report':str(combined.relative_to(ROOT)),
            'combined_counts':prior['combined_counts'],'separate_chooser_finding':prior['separate_chooser_finding'],
            'native_source_integrity':native,'checkpoint_archive':str((archive/'manifest.json').relative_to(ROOT)),
            'baseline_preservation':preserved,'evidence':{str(p.relative_to(ROOT)):sha(p) for p in sorted(files)},
            'whole_card_or_deck_certified':False,'full_goal_complete':False,
            'next':['Compare the mill translations and boundary scenarios with both pinned native engines.',
                    'Implement radiation/combat triggers, then Zulaport/devour; complete the M1–M7 contract.']}
    save(out,report)
    assert all(sha(ROOT/p)==h for p,h in report['evidence'].items())
    print(f'Sealed {len(files)} files; {rust_tests} Rust tests; 276 Python tests; 305 prior native trajectories; eight local mill cases')


if __name__=='__main__': main()
