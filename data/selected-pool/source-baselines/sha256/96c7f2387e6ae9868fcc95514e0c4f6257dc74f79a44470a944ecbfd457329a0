import copy
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from freeze_selected_pool import (build, encoded, membership, paragraphs, ROOT,
                                 selected_objects, sha, validate_scope_deck, verify_review)


class ExplicitReview(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.base = json.loads((ROOT / 'data/selected-pool/recovered-proposal/pool.json').read_bytes())
        cls.inventory = json.loads((ROOT / 'data/corpus/s01-reconciliation/inventory.json').read_bytes())
        cls.review = json.loads((ROOT / 'data/selected-pool/review/review-manifest.json').read_bytes())
        cls.decisions = membership(cls.base, cls.inventory)
        cls.roots, cls.objects = selected_objects(cls.base, cls.decisions['selected_variants'])
        cls.packet = paragraphs(cls.objects)

    def test_every_actual_paragraph_and_identity_has_explicit_review(self):
        verify_review(self.packet, self.review, self.roots, self.objects)
        self.assertEqual(len(self.roots), 745)
        self.assertEqual(len(self.objects) - len(self.roots), 67)
        self.assertEqual(len(self.packet), 1294)
        self.assertEqual(len(self.review['exceptions']), 33)

    def test_lexical_suggestions_are_not_accepted_as_review(self):
        review = copy.deepcopy(self.review)
        review['inspected_actual_oracle_text'] = False
        with self.assertRaises(ValueError):
            verify_review(self.packet, review, self.roots, self.objects)
        review = copy.deepcopy(self.review)
        review['families'] = {}
        with self.assertRaises(ValueError):
            verify_review(self.packet, review, self.roots, self.objects)

    def test_oracle_mutation_invalidates_review(self):
        packet = copy.deepcopy(self.packet)
        packet[0]['inspection_text'] += ' altered'
        with self.assertRaisesRegex(ValueError, 'changed'):
            verify_review(packet, self.review, self.roots, self.objects)

    def test_characteristic_change_also_invalidates_review(self):
        objects = copy.deepcopy(self.objects)
        identity = next(iter(objects))
        objects[identity]['oracle_definition']['power'] = '999'
        with self.assertRaisesRegex(ValueError, 'characteristics changed'):
            verify_review(self.packet, self.review, self.roots, objects)

    def test_conservative_envelope_is_preserved_without_circular_inclusion(self):
        self.assertEqual(len(self.decisions['observations']), 4778)
        counts = self.decisions['counts']
        self.assertEqual(counts['included_source_verified'], 2365)
        self.assertEqual(counts['included_joint_evidence'], 13)
        self.assertEqual(counts['included_variant_corroboration'], 1288)
        self.assertEqual(counts['excluded_invalid_published_size'], 1)
        self.assertEqual(counts['unresolved_outside_selected_subset'], 1111)
        for row in self.decisions['observations']:
            if row['disposition'] == 'included_joint_evidence':
                self.assertTrue(row['top20_membership_witnesses'])
                self.assertIn(row['source'], row['included_variant_witnesses'])
                self.assertIn(row['platform'], ('Paper', 'MTGO'))
                self.assertEqual(row['event_legality'], 'legal_in_reviewed_window')
            if row['disposition'] == 'included_variant_corroboration':
                self.assertTrue(row['included_variant_witnesses'])
            if row['disposition'].startswith('unresolved'):
                self.assertTrue(row['expansion_prerequisite'])
        self.assertEqual(len(self.decisions['platform_event_reviews']), 16)

    def test_size_anomaly_exclusion_is_exact_not_a_repaired_list(self):
        rows = [r for r in self.decisions['observations'] if r['disposition']=='excluded_invalid_published_size']
        self.assertEqual(rows[0]['source'], 'https://www.mtggoldfish.com/deck/8016122')
        self.assertNotIn(rows[0]['variant_id'], self.decisions['selected_variants'])
        self.assertIn('57-card', rows[0]['reviewed_reason'])


class FreezeIntegration(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.outputs = build()
        cls.pool = json.loads(cls.outputs['pool.json'])

    def test_all_qualifying_variants_roundtrip_but_play_is_closed(self):
        admission = json.loads(self.outputs['admission.json'])
        self.assertEqual(len(admission), 1595)
        for variant, row in admission.items():
            self.assertEqual(row['resolved'], self.pool['variants'][variant])
            self.assertTrue(row['scope_accepted'])
            self.assertFalse(row['play_accepted'])

    def test_inventory_gaps_do_not_circularly_block_S02(self):
        self.assertEqual(self.pool['s02_implementation_blockers'], [])
        self.assertTrue(self.pool['matrix_review_complete'])
        self.assertTrue(self.pool['closure']['review_complete'])
        self.assertTrue(self.pool['downstream_qualification_required'])
        self.assertFalse(self.pool['whole_card_support_certified'])
        self.assertEqual(len(self.pool['matrix']), 812)
        germ = self.pool['matrix']['a1c2af93-83c0-4974-b4db-abf95981d4e3']['oracle_definition']
        self.assertEqual((germ['power'], germ['toughness'], germ['colors']), ('0', '0', ['B']))
        for row in self.pool['matrix'].values():
            self.assertTrue(row['matrix_review_complete'])
            self.assertTrue(row['rules'])
            self.assertTrue(row['oracle_source_binding']['file_sha256'])
            self.assertTrue(row['ticket_prerequisites'])
            self.assertFalse(row['whole_card_support_certified'])

    def test_banned_standalone_name_does_not_become_legal_prepared_face(self):
        result = validate_scope_deck({'main': {'Ancestral Recall': 4, 'Island': 56}}, self.pool)
        self.assertIn('outside_selected_pool', result['scope_errors'])
        self.assertIn('illegal_legacy_named_ban', result['scope_errors'])
        self.assertFalse(result['scope_accepted'])
        self.assertFalse(result['play_accepted'])
        recall = self.pool['name_resolution']['ancestral recall']
        self.assertNotIn(recall, self.pool['selected_card_ids'])

    def test_unknown_outside_invalid_quantity_and_copy_limit_fail_closed(self):
        for cards, expected in [({'main': {'Made Up Unknown': 60}}, 'unknown_identity'),
                                ({'main': {'Island': True}}, 'invalid_quantity'),
                                ({'main': {'Brainstorm': 5, 'Island': 55}}, 'copy_limit_exceeded'),
                                ({'main': {'Island': 60}, 'sideboard': {'Island': 16}}, 'sideboard_over_15')]:
            result = validate_scope_deck(cards, self.pool)
            self.assertIn(expected, result['scope_errors'])
            self.assertFalse(result['scope_accepted'])
            self.assertFalse(result['play_accepted'])

    def test_dungeon_domain_excludes_event_only_wilderness(self):
        dispositions = self.pool['closure']['dungeon_inventory_dispositions']
        self.assertIn('event_only', dispositions['06b9590d-01bf-4fae-9837-352c9e04267a'])
        self.assertNotIn('06b9590d-01bf-4fae-9837-352c9e04267a', self.pool['matrix'])
        self.assertEqual(self.pool['closure']['missing_definitions'], [])
        for edge in self.pool['closure']['edges']:
            self.assertIn(edge['target'], self.pool['matrix'])

    def test_existing_output_is_not_overwritten(self):
        from freeze_selected_pool import main
        with tempfile.TemporaryDirectory() as p, patch('freeze_selected_pool.build', return_value={'pool.json': b'changed'}), patch('sys.argv', ['freeze', '--output', p]):
            target = Path(p) / 'pool.json'
            target.write_bytes(b'failure evidence')
            with self.assertRaises(FileExistsError):
                main()
            self.assertEqual(target.read_bytes(), b'failure evidence')


if __name__ == '__main__':
    unittest.main()
