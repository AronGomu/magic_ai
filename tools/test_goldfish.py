import gzip
import hashlib
import json
import unittest
from pathlib import Path

from bs4 import BeautifulSoup
from build_goldfish_evidence import parse_ranking, correlate, ROOT
from collect_goldfish_rosters import parse_page
from collect_goldfish_decks import decode_js_string, parse_widget


class GoldfishEvidenceTests(unittest.TestCase):
    def test_original_ranking_keeps_distinct_same_name_ids(self):
        path = ROOT / 'docs/GRILL_2026_11_14_rust_mtg/legacy-scope/ranking-source.html'
        ranking = parse_ranking(BeautifulSoup(path.read_bytes(), 'html.parser'))
        duplicates = [r for r in ranking if r['archetype'] == 'Azorius Tempo']
        self.assertEqual(len(ranking), 60)
        self.assertEqual([r['rank'] for r in duplicates], [20, 43])
        self.assertNotEqual(duplicates[0]['path'], duplicates[1]['path'])

    def test_roster_table_preserves_event_identity_and_pagination(self):
        raw = gzip.decompress((ROOT / 'data/corpus/goldfish-probe/azorius-roster.html.gz').read_bytes())
        rows, next_page = parse_page(BeautifulSoup(raw, 'html.parser'))
        self.assertEqual(rows[0]['deck_id'], '8039093')
        self.assertEqual(rows[0]['event_id'], '67964')
        self.assertEqual(rows[0]['player'], 'Chris_McNasty')
        self.assertTrue(next_page.endswith('?page=2'))
        self.assertEqual(len(rows), len({r['deck_id'] for r in rows}))

    def test_every_archived_roster_reparses_and_matches_hash(self):
        roster = json.loads((ROOT / 'data/corpus/goldfish/roster.json').read_text())
        self.assertEqual(len(roster['archetypes']), 20)
        self.assertEqual(roster['failures'], [])
        for archetype in roster['archetypes'].values():
            parsed = {}
            for page in archetype['pages']:
                key = hashlib.sha256(page['url'].encode()).hexdigest()
                raw = gzip.decompress((ROOT / 'data/corpus/goldfish/sources' / (key + '.html.gz')).read_bytes())
                self.assertEqual(hashlib.sha256(raw).hexdigest(), page['sha256'])
                rows, _ = parse_page(BeautifulSoup(raw, 'html.parser'))
                for row in rows:
                    if roster['start'] <= row['event_date'] <= roster['end']:
                        row['roster_source_sha256'] = page['sha256']
                        parsed[row['deck_id']] = row
            self.assertEqual(parsed, archetype['decks'])
            self.assertTrue(archetype['enumeration_reached_start_boundary'] or archetype['index_exhausted'])

    def test_public_widget_decodes_cards_and_exact_archetype_id(self):
        raw = (ROOT / 'data/corpus/goldfish-probe/8039093-widget.js').read_bytes()
        deck = parse_widget(raw, '8039093')
        self.assertEqual(sum(deck['cards']['main'].values()), 60)
        self.assertEqual(sum(deck['cards']['sideboard'].values()), 15)
        self.assertEqual(deck['player'], 'Chris_McNasty')
        self.assertEqual(deck['archetype_path'], '/archetype/legacy-azorius-tempo-9bd90024-e52f-4284-821d-f037ed910a44')
        self.assertEqual(deck['platform'], 'MTGO')
        with self.assertRaisesRegex(ValueError, 'identity'):
            parse_widget(raw, 'wrong-id')

    def test_repeated_identical_initializer_is_not_multiple_decks(self):
        url = 'https://www.mtggoldfish.com/widgets/deck/js?deckId=8002656'
        path = ROOT / 'data/corpus/goldfish/widgets' / (hashlib.sha256(url.encode()).hexdigest() + '.html.gz')
        deck = parse_widget(gzip.decompress(path.read_bytes()), '8002656')
        self.assertEqual(deck['cards']['main']['Hogaak, Arisen Necropolis'], 4)
        self.assertEqual(deck['player'], 'hayatatsu')

    def test_string_decoder_does_not_evaluate_expressions(self):
        self.assertEqual(decode_js_string(r'"a\n\$\u00e9\x21\\b"'), 'a\n$é!\\b')
        for value in ['"safe" + evil()', r'"\q"', 'not_a_string']:
            with self.assertRaises(ValueError):
                decode_js_string(value)
    def test_published_short_deck_is_preserved_and_flagged_not_repaired(self):
        url = 'https://www.mtggoldfish.com/widgets/deck/js?deckId=8016122'
        path = ROOT / 'data/corpus/goldfish/widgets' / (hashlib.sha256(url.encode()).hexdigest() + '.html.gz')
        deck = parse_widget(gzip.decompress(path.read_bytes()), '8016122')
        self.assertEqual(deck['source_deck_size']['main'], 57)
        self.assertEqual(deck['source_deck_size']['sideboard'], 14)
        self.assertEqual(len(deck['source_deck_size']['issues']), 1)
        self.assertEqual(deck['cards']['main']['Atraxa, Grand Unifier'], 1)

    def test_player_date_match_never_proves_identity_or_merges_variants(self):
        roster = {'archetypes': {'/archetype/a': {'name': 'A', 'decks': {'1': {
            'event_date': '2026-10-31', 'player': 'Person', 'event': 'Event 2026-10-31',
        }}}}}
        union = {'submissions': {str(n): {'event_date': '2026-10-31', 'player': 'Person',
            'event': 'Event', 'variant_id': str(n)} for n in (1, 2)}}
        row = correlate(roster, union)[0]
        self.assertEqual(row['status'], 'ambiguous_variants')
        self.assertEqual(len(row['variant_candidates']), 2)
        self.assertFalse(row['event_identity_verified'])
        self.assertFalse(row['deck_content_verified'])


if __name__ == '__main__':
    unittest.main()
