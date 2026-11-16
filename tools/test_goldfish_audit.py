import copy
import json
import shutil
import tempfile
import unittest
from pathlib import Path
from audit_goldfish import ROOT, audit
from collect_deckscout import digest


class GoldfishAuditTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.directory = Path(self.temp.name)
        source = ROOT / 'data/corpus/goldfish'
        inventory = json.loads((source / 'deck-acquisition.json').read_text())
        identity = '8016122'
        deck = inventory['decks'][identity]
        roster = json.loads((source / 'roster.json').read_text())
        roster['archetypes'] = {path: {**row, 'decks': {identity: row['decks'][identity]}}
            for path, row in roster['archetypes'].items() if identity in row['decks']}
        raw = json.dumps(roster).encode()
        (self.directory / 'roster.json').write_bytes(raw)
        self.inventory = {**inventory, 'roster_sha256': digest(raw), 'expected_decks': 1,
            'decks': {identity: deck}, 'failures': [], 'deck_contents_complete': True,
            'source_anomalies': {identity: deck['source_deck_size']}}
        key = digest(deck['widget_source'].encode())
        (self.directory / 'widgets').mkdir()
        for suffix in ('.json', '.html.gz'):
            shutil.copyfile(source / 'widgets' / (key + suffix), self.directory / 'widgets' / (key + suffix))

    def test_offline_reparse_preserves_anomaly_and_never_certifies_scope(self):
        result = audit(self.directory, self.inventory)
        self.assertEqual(result['checked'], 1)
        self.assertTrue(result['acquisition_complete'])
        self.assertFalse(result['complete_all_variants'])
        self.assertEqual(result['source_anomalies']['8016122']['main'], 57)

    def test_changed_cards_roster_hash_and_review_flags_are_rejected(self):
        for change in ('card', 'hash', 'membership', 'anomalies', 'complete'):
            with self.subTest(change=change):
                inventory = copy.deepcopy(self.inventory)
                deck = inventory['decks']['8016122']
                if change == 'card': deck['cards']['main']['Island'] += 1
                if change == 'hash': inventory['roster_sha256'] = 'bad'
                if change == 'membership': deck['membership_consistent'] = False
                if change == 'anomalies': inventory['source_anomalies'] = {}
                if change == 'complete': inventory['deck_contents_complete'] = False
                with self.assertRaises(ValueError): audit(self.directory, inventory)


if __name__ == '__main__':
    unittest.main()
