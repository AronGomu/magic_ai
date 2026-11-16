import copy
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from build_selected_pool import assess_list, dependency_graph, legality, main, build


def card(i, name, layout='normal', text='', parts=()):
    return {'id': 'p-' + i, 'oracle_id': i, 'name': name, 'layout': layout,
            'oracle_text': text, 'all_parts': list(parts), 'legalities': {'legacy': 'legal'}}


def part(i, name, component='token'):
    return {'id': 'p-' + i, 'name': name, 'component': component}


class Dependencies(unittest.TestCase):
    def test_recursive_named_dependency_and_token_backlinks(self):
        objects = {'a': card('a', 'Producer', text='Create Named Card.', parts=[part('b', 'Named Card', 'combo_piece')]),
                   'b': card('b', 'Named Card', parts=[part('t', 'Token')]),
                   't': card('t', 'Token', 'token', parts=[part('x', 'Unrelated', 'combo_piece')]),
                   'x': card('x', 'Unrelated')}
        result = dependency_graph({'a'}, objects)
        self.assertEqual(result['objects'], ['a', 'b', 't'])
        self.assertEqual(len(result['edges']), 2)
        self.assertFalse(result['closure_verified'])

    def test_name_predicate_does_not_expand_playable_pool(self):
        objects = {'a': card('a', 'A', text='Unless you control a creature named B.', parts=[part('b', 'B', 'combo_piece')]),
                   'b': dict(card('b', 'B'), type_line='Creature')}
        result = dependency_graph({'a'}, objects)
        self.assertEqual(result['objects'], ['a'])
        self.assertEqual(len(result['metadata_links_not_followed']), 1)

    def test_named_helper_face_resolves_parent_identity(self):
        helper = card('r', 'The Ring // The Ring Tempts You', 'double_faced_token')
        helper['card_faces'] = [{'name': 'The Ring'}, {'name': 'The Ring Tempts You'}]
        objects = {'a': card('a', 'A', text='The Ring tempts you.'), 'r': helper}
        self.assertEqual(dependency_graph({'a'}, objects)['objects'], ['a', 'r'])

    def test_missing_printing_never_substitutes_same_name(self):
        objects = {'a': card('a', 'Producer', parts=[part('missing', 'Token')]),
                   't': card('t', 'Token', 'token')}
        result = dependency_graph({'a'}, objects)
        self.assertEqual(len(result['missing']), 1)
        self.assertEqual(result['objects'], ['a'])

    def test_faces_remain_exact_parent_identity(self):
        a = card('a', 'Front // Back')
        a['card_faces'] = [{'name': 'Front'}, {'name': 'Back'}]
        result = dependency_graph({'a'}, {'a': a})
        self.assertEqual([f['identity'] for f in result['faces']], ['a', 'a'])
        self.assertEqual([f['face_index'] for f in result['faces']], [0, 1])

    def test_unreferenced_combo_is_metadata(self):
        result = dependency_graph({'a'}, {'a': card('a', 'A', parts=[part('b', 'B', 'combo_piece')]), 'b': card('b', 'B')})
        self.assertEqual(result['objects'], ['a'])
        self.assertEqual(len(result['metadata_links_not_followed']), 1)

    def test_rule_generated_emblem_and_dungeon(self):
        objects = {'a': card('a', 'A', text='The Ring tempts you. You take the initiative.'),
                   'r': card('r', 'The Ring', 'emblem'), 'u': card('u', 'Undercity', 'dungeon')}
        self.assertEqual(dependency_graph({'a'}, objects)['objects'], ['a', 'r', 'u'])
        del objects['r']
        self.assertEqual(dependency_graph({'a'}, objects)['missing'][0]['name'], 'The Ring')

    def test_ambiguous_rule_object_remains_missing(self):
        objects = {'a': card('a', 'A', text='The Ring tempts you.'),
                   'r': card('r', 'The Ring', 'emblem'), 's': card('s', 'The Ring', 'emblem')}
        self.assertEqual(dependency_graph({'a'}, objects)['missing'][0]['candidates'], ['r', 's'])

    def test_generated_dungeon_face_follows_room_tokens_not_producers(self):
        helper = card('d', 'Undercity // The Initiative', 'double_faced_token', parts=[part('t', 'Treasure'), part('p', 'Producer', 'combo_piece')])
        helper['card_faces'] = [{'name': 'Undercity', 'oracle_text': 'Stash — Create a Treasure token.'}, {'name': 'The Initiative'}]
        objects = {'d': helper, 't': card('t', 'Treasure', 'token'), 'p': card('p', 'Producer')}
        self.assertEqual(dependency_graph({'d'}, objects)['objects'], ['d', 't'])

    def test_cycles_terminate(self):
        objects = {'a': card('a', 'A', parts=[part('b', 'B', 'meld_part')]),
                   'b': card('b', 'B', parts=[part('a', 'A', 'meld_result')])}
        self.assertEqual(dependency_graph({'a'}, objects)['objects'], ['a', 'b'])


