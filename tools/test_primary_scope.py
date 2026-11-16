import unittest
from build_primary_scope import build

class PrimaryScopeTests(unittest.TestCase):
    def inputs(self):
        return ({'deck_contents_complete': True, 'expected_decks': 1, 'start': '2026-10-16', 'end': '2026-11-14',
                 'decks': {'d': {'archetype_path': '/a', 'membership_consistent': True, 'roster_memberships': ['/a'],
                   'event_date': '2026-11-01', 'source': 'deck-url', 'cards': {'main': {'Front': 57}, 'sideboard': {'Front': 1}}}}},
                {'names': {'Front': 'id'}, 'objects': {'id': {'name': 'Front // Back'}}},
                {'archetypes': [{'path': '/a', 'archetype': 'Duplicate'}, {'path': '/b', 'archetype': 'Duplicate'}]})

    def test_exact_paths_aliases_and_source_anomaly_remain_visible(self):
        result = build(*self.inputs())
        self.assertEqual(result['archetypes']['/a']['decks'], ['d'])
        self.assertEqual(result['archetypes']['/b']['decks'], [])
        self.assertEqual(result['cards']['id']['decks'], ['d'])
        self.assertEqual(result['cards']['id']['zones'], ['main', 'sideboard'])
        self.assertEqual(result['source_review'][0]['main'], 57)
        self.assertFalse(result['complete_all_variants'])
        self.assertEqual(result['cards']['id']['whole_card_validation'], 'unverified')

    def test_incomplete_unverified_and_unresolved_inputs_fail(self):
        for mutation in [lambda i,c,r: i.update(deck_contents_complete=False),
                         lambda i,c,r: i['decks']['d'].update(membership_consistent=False),
                         lambda i,c,r: i['decks']['d'].update(event_date='2026-01-01'),
                         lambda i,c,r: c.update(names={}),
                         lambda i,c,r: c.update(objects={})]:
            args = self.inputs()
            mutation(*args)
            with self.assertRaises(ValueError): build(*args)
