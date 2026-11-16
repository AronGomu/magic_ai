"""Offline regression checks for archived corpus acquisition."""
import gzip, hashlib, json, unittest
from pathlib import Path
from collect_deckscout import deck_rows
ROOT=Path(__file__).resolve().parents[1]
class CorpusTests(unittest.TestCase):
    def test_duplicate_rows_and_sideboard(self):
        rows=deck_rows('30 Island\n30 Island\n\n1 Lightning Bolt\n2 Lightning Bolt\n')
        self.assertEqual(rows,{'main':{'Island':60},'sideboard':{'Lightning Bolt':3}})
    def test_bad_lists_rejected(self):
        for text in ('4 Island','60 Island\n\n16 Mountain','60 Island\ninvalid','0 Island'):
            with self.assertRaises(ValueError): deck_rows(text)
    def test_frozen_sources_unmodified(self):
        for path,expected in json.loads((ROOT/'data/source-manifest.json').read_text()).items():
            self.assertEqual(hashlib.sha256((ROOT/path).read_bytes()).hexdigest(),expected,path)
    def test_mtgo_inventory_matches_archives(self):
        root=ROOT/'data/corpus/deckscout'
        inventory=json.loads((root/'inventory.json').read_text())
        self.assertFalse(inventory['complete_all_variants'])
        self.assertTrue(inventory['enumeration_reached_start_boundary'])
        self.assertEqual(inventory['failures'],[])
        self.assertEqual(sum(e['expected_decks'] for e in inventory['events'].values()),len(inventory['decks']))
        sources={}
        for meta in (root/'sources').glob('*.json'):
            m=json.loads(meta.read_text());body=gzip.decompress(meta.with_suffix('.html.gz').read_bytes())
            self.assertEqual(hashlib.sha256(body).hexdigest(),m['sha256'])
            sources[m['sha256']]=m
        for deck in inventory['decks']:
            self.assertIn(deck['source_sha256'],sources)
            self.assertLessEqual(inventory['start'],deck['event_date'])
            self.assertLessEqual(deck['event_date'],inventory['end'])
            canonical=json.dumps(deck['cards'],sort_keys=True,separators=(',',':')).encode()
            self.assertEqual(hashlib.sha256(canonical).hexdigest(),deck['variant_sha256'])
if __name__=='__main__':unittest.main()
