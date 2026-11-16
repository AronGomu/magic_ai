"""Reject coverage promotion, changed provenance, and unrelated matrix mutations."""
import copy
import unittest
from verify_coverage_reconcile import read, verify, validate_ledger, validate_matrix, SUPPLIER


class CoverageReconcileTests(unittest.TestCase):
    def test_completed_evidence_preserves_runtime_and_unrelated_cards(self):
        result = verify()
        self.assertEqual(result['completed_original_translations'], 7)
        self.assertEqual(result['other_candidate_rows_preserved'], 1308)
        self.assertFalse(result['whole_card_or_deck_certified'])

    def test_rejects_dropped_swapped_and_unverified_original_cases(self):
        ledger = read('data/references/completed-mill-death-ledger.json')
        for mutate in [lambda d: d['cases'].pop(),
                       lambda d: d['cases'][0].update(scenario='radroachDamage'),
                       lambda d: d['cases'][0]['current_recording'].update(sha256='0'*64),
                       lambda d: d.update(whole_card_or_deck_certified=True)]:
            bad = copy.deepcopy(ledger); mutate(bad)
            with self.assertRaises(AssertionError): validate_ledger(bad)

    def test_rejects_unrelated_changes_and_whole_card_promotion(self):
        before = read('artifacts/checkpoint-archives/before-coverage-reconcile/manifest.json')
        old_matrix = read(before['data/card-matrix.json']['path'])
        old_reviews = read(before['data/card-mechanic-reviews.json']['path'])
        matrix, reviews = read('data/card-matrix.json'), read('data/card-mechanic-reviews.json')
        for target in ('other', 'supplier', 'qualification'):
            bad = copy.deepcopy(matrix)
            if target == 'qualification': bad['whole_card_support_certified'] = True
            else:
                row = next(r for r in bad['cards'] if (r['oracle_id'] == SUPPLIER) == (target == 'supplier'))
                row['implementation'] = 'complete'
            with self.assertRaises(AssertionError): validate_matrix(old_matrix, old_reviews, bad, reviews)


if __name__ == '__main__': unittest.main()
