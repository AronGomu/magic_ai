"""Reconcile seven completed translations and Supplier coverage without certifying cards."""
import argparse
import copy
import json
from compare_damage_scenarios import ROOT, sha
from build_card_matrix import build
from run_featured_self_play import source_hashes
from verify_pending_references import verify as verify_originals

SUPPLIER='7fd61a18-6e4f-40c5-aa00-3d101ec1ec82'
CASES={
    ('single.pip.GlowingOneTest','test_MillSelf'):('mill-watchers','glowingMillSelf'),
    ('single.pip.GlowingOneTest','test_MillOpponent'):('mill-watchers','glowingMillOpponent'),
    ('single.pip.InfestingRadroachTest','test_MillSelf'):('mill-watchers','radroachMillSelf'),
    ('single.pip.InfestingRadroachTest','test_MillOpponent'):('mill-watchers','radroachMillOpponent'),
    ('single.pip.InfestingRadroachTest','test_Damage'):('radiation','radroachDamage'),
    ('triggers.dies.ZulaportCutthroatTest','testDiesAndControllerDamage'):('devour','zulaportDies'),
    ('triggers.dies.ZulaportCutthroatTest','testTriggersWhenDevoured'):('devour','zulaportDevoured'),
}

def read(path):
    return json.loads((ROOT/path).read_text())


def validate_ledger(ledger):
    baseline=read('artifacts/devour-native-evidence.json')
    def checked(binding):
        assert sha(ROOT/binding['path'])==binding['sha256']==baseline['evidence'][binding['path']]
        return read(binding['path'])
    assert ledger['whole_card_or_deck_certified'] is False and ledger['full_goal_complete'] is False
    assert ledger['completed_original_translations']==len(ledger['cases'])==7
    native=checked(ledger['native_baseline'])
    assert ledger['native_baseline']['path']==baseline['combined_native_report']
    assert len(native['scenarios'])==329
    original=verify_originals()
    historical=checked(ledger['supersedes_status_only'])
    assert historical['pending_cases']==original['pending_cases']
    originals={(r['class'],r['method']):r for r in original['pending_cases']}
    wanted={('org.mage.test.cards.'+cls,method):value for (cls,method),value in CASES.items()}
    assert {(r['class'],r['method']) for r in ledger['cases']}==set(wanted)
    for row in ledger['cases']:
        key=row['class'],row['method']
        assert (row['family'],row['scenario'])==wanted[key]
        old=originals[key]
        assert all(row[k]==old[k] for k in ('receipt','junit','original_result'))
        assert row['rust_translation']=='verified locally and compared with both native engines'
        assert row['shared_native_comparison']=='matched both native engines within the shared projection'
        fixture=checked(row['fixture'])
        comparison=checked(row['native_comparison'])
        source=fixture['source']
        assert source['engine']=='xmage' and source['revision']==original['xmage_revision']
        assert source['file']=='Mage.Tests/src/test/java/'+row['class'].replace('.','/')+'.java'
        assert source['method']==row['method'] and source['license']=='MIT'
        matched=next(c for c in comparison['cases'] if c['scenario']==row['scenario'])
        assert matched['matches']=={'xmage':True,'forge':True} and not any(matched['differences'].values())
        assert row['native_basis_recording']=={'path':matched['rust_recording'],'sha256':matched['rust_recording_sha256']}
        current=next(c for c in native['scenarios'] if (c['family'],c['scenario'])==(row['family'],row['scenario']))
        assert row['current_recording']=={'path':current['path'],'sha256':current['sha256']}
        before,after=checked(row['native_basis_recording']),checked(row['current_recording'])
        assert before['case']==after['case']==fixture
        assert after['schema']==41 and after['engine_source_hash']==baseline['engine_source_hash'] and after['content_hash']==baseline['content_hash']
        assert before['engine_source_hash']==comparison['engine_source_hash'] and before['content_hash']==comparison['content_hash']
        adjusted=copy.deepcopy(after)
        for field in ('schema','engine_source_hash','content_hash'):adjusted[field]=before[field]
        assert adjusted==before, 'A supposedly preserved trajectory differs'
    return 7


