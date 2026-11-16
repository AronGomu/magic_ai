import unittest
from build_card_matrix import build


class CardMatrixTests(unittest.TestCase):
    def inputs(self):
        return ({'variants': {'v': {'cards': {'main': {'id': 60}, 'sideboard': {}}, 'submissions': ['s']}},
                 'submissions': {'s': {'variant_id': 'v', 'observations': [{'source': 'url'}]}}, 'normalization_failures': []},
                {'names': {'Front': 'id', 'Front // Back': 'id'}, 'objects': {'id': {'name': 'Front // Back',
                 'oracle_text': 'Draw a card.', 'legalities': {'legacy': 'legal'}}}, 'reference_edges': [{'source': 'id', 'target': 'token'}]})

    def test_aliases_provenance_and_reference_metadata_do_not_certify_support(self):
        union, catalog = self.inputs()
        result = build(union, catalog)
        self.assertEqual(len(result['cards']), 1)
        card = result['cards'][0]
        self.assertEqual(card['published_names'], ['Front', 'Front // Back'])
        self.assertEqual(card['candidate_uses']['sources'], ['url'])
        self.assertEqual(card['implementation'], 'unsupported')
        self.assertEqual(card['historical_legality'], 'unverified')
        self.assertEqual(card['mechanic_review'], 'pending')
        self.assertEqual(result['referenced_metadata_only'], ['token'])
        self.assertFalse(result['complete_all_variants'])

    def test_stale_review_missing_metadata_and_wrong_submission_fail(self):
        union, catalog = self.inputs()
        with self.assertRaisesRegex(ValueError, 'Stale'):
            build(union, catalog, {'id': {'oracle_evidence_hash': 'wrong', 'implementation': 'supported'}})
        catalog['objects'] = {}
        with self.assertRaisesRegex(ValueError, 'Missing'):
            build(union, catalog)
        union, catalog = self.inputs()
        union['submissions']['s']['variant_id'] = 'other'
        with self.assertRaisesRegex(ValueError, 'Inconsistent'):
            build(union, catalog)

    def test_matching_review_preserves_tests_and_remaining_gaps_without_validation(self):
        union, catalog = self.inputs()
        original = build(union, catalog)['cards'][0]
        review = {'oracle_evidence_hash': original['oracle_evidence_hash'],
                  'mechanics': ['draw_cards'], 'tests': ['test.rs'],
                  'implementation': 'controlled slice only',
                  'remaining_interactions': ['draw replacements']}
        row = build(union, catalog, {'id': review})['cards'][0]
        self.assertEqual(row['mechanic_review'], 'reviewed')
        self.assertEqual(row['tests'], ['test.rs'])
        self.assertEqual(row['remaining_interactions'], ['draw replacements'])
        self.assertEqual(row['validation'], 'unverified')
