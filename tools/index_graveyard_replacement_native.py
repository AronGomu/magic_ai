"""Seal ten shared graveyard replacement scenarios without whole-card qualification."""
import datetime
import json
import shutil
import subprocess
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from run_featured_self_play import source_hashes
from compare_graveyard_replacements import verify_native
from graveyard_replacement_projection import projection, check_diagnostics
from verify_graveyard_replacement_references import verify as verify_original


def save(path,value):
    with path.open('x') as f:json.dump(value,f,indent=2);f.write('\n')


def bound(path):return {'path':str(path.relative_to(ROOT)),'sha256':sha(path)}


def main():
    prior_path=ROOT/'artifacts/graveyard-replacement-local-evidence.json'
    prior=json.loads(prior_path.read_text());sources=source_hashes();assert sources==prior['runtime_sources']
    before=ROOT/'artifacts/checkpoint-archives/before-graveyard-replacement-native/manifest.json'
    archived=json.loads(before.read_text());preserved={}
    for p,h in prior['evidence'].items():
        if sha(ROOT/p)==h:continue
        assert p in archived and archived[p]['sha256']==h and sha(ROOT/archived[p]['path'])==h,p
        preserved[p]=archived[p]
    frozen=ROOT/'artifacts/graveyard-replacement-verified-binaries'
    for r in json.loads((frozen/'manifest.json').read_text()).values():assert sha(ROOT/r['path'])==r['sha256']
    hashes=json.loads(subprocess.check_output([str(frozen/'graveyard_replacement_content_hashes')],cwd=ROOT))
    assert hashes['engine']==prior['engine_source_hash'] and hashes['turns']==prior['content_hash']
    local_path=ROOT/'artifacts/graveyard-replacement-shared-local-reverified.json'
    local=json.loads(local_path.read_text());assert local['sources']==sources and local['hashes']==hashes and local['reverified_frames']==140
    assert all(sha(ROOT/p)==h for p,h in local['guarded'].items())
    assert sha(ROOT/local['original_collection']['path'])==local['original_collection']['sha256']
    comparison_path=ROOT/'artifacts/graveyard-replacement-comparison/verified/comparison.json'
    comparison=json.loads(comparison_path.read_text());assert comparison['exact_in_both']==10 and len(comparison['cases'])==10
    assert comparison['local_baseline']==local['original_collection']['path'] and comparison['local_baseline_sha256']==local['original_collection']['sha256']
    assert comparison['engine_source_hash']==hashes['engine'] and comparison['content_hash']==hashes['turns']
    assert all(sha(ROOT/p)==h for p,h in comparison['sources'].items())
    inputs={p.name:sha(p) for p in (ROOT/'fixtures/graveyard-replacements-native').glob('*.json')};assert len(inputs)==10
    native={engine:verify_native(engine,'second',inputs) for engine in ('xmage','forge')}
    clean={}
    for engine in native:
        repo=ROOT/'.tmp/references'/engine
        revision=subprocess.check_output(['git','rev-parse','HEAD'],cwd=repo,text=True).strip()
        assert revision==native[engine][1]['revision']
        assert not subprocess.check_output(['git','diff','--name-only','HEAD'],cwd=repo,text=True).strip()
        clean[engine]={'revision':revision,'tracked_sources_unchanged':True}
    for row in local['scenarios']:
        assert sha(ROOT/row['recording'])==row['recording_sha256'] and sha(ROOT/row['input'])==row['input_sha256']
        assert all(sha(ROOT/v['path'])==v['sha256'] for v in row['perspectives'])
    for row in comparison['cases']:
        assert all(row['matches'].values()) and not any(row['differences'].values())
        record=json.loads((ROOT/row['rust_recording']).read_text());assert sha(ROOT/row['rust_recording'])==row['rust_recording_sha256']
        expected=projection(record);assert json.loads((ROOT/row['projection']).read_text())==expected and sha(ROOT/row['projection'])==row['projection_sha256']
        for engine in native:
            path=ROOT/row['native'][engine]['path'];assert sha(path)==row['native'][engine]['sha256']
            actual=json.loads(path.read_text());assert actual['projection']==expected
            check_diagnostics(record,actual['native_diagnostics'],engine)
    commands_path=ROOT/'artifacts/graveyard-replacement-native-validation-commands.json'
    commands=json.loads(commands_path.read_text());assert len(commands)==3
    assert all(c['exit_code']==0 and sha(ROOT/c['log'])==c['sha256'] for c in commands)
    py=(ROOT/'artifacts/graveyard-replacement-native-python-tests.log').read_text();assert 'Ran 193 tests' in py and '\nOK\n' in py
    assert 'test result: ok. 1 passed; 0 failed' in (ROOT/'artifacts/graveyard-replacement-shared-tests.log').read_text()
    originals=verify_original()
    matrix=json.loads((ROOT/'data/card-matrix.json').read_text());assert len(matrix['cards'])==1309 and sum(r['mechanic_review']=='reviewed' for r in matrix['cards'])==64 and len(matrix['referenced_metadata_only'])==119 and not matrix['whole_card_support_certified']

    # Rebind the entire previous native inventory through the already verified
    # schema-32 -> schema-33 complete-trajectory audit, then add these ten cases.
    previous_path=ROOT/'artifacts/bowmasters-boundaries-combined-native.json'
    previous=json.loads(previous_path.read_text())
    upgrade_path=ROOT/'artifacts/graveyard-replacement-upgrade-regression/verification.json'
    upgrade=json.loads(upgrade_path.read_text());assert upgrade['sources']==sources
    assert sha(previous_path)==upgrade['native_baseline']['sha256']
    mapping={(r['family'],r['scenario']):r for r in upgrade['scenarios']};assert len(mapping)==len(previous['scenarios'])==214
    combined=[]
    for row in previous['scenarios']:
        r=mapping[(row['family'],row['scenario'])];assert row['path']==r['previous'] and row['sha256']==r['previous_sha256']
        assert sha(ROOT/r['path'])==r['sha256'] and sha(ROOT/r['previous'])==r['previous_sha256']
        combined.append({**row,'previous_native_basis':row['path'],'previous_native_basis_sha256':row['sha256'],'path':r['path'],'sha256':r['sha256']})
    for row in comparison['cases']:
        combined.append({'family':'graveyard-replacements','scenario':row['scenario'],'path':row['rust_recording'],'sha256':row['rust_recording_sha256'],'equal':True,'matches':row['matches'],'differences':row['differences']})
    assert len(combined)==224 and sum(all(r['matches'].values()) for r in combined)==212
    combined_path=ROOT/'artifacts/graveyard-replacement-combined-native.json'
    save(combined_path,{'scope':'214 prior complete trajectories retained, plus ten exact shared replacement scenarios','schema':33,'engine_source_hash':hashes['engine'],'content_hash':hashes['turns'],'prior_native_baseline':bound(previous_path),'preservation_audit':bound(upgrade_path),'new_comparison':bound(comparison_path),'scenarios':combined,'total':224,'exact_in_both':212,'explicit_discrepancy_scenarios':12,'full_goal_complete':False,'whole_card_or_deck_certified':False})

    paths=set((ROOT/'tools').glob('*graveyard_replacement*.py'))
    paths.update((ROOT/'tools/adapters').glob('*/MagicAiGraveyardReplacementAdapterTest.java'))
    paths.update((ROOT/'fixtures/graveyard-replacements-native').glob('*.json'))
    paths.update(ROOT/p for p in ('docs/STATUS.md','data/card-matrix.json','data/card-mechanic-reviews.json','data/references/graveyard-replacement-fixtures.json','crates/mtg-runner/tests/common/graveyard_replacements_native.rs','crates/mtg-runner/tests/graveyard_replacements_native.rs','crates/mtg-runner/examples/graveyard_replacement_fixtures.rs'))
    archive=ROOT/'artifacts/checkpoint-archives/graveyard-replacement-native';archive.mkdir(exist_ok=False);manifest={}
    for path in sorted(paths):
        dest=archive/path.relative_to(ROOT);dest.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(path,dest);assert sha(path)==sha(dest);manifest[str(path.relative_to(ROOT))]=bound(dest)
    manifest_path=archive/'manifest.json';save(manifest_path,manifest)
    evidence=paths|{prior_path,before,manifest_path}
    for path in (ROOT/'artifacts').glob('graveyard-replacement*'):
        if path.is_file():evidence.add(path)
        else:evidence.update(p for p in path.rglob('*') if p.is_file())
    receipt={'verified_at_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'scope':__doc__.strip(),'rules_schema':33,'engine_source_hash':hashes['engine'],'content_hash':hashes['turns'],'runtime_sources':sources,'runtime_unchanged_from':bound(prior_path),'local_verification':bound(local_path),'comparison':bound(comparison_path),'combined_native_report':str(combined_path.relative_to(ROOT)),'combined_counts':{'total':224,'exact_in_both':212,'explicit_discrepancies':12},'validation':{'prior_workspace_all_features_tests':506,'new_shared_fixture_tests':1,'python_tests':193,'native_tests':{'xmage':10,'forge':10},'new_exact_in_both':10,'desktop_perspectives':140,'strict_clippy':True,'formatting':True,'original_reference_tests_reverified':originals},'native_source_integrity':clean,'matrix':{'reviewed':64,'candidate_identities':1309,'reference_metadata_identities':119},'baseline_preservation':{'entries_verified':len(prior['evidence']),'changed_originals_preserved':preserved},'checkpoint_archive':bound(manifest_path),'evidence':{str(p.relative_to(ROOT)):sha(p) for p in sorted(evidence)},'full_goal_complete':False,'whole_card_or_deck_certified':False,'next':['Native opening-hand and token/death-watcher comparisons; shared simultaneous-departure coverage.','Dauthi void counters and exile-play permission.','Remaining upstream interaction translations and full M1–M7 acceptance.']}
    save(ROOT/'artifacts/graveyard-replacement-native-evidence.json',receipt)
    assert all(sha(ROOT/p)==h for p,h in receipt['evidence'].items())
    print(f"Sealed {len(receipt['evidence'])} evidence files: 224 native cases, 212 exact, 12 retained discrepancies")


if __name__=='__main__':main()
