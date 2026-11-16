from collections import Counter
import copy
import json
import unittest
from pathlib import Path

from build_corpus import normalize_deck
from reconcile_taxonomy import ROOT, classify, validate_rules, build, spell_colors


class TaxonomyTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.catalog = json.loads((ROOT / 'data/oracle/bulk-catalog.json').read_text())
        cls.rules = json.loads((ROOT / 'data/corpus/taxonomy-rules.json').read_text())['rules']
        cls.names = json.loads((ROOT / 'data/corpus/taxonomy.json').read_text())['resolved_rule_names']
        cls.names.update(cls.catalog['names'])
        cls.archetypes = {r['path']: r['archetype'] for r in json.loads((ROOT / 'docs/GRILL_2026_11_14_rust_mtg/legacy-scope/archetypes.json').read_text())['archetypes']}

    def test_all_twenty_featured_lists_match_their_selected_signature(self):
        featured = json.loads((ROOT / 'docs/GRILL_2026_11_14_rust_mtg/legacy-scope/featured-inventory.json').read_text())
        for deck in featured['decks']:
            cards = {'main': Counter(), 'sideboard': Counter()}
            for row in deck['cards']:
                cards[row['zone']][row['name']] += row['quantity']
            normalized = normalize_deck(cards, self.names)
            result = classify(normalized, [deck['archetype']], self.rules, self.names, self.catalog['objects'])
            self.assertEqual(result['status'], 'selected', deck['archetype'])
            self.assertEqual(result['archetype_paths'], [deck['path']])
            self.assertFalse(result['membership_verified'])

    def test_rule_typos_and_unknown_selected_ids_fail_closed(self):
        validate_rules(self.rules, self.archetypes, self.names)
        for field, value in [('main_all', ['Misspelled Card']), ('archetype_path', '/unselected')]:
            rules = copy.deepcopy(self.rules)
            rules[0][field] = value
            with self.assertRaises(ValueError):
                validate_rules(rules, self.archetypes, self.names)

    def test_transform_back_color_is_not_a_main_deck_spell_splash(self):
        cards = {'main': {'tamiyo': 4}, 'sideboard': {}}
        objects = {'tamiyo': {'layout': 'transform', 'card_faces': [
            {'type_line': 'Creature', 'colors': ['U']}, {'type_line': 'Planeswalker', 'colors': ['G', 'U']}]}}
        self.assertEqual(spell_colors(cards, objects), {'U'})
        objects['tamiyo']['layout'] = 'modal_dfc'
        self.assertEqual(spell_colors(cards, objects), {'U', 'G'})

    def test_conflicting_signatures_require_review(self):
        names = {'A': 'a', 'B': 'b'}
        objects = {key: {'type_line': 'Sorcery', 'colors': []} for key in names.values()}
        rules = [{'id': 'selected', 'status': 'selected', 'archetype': 'A', 'archetype_path': '/a', 'main_all': ['A']},
                 {'id': 'excluded', 'status': 'excluded', 'archetype': None, 'main_all': ['B']}]
        result = classify({'main': {'a': 4, 'b': 4}, 'sideboard': {}}, [], rules, names, objects)
        self.assertEqual(result['status'], 'needs_review')

    def test_primary_source_id_resolves_a_duplicate_name_without_using_similarity(self):
        rules = [{'id': 'selected', 'status': 'selected', 'archetype': 'Same name', 'archetype_path': '/selected', 'main_all': ['A']}]
        union = {'variants': {'v': {'cards': {'main': {'a': 60}, 'sideboard': {}}, 'submissions': ['s']}},
                 'submissions': {'s': {'variant_id': 'v', 'event_id': 'goldfish:event', 'observations': [{
                     'source': 'https://www.mtggoldfish.com/deck/1', 'source_sha256': 'hash', 'source_archetype': 'Same name'}]}}}
        names, objects, archetypes = {'A': 'a'}, {'a': {'type_line': 'Land', 'colors': []}}, {'/selected': 'Same name'}
        result = build(union, rules, names, objects, archetypes, ['Same name'])
        self.assertEqual(result['assignments']['v']['status'], 'needs_review')
        union['submissions']['s']['observations'][0].update(archetype_path='/selected', roster_memberships=['/selected'], membership_consistent=True)
        result = build(union, rules, names, objects, archetypes, ['Same name'])
        self.assertEqual(result['assignments']['v']['status'], 'selected')
        self.assertTrue(result['assignments']['v']['membership_verified'])
        self.assertFalse(result['complete_all_variants'])

    def test_linked_event_keeps_each_publishers_label_provenance(self):
        names, objects = {'A': 'a'}, {'a': {'type_line': 'Land', 'colors': []}}
        rules = [{'id': 'selected', 'status': 'selected', 'archetype': 'Deck',
                  'archetype_path': '/selected', 'main_all': ['A']}]
        observations = [
            {'dataset': 'goldfish', 'source': 'https://www.mtggoldfish.com/deck/1',
             'source_sha256': 'hash-one', 'source_archetype': 'Primary label'},
            {'dataset': 'mtgtop8', 'source': 'https://www.mtgtop8.com/event?e=1&d=1',
             'source_sha256': 'hash-two', 'source_archetype': 'Secondary label'},
        ]
        union = {'variants': {'v': {'cards': {'main': {'a': 60}, 'sideboard': {}}, 'submissions': ['s']}},
                 'submissions': {'s': {'variant_id': 'v', 'event_id': 'original:https://melee.gg/Tournament/View/1',
                                       'observations': observations}}}
        result = build(union, rules, names, objects, {'/selected': 'Deck'})
        self.assertEqual({(r['dataset'], r['label']) for r in result['labels']},
                         {('goldfish', 'Primary label'), ('mtgtop8', 'Secondary label')})
        observations[0].pop('dataset')
        with self.assertRaisesRegex(ValueError, 'missing its source dataset'):
            build(union, rules, names, objects, {'/selected': 'Deck'})


if __name__ == '__main__':
    unittest.main()