def validate_matrix(old_matrix,old_reviews,matrix,reviews):
    assert set(reviews)==set(old_reviews)
    assert {k:v for k,v in reviews.items() if k!=SUPPLIER}=={k:v for k,v in old_reviews.items() if k!=SUPPLIER}
    old={r['oracle_id']:r for r in old_matrix['cards']};new={r['oracle_id']:r for r in matrix['cards']}
    assert len(old)==len(new)==1309 and set(old)==set(new)
    assert {k:v for k,v in old.items() if k!=SUPPLIER}=={k:v for k,v in new.items() if k!=SUPPLIER}
    changed={'mechanics','tests','validation','remaining_interactions'}
    assert {k:v for k,v in old[SUPPLIER].items() if k not in changed}=={k:v for k,v in new[SUPPLIER].items() if k not in changed}
    assert new[SUPPLIER]['implementation']=='controlled slice only'
    assert {k:v for k,v in matrix.items() if k not in ('cards','input_hashes')}=={k:v for k,v in old_matrix.items() if k not in ('cards','input_hashes')}
    assert matrix['whole_card_support_certified'] is False and matrix['complete_all_variants'] is False
    assert sum(c['mechanic_review']=='reviewed' for c in matrix['cards'])==68
    assert len(matrix['referenced_metadata_only'])==119
    review=reviews[SUPPLIER]
    assert review['oracle_evidence_hash']==old[SUPPLIER]['oracle_evidence_hash']
    assert 'Forge' in review['remaining_interactions'][0] and len(review['remaining_interactions'])==4
    for path in review['tests']:assert (ROOT/path).exists(),path
    regenerated=build(read('data/corpus/normalized-union.json'),read('data/oracle/bulk-catalog.json'),reviews)
    assert regenerated=={k:v for k,v in matrix.items() if k!='input_hashes'}
    for path,digest in matrix['input_hashes'].items():assert sha(ROOT/path)==digest


def validate_historical_sources(baseline):
    """Verify original runtime bytes through the sealed devour-local archive.

    The three non-runtime inputs absent from that archive remain individually
    hash-bound to the historical seal. Never substitute current runtime files.
    """
    manifest_path = 'artifacts/checkpoint-archives/devour-local/manifest.json'
    assert sha(ROOT/manifest_path) == baseline['evidence'][manifest_path]
    archived = read(manifest_path)
    bindings = {}
    for logical, expected in baseline['runtime_sources'].items():
        if logical in archived:
            binding = archived[logical]
            assert binding['sha256'] == expected, logical
            assert binding['path'].startswith('artifacts/checkpoint-archives/devour-local/'), logical
            path = binding['path']
        else:
            # Only these unchanged ancillary inputs were outside the runtime archive.
            assert logical in (
                'tools/run_featured_self_play.py',
                'fixtures/self-play/featured-izzet-mirror.json',
                'docs/GRILL_2026_11_14_rust_mtg/legacy-scope/featured-decks/legacy-izzet-delver.txt',
            ), f'Missing archived runtime source: {logical}'
            path = logical
        assert sha(ROOT/path) == expected, f'Tampered historical input: {logical}'
        bindings[logical] = {'path': path, 'sha256': expected}
    return bindings


def validate_current_sources(baseline):
    """Separate strict invariance gate, including added/deleted runtime inputs."""
    assert source_hashes() == baseline['runtime_sources'], 'Current runtime differs from historical seal'


def verify(*, strict_current=True):
    before=read('artifacts/checkpoint-archives/before-coverage-reconcile/manifest.json')
    for row in before.values():assert sha(ROOT/row['path'])==row['sha256']
    baseline=read('artifacts/devour-native-evidence.json')
    historical_sources = validate_historical_sources(baseline)
    if strict_current:
        validate_current_sources(baseline)
    ledger=read('data/references/completed-mill-death-ledger.json')
    count=validate_ledger(ledger)
    validate_matrix(read(before['data/card-matrix.json']['path']),read(before['data/card-mechanic-reviews.json']['path']),read('data/card-matrix.json'),read('data/card-mechanic-reviews.json'))
    originals={(r['class'],r['method']):r for r in ledger['cases']}
    watcher=read('data/references/mill-watchers-fixtures.json')
    assert len(watcher['original_cases'])==count
    for row in watcher['original_cases']:
        verified=originals[row['class'],row['method']]
        for key in ('rust_translation','shared_native_comparison','fixture','current_recording'):assert row[key]==verified[key]
        assert row['comparison']==verified['native_comparison'] and row['local_recording']==verified['native_basis_recording']
    pointer=watcher['current_original_dispositions']
    assert sha(ROOT/pointer['path'])==pointer['sha256'] and read(pointer['path'])==ledger
    supplier=read('data/references/supplier-fixtures.json')
    old=read(before['data/references/supplier-fixtures.json']['path'])
    assert {k:v for k,v in supplier.items() if k not in ('remaining','subsequent_evidence')}=={k:v for k,v in old.items() if k!='remaining'}
    for row in supplier['subsequent_evidence']:assert sha(ROOT/row['path'])==row['sha256']
    return {'completed_original_translations':count,'candidate_identities':1309,'reviewed_cards':68,'other_candidate_rows_preserved':1308,
            'changed_card':SUPPLIER,'metadata_only_references':119,'native_scenarios':329,'exact_in_both':314,'retained_discrepancies':15,
            'historical_sources_verified':len(historical_sources),'verification_mode':'strict' if strict_current else 'historical',
            'runtime_unchanged':True if strict_current else None,'whole_card_or_deck_certified':False,'full_goal_complete':False}


if __name__=='__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--mode', choices=('strict', 'historical'), default='strict',
                        help='strict also requires current sources to equal the historical seal')
    args = parser.parse_args()
    print(json.dumps(verify(strict_current=args.mode == 'strict'),indent=2))
