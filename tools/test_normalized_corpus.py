import unittest
from build_corpus import assemble,normalize_deck
class NormalizedCorpusTests(unittest.TestCase):
    def test_primary_source_anomaly_is_preserved_and_partial_inventory_is_not_complete(self):
        deck={'player':'Player','platform':'Unverified','event':'Event','event_date':'2026-11-01',
              'source':'source','source_sha256':'hash','source_archetype':'Azorius Tempo',
              'archetype_path':'/archetype/unique-id','roster_memberships':['/archetype/other-id'],
              'membership_consistent':False,'source_deck_size':{'main':57,'sideboard':14,'issues':['short main deck']},
              'cards':{'main':{'Forest':57},'sideboard':{'Forest':14}}}
        inventory={'start':'2026-10-16','end':'2026-11-14','decks':{'1':deck},'expected_decks':2,
                   'roster_enumeration_complete':True,'deck_contents_complete':False}
        result=assemble({'goldfish':inventory},{'names':{'Forest':'forest'}})
        self.assertEqual(len(result['submissions']),1)
        self.assertEqual(next(iter(result['variants'].values()))['cards']['main'],{'forest':57})
        observation=next(iter(result['submissions'].values()))['observations'][0]
        self.assertEqual(observation['source_deck_size'],deck['source_deck_size'])
        self.assertEqual(observation['archetype_path'],'/archetype/unique-id')
        self.assertEqual(len(result['source_review']),4)
        self.assertEqual(result['acquisition_gaps'][0]['reason'],'primary deck contents incomplete')
        inventory['deck_contents_complete']=True
        self.assertTrue(assemble({'goldfish':inventory},{'names':{'Forest':'forest'}})['acquisition_gaps'])
        inventory['expected_decks']=1
        complete=assemble({'goldfish':inventory},{'names':{'Forest':'forest'}})
        self.assertFalse(complete['acquisition_gaps'])
        self.assertFalse(complete['complete_all_variants'])
        self.assertTrue(complete['source_review'])
    def test_alias_quantities_merge(self):
        self.assertEqual(normalize_deck({'main':{'Front':2,'Front // Back':2},'sideboard':{}},{'Front':'id','Front // Back':'id'}),{'main':{'id':4},'sideboard':{}})
    def test_unknown_names_fail(self):
        with self.assertRaisesRegex(ValueError,'Unresolved'):normalize_deck({'main':{'Missing':1},'sideboard':{}},{})
    def test_same_variant_different_events_keeps_submissions(self):
        base={'player':'Player','platform':'Paper','event':'Event','event_date':'2026-11-01','source_sha256':'hash','source_archetype':'Lands','cards':{'main':{'Forest':60},'sideboard':{}}}
        decks=[dict(base,source='https://example/one',event_source='event1'),dict(base,source='https://example/two',event_source='event2')]
        result=assemble({'fixture':{'start':'2026-10-16','end':'2026-11-14','decks':decks}},{'names':{'Forest':'forest'}})
        self.assertEqual(len(result['submissions']),2)
        self.assertEqual(len(result['variants']),1)
        self.assertFalse(result['complete_all_variants'])
        self.assertEqual(len(result['taxonomy_pending']),1)
    def test_duplicate_source_keeps_one_submission(self):
        deck={'player':'Player','platform':'Paper','event':'Event','event_date':'2026-11-01','source':'source','source_sha256':'hash','source_archetype':'Lands','cards':{'main':{'Forest':60},'sideboard':{}}}
        result=assemble({'fixture':{'start':'2026-10-16','end':'2026-11-14','decks':[deck,deck]}},{'names':{'Forest':'forest'}})
        self.assertEqual(len(result['submissions']),1)
        self.assertEqual(len(next(iter(result['submissions'].values()))['observations']),1)
if __name__=='__main__':unittest.main()
