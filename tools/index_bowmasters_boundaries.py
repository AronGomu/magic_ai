"""Seal the bounded turn-history and existing-Zombie-Army checkpoint."""
import datetime
import json
import re
import shutil
import subprocess
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes
from verify_bowmasters_reference import verify as verify_reference
from verify_bowmasters_boundary_upgrade import match_source_hash
from compare_bowmasters_boundaries import verify_native


def save(path, value):
    with path.open('x') as stream:
        json.dump(value,stream,indent=2);stream.write('\n')


def bound(path):
    return {'path':str(path.relative_to(ROOT)),'sha256':sha(path)}


def main():
    hashes=json.loads(subprocess.check_output([str(ROOT/'target/debug/examples/bowmasters_boundary_content_hashes')],cwd=ROOT))
    sources=source_hashes()
    prior_path=ROOT/'artifacts/bowmasters-combined-native.json';prior=json.loads(prior_path.read_text())
    audit_path=ROOT/'artifacts/bowmasters-boundaries-upgrade-regression/verification.json';audit=json.loads(audit_path.read_text())
    local_path=ROOT/'artifacts/bowmasters-boundaries-local/verification.json';local=json.loads(local_path.read_text())
    desktop_path=ROOT/'artifacts/bowmasters-boundaries-desktop-regression/verification.json';desktop=json.loads(desktop_path.read_text())
    comparison_path=ROOT/'artifacts/bowmasters-boundaries-comparison/verified/comparison.json';comparison=json.loads(comparison_path.read_text())
    frozen_path=ROOT/'artifacts/bowmasters-boundaries-verified-binaries/manifest.json';frozen=json.loads(frozen_path.read_text())
    frozen.update(json.loads((ROOT/'artifacts/bowmasters-boundaries-verified-binaries/helper-manifest.json').read_text()))
    for row in frozen.values():assert sha(ROOT/row['path'])==row['sha256']
    bindings={}
    for report in (audit,local,desktop):
        assert report['sources']==sources
        for path,digest in report['guarded'].items():
            if sha(ROOT/path)==digest:continue
            # Cargo builds with different feature sets replace target/debug.
            # The completed collectors checked stable binaries; preserve their
            # exact identities via copies made before the subsequent GUI build.
            row=frozen[path]
            assert row['sha256']==digest and sha(ROOT/row['path'])==digest
            bindings[path]=row
    assert audit['content_hashes']==local['hashes']==hashes
    assert audit['match_source_hash']==match_source_hash()
    assert len(audit['scenarios'])==208 and len(local['scenarios'])==6
    assert audit['featured_match']['game_checkpoints']==1819 and audit['featured_match']['games']==3
    assert local['frames']==366 and local['private_brainstorm_perspectives']==8 and desktop['featured_frame_count']==1830
    for row in audit['scenarios']:
        assert sha(ROOT/row['path'])==row['sha256'] and sha(ROOT/row['previous'])==row['previous_sha256']
    for row in local['scenarios']:
        assert sha(ROOT/row['recording'])==row['recording_sha256'] and sha(ROOT/row['input'])==row['input_sha256']
        for frame in row['perspectives']:assert sha(ROOT/frame['path'])==frame['sha256']
    for row in desktop['files']:assert sha(ROOT/row['path'])==row['sha256']
    assert sha(ROOT/audit['featured_match']['path'])==audit['featured_match']['sha256']
    assert comparison['exact_in_both']==6 and len(comparison['cases'])==6
    assert comparison['local_baseline_sha256']==sha(local_path)
    assert comparison['engine_source_hash']==hashes['engine'] and comparison['content_hash']==hashes['turns']
    for path,digest in comparison['sources'].items():assert sha(ROOT/path)==digest
    inputs={p.name:sha(p) for p in (ROOT/'fixtures/bowmasters-boundaries').glob('*.json')}
    for engine,attempt in [('xmage','first'),('forge','second')]:verify_native(engine,attempt,inputs)
    for row in comparison['cases']:
        assert all(row['matches'].values()) and not any(row['differences'].values())
        for label in ('rust_recording','projection'):
            assert sha(ROOT/row[label])==row[label+'_sha256']
        for value in row['native'].values():assert sha(ROOT/value['path'])==value['sha256']
    reference=verify_reference(json.loads((ROOT/'artifacts/bowmasters-reference-inspection.json').read_text()))
    validation=json.loads((ROOT/'artifacts/bowmasters-boundaries-validation-commands.json').read_text())
    assert len(validation)==5 and all(r['exit_code']==0 for r in validation)
    rust_log=(ROOT/'artifacts/bowmasters-boundaries-workspace-tests.log').read_text()
    rust_count=sum(map(int,re.findall(r'test result: ok\. (\d+) passed;',rust_log)))
    assert rust_count==473 and 'test result: FAILED' not in rust_log
    python_log=(ROOT/'artifacts/bowmasters-boundaries-python-tests.log').read_text()
    assert 'Ran 184 tests' in python_log and '\nOK\n' in python_log
    assert 'test result: ok. 5 passed; 0 failed' in (ROOT/'artifacts/bowmasters-boundaries-gui-tests.log').read_text()
    assert not (ROOT/'artifacts/bowmasters-boundaries-format-verified.log').read_text()

    # Preserve both preceding indexes. Resolve changed historical files to the
    # exact archives already made at those checkpoints, never rewrite an index.
    archive_maps=[]
    for relative in ['artifacts/checkpoint-archives/before-bowmasters-boundaries/manifest.json',
                     'artifacts/checkpoint-archives/bowmasters-native/manifest.json',
                     'artifacts/checkpoint-archives/bowmasters-local/manifest.json']:
        value=json.loads((ROOT/relative).read_text());archive_maps.append(value.get('sources',value))
    preserved=[]
    for relative in ['artifacts/bowmasters-native-evidence.json','artifacts/bowmasters-local-evidence.json']:
        path=ROOT/relative;baseline=json.loads(path.read_text());unchanged={};changed={}
        for name,digest in baseline['evidence'].items():
            if sha(ROOT/name)==digest:unchanged[name]=digest;continue
            found=next((mapping[name] for mapping in archive_maps if name in mapping and mapping[name]['sha256']==digest),None)
            assert found is not None, name
            assert sha(ROOT/found['path'])==digest
            changed[name]=found
        preserved.append({'baseline':bound(path),'unchanged':unchanged,'changed_originals_preserved':changed})
    preservation_path=ROOT/'artifacts/bowmasters-boundaries-baseline-preservation.json'
    save(preservation_path,{'baselines':preserved,'collector_executable_bindings':bindings})

    # Carry forward exact native outcomes, including every old discrepancy.
    current={(r['family'],r['scenario']):r for r in audit['scenarios']}
    combined=[]
    for row in prior['scenarios']:
        replacement=current[(row['family'],row['scenario'])]
        assert replacement['previous']==row['path'] and replacement['previous_sha256']==row['sha256']
        combined.append({**row,'previous_native_basis':row['path'],'previous_native_basis_sha256':row['sha256'],
                         'path':replacement['path'],'sha256':replacement['sha256']})
    for row in comparison['cases']:
        combined.append({'family':'bowmasters-boundaries','scenario':row['scenario'],'path':row['rust_recording'],
                         'sha256':row['rust_recording_sha256'],'equal':True,'matches':row['matches'],'differences':row['differences']})
    exact=sum(all(r['matches'].values()) for r in combined)
    assert len(combined)==214 and exact==202
    combined_path=ROOT/'artifacts/bowmasters-boundaries-combined-native.json'
    save(combined_path,{'scope':'208 previous native outcomes retained after full replay audit, plus six new exact shared boundary scenarios',
                       'schema':32,'engine_source_hash':hashes['engine'],'content_hash':hashes['turns'],
                       'prior_native_baseline':bound(prior_path),'preservation_audit':bound(audit_path),'new_comparison':bound(comparison_path),
                       'scenarios':combined,'total':214,'exact_in_both':202,'explicit_discrepancy_scenarios':12,
                       'full_goal_complete':False,'whole_card_or_deck_certified':False})
    matrix=json.loads((ROOT/'data/card-matrix.json').read_text())
    assert len(matrix['cards'])==1309 and sum(r['mechanic_review']=='reviewed' for r in matrix['cards'])==62
    assert len(matrix['referenced_metadata_only'])==119 and not matrix['whole_card_support_certified']
    assert not any('Lazotep Reaver' in r['published_names'] or 'Zombie Army' in r['published_names'] for r in matrix['cards'])

    archive=ROOT/'artifacts/checkpoint-archives/bowmasters-boundaries';archive.mkdir(exist_ok=False)
    paths=set(ROOT/p for p in sources)
    paths.update((ROOT/'crates').rglob('*.rs'))
    paths.update((ROOT/'fixtures/bowmasters-boundaries').glob('*.json'))
    paths.update((ROOT/'tools').glob('*bowmasters*.py'))
    paths.update((ROOT/'tools/adapters').glob('*/MagicAiBowmasters*Test.java'))
    paths.update((ROOT/'data/references').glob('bowmasters*.json'))
    paths.update(ROOT/p for p in ('docs/STATUS.md','docs/PLAN_2026_11_14_rust_mtg.md','README.md',
                                  'data/card-mechanic-reviews.json','data/card-matrix.json','tools/compare_damage_scenarios.py'))
    manifest={'scope':__doc__.strip(),'sources':{},'binaries':{},'collector_binaries':bound(frozen_path)}
    for path in sorted(paths):
        relative=path.relative_to(ROOT);dest=archive/'sources'/relative;dest.parent.mkdir(parents=True,exist_ok=True)
        shutil.copy2(path,dest);assert sha(path)==sha(dest)
        manifest['sources'][str(relative)]=bound(dest)
    for rel in ('target/debug/mtg-runner','target/debug/mtg-desktop','target/debug/examples/bowmasters_boundary_content_hashes','target/debug/examples/bowmasters_boundary_fixtures'):
        path=ROOT/rel;dest=archive/'binaries'/path.name;dest.parent.mkdir(exist_ok=True)
        shutil.copy2(path,dest);assert sha(path)==sha(dest)
        manifest['binaries'][rel]=bound(dest)
    manifest_path=archive/'manifest.json';save(manifest_path,manifest)
    evidence=set(paths)
    for pattern in ('bowmasters-boundaries*','bowmasters-boundary*'):
        for path in (ROOT/'artifacts').glob(pattern):
            if path.is_file():evidence.add(path)
            else:evidence.update(p for p in path.rglob('*') if p.is_file())
    evidence.update([manifest_path,preservation_path,ROOT/'artifacts/bowmasters-native-evidence.json',ROOT/'artifacts/bowmasters-local-evidence.json',
                     ROOT/'artifacts/bowmasters-reference-inspection.json'])
    digests={str(p.relative_to(ROOT)):sha(p) for p in sorted(evidence)}
    receipt={'verified_at_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'scope':__doc__.strip(),
             'full_goal_complete':False,'whole_card_or_deck_certified':False,'rules_schema':32,
             'engine_source_hash':hashes['engine'],'content_hash':hashes['turns'],'match_source_hash':audit['match_source_hash'],
             'runtime_sources':sources,'validation':{'workspace_tests':473,'python_tests':184,'gui_tests':5,'strict_clippy':True,'formatting':True,'gui_build':True,
             'native_tests':{'xmage':6,'forge':6},'new_exact_in_both':6,'local_desktop_perspectives':366,'prior_desktop_regression_frames':6,
             'prior_scenarios':208,'autonomous_games':3,'game_checkpoints':1819,'prior_reference_receipts_rechecked':reference},
             'upgrade_audit':str(audit_path.relative_to(ROOT)),'local_verification':str(local_path.relative_to(ROOT)),
             'desktop_regression':str(desktop_path.relative_to(ROOT)),'featured_match':audit['featured_match'],
             'comparison':str(comparison_path.relative_to(ROOT)),'combined_native_report':str(combined_path.relative_to(ROOT)),
             'combined_counts':{'total':214,'exact_in_both':202,'explicit_discrepancies':12},
             'matrix':{'candidate_identities':1309,'reviewed':62,'referenced_metadata':119,'whole_card_support_certified':False},
             'baseline_preservation':str(preservation_path.relative_to(ROOT)),'checkpoint_archive':str(manifest_path.relative_to(ROOT)),
             'failed_attempts':['artifacts/bowmasters-boundaries-native/forge/first','artifacts/bowmasters-boundaries-local-count-failure',
                                'artifacts/bowmasters-boundaries-local-finish.log','artifacts/bowmasters-boundaries-format-first'],
             'evidence':digests,'next':'Broader mechanics and M1–M7 qualification; draw replacements, continuous type changes, counter/damage interactions and untranslated original reference behaviors remain open'}
    assert sources==source_hashes() and all(sha(ROOT/p)==h for p,h in digests.items())
    save(ROOT/'artifacts/bowmasters-boundaries-evidence.json',receipt)
    print(f'Sealed {len(digests)} evidence files, {len(manifest["sources"])} archived sources, four binaries; 214 scenarios, 202 exact and 12 preserved discrepancies')

if __name__=='__main__':main()
