import gzip,hashlib,json,unittest
from pathlib import Path
from bs4 import BeautifulSoup
from collect_mtgtop8 import index_events,event_decks,parse_deck
ROOT=Path(__file__).resolve().parents[1]/'data/corpus/mtgtop8/sources'
def archived(url):
    key=hashlib.sha256(url.encode()).hexdigest()
    meta=json.loads((ROOT/(key+'.json')).read_text())
    data=gzip.decompress((ROOT/(key+'.html.gz')).read_bytes())
    if hashlib.sha256(data).hexdigest()!=meta['sha256']:raise ValueError('Corrupt fixture')
    return BeautifulSoup(data,'html.parser',from_encoding='iso-8859-1')
class MTGTop8Tests(unittest.TestCase):
    def test_index_date_and_platform(self):
        events=index_events(archived('https://www.mtgtop8.com/format?f=LE&meta=39'))
        paper=events['https://www.mtgtop8.com/event?e=93493&f=LE']
        self.assertEqual(paper['date'],'2026-11-07')
        self.assertEqual(paper['platform'],'Paper')
        self.assertTrue(any(e['platform']=='MTG Online' for e in events.values()))
    def test_event_roster(self):
        entries=event_decks(archived('https://www.mtgtop8.com/event?e=93493&f=LE'))
        self.assertEqual(len(entries),16)
        self.assertEqual(entries['910203']['player'],'Daniel Martins')
        self.assertEqual(entries['910203']['source_archetype'],'Doomsday')
    def test_deck_counts_and_sections(self):
        deck=parse_deck(archived('https://www.mtgtop8.com/event?e=93493&f=LE'))
        self.assertEqual(sum(deck['main'].values()),60)
        self.assertEqual(sum(deck['sideboard'].values()),15)
        self.assertEqual(deck['main']['Ancient Tomb'],4)
        self.assertEqual(deck['sideboard']['Magus of the Moon'],3)
    def test_wrong_deck_page_rejected(self):
        soup=archived('https://www.mtgtop8.com/event?e=93493&f=LE')
        with self.assertRaisesRegex(ValueError,'not the requested deck'):parse_deck(soup,'910203')
    def test_completed_inventory_counts_and_deck_identities(self):
        inventory=json.loads((ROOT.parent/'inventory.json').read_text())
        self.assertTrue(inventory['index_exhausted'])
        self.assertEqual(inventory['failures'],[])
        self.assertEqual(sum(e['expected_published_lists'] for e in inventory['events'].values()),len(inventory['decks']))
        for event in inventory['events'].values():
            self.assertEqual(event['expected_published_lists'],event['recovered_lists'])
        for key,deck in inventory['decks'].items():
            self.assertEqual(parse_deck(archived(deck['source']),key),deck['cards'],deck['source'])
    def test_missing_card_row_rejected(self):
        soup=archived('https://www.mtgtop8.com/event?e=93493&f=LE')
        soup.select_one('.deck_line').decompose()
        with self.assertRaisesRegex(ValueError,'counts disagree'):parse_deck(soup)
if __name__=='__main__':unittest.main()
