"""Reject coverage promotion, changed provenance, and unrelated matrix mutations."""
import copy
import unittest
import tempfile
from pathlib import Path
from unittest.mock import patch
import verify_coverage_reconcile as reconcile
from verify_coverage_reconcile import read, verify, validate_ledger, validate_matrix, SUPPLIER


class CoverageReconcileTests(unittest.TestCase):
    def test_completed_evidence_preserves_runtime_and_unrelated_cards(self):
        result = verify(strict_current=False)
        self.assertEqual(result['completed_original_translations'], 7)
        self.assertEqual(result['other_candidate_rows_preserved'], 1308)
        self.assertFalse(result['whole_card_or_deck_certified'])
        self.assertEqual(result['historical_sources_verified'], 94)
        self.assertEqual(result['verification_mode'], 'historical')
        self.assertIsNone(result['runtime_unchanged'])

    def test_historical_runtime_requires_original_archive_bytes(self):
        import json
        from compare_damage_scenarios import sha
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            manifest = root/'artifacts/checkpoint-archives/devour-local/manifest.json'
            manifest.parent.mkdir(parents=True)
            original = manifest.parent/'crates/example/src/lib.rs'
            original.parent.mkdir(parents=True)
            original.write_text('original')
            logical = 'crates/example/src/lib.rs'
            current = root/logical
            current.parent.mkdir(parents=True)
            current.write_text('different current source')
            row = {'path': str(original.relative_to(root)), 'sha256': sha(original)}
            manifest.write_text(json.dumps({logical: row}))
            baseline = {'runtime_sources': {logical: sha(original)},
                        'evidence': {str(manifest.relative_to(root)): sha(manifest)}}
            with patch.object(reconcile, 'ROOT', root):
                self.assertEqual(reconcile.validate_historical_sources(baseline)[logical], row)
                original.write_text('tampered')
                # Even matching current bytes cannot replace a tampered archive.
                current.write_text('original')
                with self.assertRaises(AssertionError):
                    reconcile.validate_historical_sources(baseline)
                original.write_text('original')
                manifest.write_text('{}')
                with self.assertRaises(AssertionError):
                    reconcile.validate_historical_sources(baseline)
                baseline['evidence'][str(manifest.relative_to(root))] = sha(manifest)
                with self.assertRaises(AssertionError):
                    reconcile.validate_historical_sources(baseline)

    def test_strict_current_gate_rejects_changed_added_and_deleted_sources(self):
        baseline = {'runtime_sources': {'crates/example/src/lib.rs': 'sealed'}}
        for current in ({'crates/example/src/lib.rs': 'changed'}, {},
                        {**baseline['runtime_sources'], 'crates/example/src/new.rs': 'new'}):
            with patch.object(reconcile, 'source_hashes', return_value=current):
                with self.assertRaises(AssertionError):
                    reconcile.validate_current_sources(baseline)
        with patch.object(reconcile, 'source_hashes', return_value=baseline['runtime_sources']):
            reconcile.validate_current_sources(baseline)

    def test_strict_is_default_and_historical_never_calls_current_gate(self):
        with patch.object(reconcile, 'validate_current_sources', side_effect=AssertionError('strict gate')):
            with self.assertRaisesRegex(AssertionError, 'strict gate'):
                verify()
            self.assertEqual(verify(strict_current=False)['verification_mode'], 'historical')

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
