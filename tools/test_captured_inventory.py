import copy
import tempfile
from pathlib import Path
import unittest
from unittest.mock import patch

from reconcile_captured_inventory import decision, encode, main, reconcile


class CapturedInventoryTests(unittest.TestCase):
    def setUp(self):
        self.deck = {'source': 'https://example/deck/1', 'source_sha256': 'hash',
                     'event_source': 'event/1', 'event_date': '2026-11-01', 'event': 'Event',
                     'player': 'Player', 'platform': 'MTGO', 'source_archetype': 'Label',
                     'cards': {'main': {'Front': 60}, 'sideboard': {'Front': 1}},
                     'captured_at': '2026-11-15T10:00:00+00:00',
                     'membership_consistent': True, 'archetype_path': '/selected',
                     'roster_memberships': ['/selected']}
        self.events = {'event_aliases': {'event/1': 'original:event', 'event/2': 'original:event'},
                       'event_platforms': {}, 'summary': {'verified_cross_source_events': 1}}
        self.ranking = {'archetypes': [{'path': '/selected'}], 'captured_date': '2026-11-14'}

    def run_decks(self, decks):
        return reconcile({'goldfish': {'decks': decks, 'start': '2026-10-16', 'end': '2026-11-14'}},
                         {'names': {'Front': 'oracle', 'Front // Back': 'oracle'}}, self.events,
                         {'assignments': {}}, self.ranking, None)

    def test_alias_dedup_retains_provenance_and_sideboard_variants(self):
        second = dict(self.deck, source='https://example/deck/2', event_source='event/2', player='PLAYER')
        changed = copy.deepcopy(second)
        changed['source'] = 'https://example/deck/3'
        changed['cards']['sideboard']['Front'] = 2
        result = self.run_decks([self.deck, second, changed])
        self.assertEqual(result['summary']['captured_observations'], 3)
        self.assertEqual(result['summary']['submissions'], 2)
        self.assertEqual(result['summary']['variants'], 2)
        self.assertEqual(sorted(len(s['observations']) for s in result['union']['submissions'].values()), [1, 2])
        self.assertEqual(len(result['union']['submission_review']), 0)  # same publisher
        self.assertEqual(result['candidates'][2]['provenance'], changed)

    def test_equal_lists_dates_players_do_not_identify_unlinked_events(self):
        other = dict(self.deck, source='https://example/deck/2', event_source='unlinked')
        result = self.run_decks([self.deck, other])
        self.assertEqual(len(result['union']['submissions']), 2)
        self.assertEqual(len(result['union']['variants']), 1)
        self.assertTrue(any('Cross-source' in r for r in result['candidates'][1]['disposition']['reasons']))

    def test_order_independence_and_duplicate_observation_retention(self):
        other = dict(self.deck, source='https://example/deck/2')
        self.assertEqual(encode(self.run_decks([self.deck, other, self.deck])),
                         encode(self.run_decks([other, self.deck, self.deck])))
        result = self.run_decks([self.deck, self.deck])
        self.assertEqual(len(result['candidates']), 2)
        self.assertEqual(len(result['union']['submissions']), 1)

    def test_normalization_failure_is_not_discarded(self):
        bad = copy.deepcopy(self.deck)
        bad['cards']['main'] = {'Missing': 60}
        result = self.run_decks([bad])
        self.assertIsNone(result['candidates'][0]['variant_id'])
        self.assertEqual(result['candidates'][0]['provenance'], bad)
        self.assertTrue(any('Unresolved Oracle' in r for r in result['candidates'][0]['disposition']['reasons']))

    def test_later_and_same_day_captures_never_prove_historical_availability(self):
        for capture in ('2026-11-15T10:00:00+00:00', '2026-11-14T00:00:00+00:00', None):
            result = decision(self.deck, {}, {'/selected'}, capture, '2026-11-14', 'MTGO', True, [])
            self.assertEqual(result['status'], 'unresolved')
            self.assertTrue(result['exact_selected_membership'])
            self.assertTrue(result['reasons'])

    def test_provisional_exclusions_and_ambiguous_names_remain_unresolved(self):
        result = decision(self.deck, {'basis': 'provisional_content_signature', 'status': 'excluded',
                                     'reason': 'Separate archetype'}, {'/other'}, self.deck['captured_at'],
                          '2026-11-14', 'Unverified', False, ['Capture verification failed: absent'])
        self.assertEqual(result['status'], 'unresolved')
        self.assertEqual(result['taxonomy_status'], 'excluded')
        self.assertFalse(result['exact_selected_membership'])
        self.assertEqual(len(result['reasons']), 7)

    def test_outside_window_explicitly_excluded_but_retained(self):
        deck = dict(self.deck, event_date='2026-10-15')
        result = self.run_decks([deck])
        self.assertEqual(result['candidates'][0]['disposition']['status'], 'excluded')
        self.assertEqual(result['candidates'][0]['provenance'], deck)

    def test_missing_secondary_archive_is_reasoned_and_preserves_candidate(self):
        from reconcile_captured_inventory import Evidence
        deck = dict(self.deck, source='https://example/event#decklist-1')
        with tempfile.TemporaryDirectory() as directory:
            result = reconcile({'deckscout': {'decks': [deck], 'start': '2026-10-16', 'end': '2026-11-14'}},
                               {'names': {'Front': 'oracle'}}, self.events, {'assignments': {}},
                               self.ranking, Evidence(Path(directory)))
        self.assertEqual(result['summary']['archive_failures'], 1)
        self.assertEqual(result['candidates'][0]['provenance'], deck)
        self.assertEqual(result['candidates'][0]['disposition']['status'], 'unresolved')

    def test_sideboard_anomaly_and_membership_conflict_remain_visible(self):
        deck = copy.deepcopy(self.deck)
        deck['membership_consistent'] = False
        deck['cards']['sideboard']['Front'] = 16
        reasons = self.run_decks([deck])['candidates'][0]['disposition']['reasons']
        self.assertIn('Published deck size anomaly; preserved without repair', reasons)
        self.assertIn('Widget and roster archetype identities disagree', reasons)

    def test_early_featured_variant_preserved_when_later_widget_differs(self):
        import gzip
        from urllib.parse import quote
        from reconcile_captured_inventory import Evidence, SCOPE, digest, review_featured
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            scope = root / SCOPE
            (scope / 'sources').mkdir(parents=True)
            (scope / 'featured-decks').mkdir()
            text = '60 Front\nSideboard\n1 Front'
            html = ("initializeDeckComponents('x', '1', \"" + quote(text) + '\"').encode()
            deck = {'cards': [{'zone': 'main', 'name': 'Front', 'quantity': 60},
                              {'zone': 'sideboard', 'name': 'Front', 'quantity': 1}],
                    'path': '/archetype/selected', 'deck_id': '1', 'source_sha256': digest(html)}
            (scope / 'featured-inventory.json').write_bytes(encode({'decks': [deck], 'captured_at': '2026-11-14T21:00:00Z'}))
            (scope / 'coverage-status.json').write_bytes(encode({'complete_all_variants': False}))
            (scope / 'sources/selected.html.gz').write_bytes(gzip.compress(html))
            (scope / 'featured-decks/selected.txt').write_text(text)
            later = copy.deepcopy(self.deck)
            later['cards']['sideboard']['Front'] = 2
            result = review_featured(Evidence(root), {'names': {'Front': 'oracle'}}, {'decks': {'1': later}})
            self.assertFalse(result['observations'][0]['later_variant_matches'])
            self.assertEqual(next(iter(result['variants'].values()))['sideboard'], {'oracle': 1})
            self.assertEqual(result['observations'][0]['provenance'], deck)

    def test_output_refuses_existing_directory(self):
        with tempfile.TemporaryDirectory() as directory:
            marker = Path(directory) / 'retained'
            marker.write_text('prior evidence')
            with patch('sys.argv', ['reconcile', '--output', directory]), patch('reconcile_captured_inventory.build', return_value={'summary': {'reason_counts': {}}}):
                with self.assertRaises(FileExistsError):
                    main()
            self.assertEqual(marker.read_text(), 'prior evidence')


if __name__ == '__main__':
    unittest.main()
