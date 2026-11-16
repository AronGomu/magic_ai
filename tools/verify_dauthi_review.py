"""Verify the bounded Dauthi matrix update and preserve every other candidate row."""
import json
from compare_damage_scenarios import ROOT, sha
from build_card_matrix import build
from run_featured_self_play import source_hashes
from verify_dauthi_original import verify as verify_original

KEY = 'f1c2dbe2-fbe0-4058-bdf1-91d1b1832786'


def read(path):
    return json.loads((ROOT / path).read_text())


def verify():
    before = read('artifacts/checkpoint-archives/before-dauthi-review/manifest.json')
    for row in before.values():
        assert sha(ROOT / row['path']) == row['sha256']
    prior = read('artifacts/dauthi-readiness-evidence.json')
    assert source_hashes() == prior['runtime_sources']
    for path, digest in prior['evidence'].items():
        actual = ROOT / path
        if sha(actual) != digest:
            assert before[path]['sha256'] == digest
            assert sha(ROOT / before[path]['path']) == digest
    old_matrix = read(before['data/card-matrix.json']['path'])
    old_reviews = read(before['data/card-mechanic-reviews.json']['path'])
    matrix = read('data/card-matrix.json')
    reviews = read('data/card-mechanic-reviews.json')
    assert set(reviews) == set(old_reviews) | {KEY} and KEY not in old_reviews
    assert {k: v for k, v in reviews.items() if k != KEY} == old_reviews
    old_rows = {r['oracle_id']: r for r in old_matrix['cards']}
    new_rows = {r['oracle_id']: r for r in matrix['cards']}
    assert set(new_rows) == set(old_rows) and len(new_rows) == 1309
    assert {k: v for k, v in old_rows.items() if k != KEY} == {k: v for k, v in new_rows.items() if k != KEY}
    changed = {'mechanics', 'mechanic_review', 'tests', 'implementation', 'validation', 'remaining_interactions'}
    assert {k: v for k, v in old_rows[KEY].items() if k not in changed} == {k: v for k, v in new_rows[KEY].items() if k not in changed}
    assert {k: v for k, v in matrix.items() if k not in ('cards', 'input_hashes')} == {k: v for k, v in old_matrix.items() if k not in ('cards', 'input_hashes')}
    assert sum(r['mechanic_review'] == 'reviewed' for r in matrix['cards']) == 68
    assert len(matrix['referenced_metadata_only']) == 119
    assert matrix['complete_all_variants'] is False and matrix['whole_card_support_certified'] is False
    review = reviews[KEY]
    assert review['oracle_evidence_hash'] == old_rows[KEY]['oracle_evidence_hash']
    assert review['implementation'] == new_rows[KEY]['implementation'] == 'controlled slice only'
    assert new_rows[KEY]['mechanic_review'] == 'reviewed' and len(review['remaining_interactions']) == 4
    for path in review['tests']:
        assert (ROOT / path).exists(), path
    generated = build(read('data/corpus/normalized-union.json'), read('data/oracle/bulk-catalog.json'), reviews)
    assert generated == {k: v for k, v in matrix.items() if k != 'input_hashes'}
    for path, digest in matrix['input_hashes'].items():
        assert sha(ROOT / path) == digest
    total = views = 0
    for family, count, frames in [('dauthi', 3, 88), ('dauthi-boundary', 4, 108),
                                  ('dauthi-replacement', 6, 106), ('dauthi-readiness', 3, 122)]:
        comparison = read(f'artifacts/{family}-comparison/first/comparison.json')
        local = read(f'artifacts/{family}-views/verification.json')
        assert len(comparison['cases']) == comparison['exact_in_both'] == count
        assert all(c['matches'] == {'xmage': True, 'forge': True} and not any(c['differences'].values()) for c in comparison['cases'])
        assert local['frames'] == frames
        total += count
        views += frames
    assert total == 16 and views == 424
    assert verify_original()['original_xmage_tests_passed'] == 3
    return {'candidate_identities': 1309, 'reviewed_cards': 68, 'metadata_only_references': 119,
            'changed_card': KEY, 'other_candidate_rows_preserved': 1308,
            'native_dauthi_scenarios': total, 'ordinary_dauthi_perspectives': views,
            'runtime_unchanged': True, 'whole_card_or_deck_certified': False, 'full_goal_complete': False}


if __name__ == '__main__':
    print(json.dumps(verify(), indent=2))