class Admission(unittest.TestCase):
    def setUp(self):
        self.pool = {'name_resolution': {'front // back': 'a', 'front': 'a'},
                     'cards': {'a': {'legality': 'historical_unverified', 'whole_card_support_certified': False}}}

    def test_exact_aliases_aggregate_quantities(self):
        result = assess_list({'main': {'Front / Back': 30, 'Front': 30}}, self.pool)
        self.assertEqual(result['resolved']['main'], {'a': 60})
        self.assertFalse(result['accepted'])
        self.assertIn('historical_unverified', result['reasons'])
        self.assertIn('unsupported_or_unqualified', result['reasons'])

    def test_unknown_illegal_unsupported_fail_closed(self):
        self.pool['cards']['a']['legality'] = 'banned_in_captured_official_list'
        result = assess_list({'main': {'Front': 60, 'Missing': 1}}, self.pool)
        self.assertIn('banned_in_captured_official_list', result['reasons'])
        self.assertIn('unknown_or_ambiguous_identity', result['reasons'])
        self.assertFalse(result['accepted'])

    def test_invalid_quantities_and_sizes(self):
        for count in [True, 0, -1, 0.5, '4']:
            result = assess_list({'main': {'Front': count}, 'sideboard': {'Front': 16}, 'commander': {}}, self.pool)
            self.assertTrue({'invalid_quantity', 'main_under_60', 'sideboard_over_15', 'unknown_zone'} <= set(result['reasons']))

    def test_flags_cannot_certify_proposal(self):
        self.pool.update(accepted=True, final_pool_frozen=True)
        self.pool['cards']['a'].update(legality='legal', whole_card_support_certified=True)
        self.assertFalse(assess_list({'main': {'Front': 60}}, self.pool)['accepted'])

    def test_legality_absence_never_means_historical_legal(self):
        c = card('a', 'A')
        self.assertEqual(legality(c, []), 'historical_unverified')
        self.assertEqual(legality(c, ['a']), 'banned_in_captured_official_list')
        c['legalities']['legacy'] = 'not_legal'
        self.assertEqual(legality(c, []), 'snapshot_not_legal')


class OutputSafety(unittest.TestCase):
    def test_existing_output_refused(self):
        with tempfile.TemporaryDirectory() as p, patch('build_selected_pool.build', return_value={'pool.json': b'new'}), patch('sys.argv', ['pool', '--output', p]):
            target = Path(p) / 'pool.json'
            target.write_bytes(b'failure evidence')
            with self.assertRaises(FileExistsError):
                main()
            self.assertEqual(target.read_bytes(), b'failure evidence')

    def test_verify_detects_tampered_artifact(self):
        with tempfile.TemporaryDirectory() as p, patch('build_selected_pool.build', return_value={'pool.json': b'expected'}), patch('sys.argv', ['pool', '--verify', p]):
            (Path(p) / 'pool.json').write_bytes(b'tampered')
            with self.assertRaisesRegex(SystemExit, 'Rebuild differs'):
                main()


class CapturedPoolIntegration(unittest.TestCase):
    def test_nonempty_envelope_exact_roundtrip_and_open_acceptance(self):
        outputs = build()
        pool = json.loads(outputs['pool.json'])
        admissions = json.loads(outputs['admission.json'])
        self.assertEqual(len(pool['variants']), 2577)
        self.assertEqual(len(pool['cards']), 1309)
        self.assertEqual(len(pool['inclusion']), 4778)
        self.assertFalse(pool['accepted'])
        self.assertFalse(pool['dependencies']['closure_verified'])
        self.assertEqual(pool['dependencies']['missing'], [])
        self.assertTrue(pool['printing_pagination_review']['complete_returned_pagination'])
        eligible = [o for o in pool['observed_scope_review']['observations'] if o['status'] == 'eligible_observed']
        self.assertTrue(eligible)
        self.assertTrue(all(o['legality'] == 'legal_in_reviewed_window' for o in eligible))
        for variant, expected in pool['variants'].items():
            with self.subTest(variant=variant):
                self.assertEqual(admissions[variant]['resolved'], expected)
                self.assertFalse(admissions[variant]['accepted'])
                self.assertNotIn('unknown_or_ambiguous_identity', admissions[variant]['reasons'])


if __name__ == '__main__':
    unittest.main()
