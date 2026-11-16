import unittest
from build_oracle_catalog import resolve

def card(name, identity, **fields):
    return dict(id='print-'+identity, oracle_id=identity, name=name, **fields)

class BulkOracleTests(unittest.TestCase):
    def test_faces_resolve_to_one_identity(self):
        cards=[card('Front // Back','one',card_faces=[{'name':'Front'},{'name':'Back'}])]
        result=resolve(cards,{'Front','Back','Front // Back'})
        self.assertTrue(result['acquisition_complete'])
        self.assertEqual(result['selected_identity_count'],1)
        self.assertEqual(set(result['names'].values()),{'one'})
        self.assertEqual(result['playable_cards'],[])
    def test_missing_and_ambiguous_are_not_guessed(self):
        cards=[card('First','one',card_faces=[{'name':'Shared'}]),card('Second','two',card_faces=[{'name':'Shared'}])]
        result=resolve(cards,{'Shared','Missing'})
        self.assertFalse(result['acquisition_complete'])
        self.assertEqual(len(result['failures']),2)
        self.assertEqual(result['names'],{})
    def test_token_backlinks_do_not_expand_scope(self):
        cards=[card('Producer','one',all_parts=[{'id':'different-print','name':'Token','component':'token'}]),
               card('Token','token',all_parts=[{'id':'print-other','name':'Unrelated','component':'combo_piece'}]),
               card('Unrelated','other')]
        result=resolve(cards,{'Producer'})
        self.assertEqual(set(result['objects']),{'one','token'})
        self.assertEqual(result['reference_edges'],[{'source':'one','target':'token','component':'token'}])
        self.assertTrue(result['acquisition_complete'])
        self.assertFalse(result['semantic_reference_closure_verified'])
    def test_exact_name_beats_face_alias_and_art_series(self):
        cards=[card('Brainstorm','spell'),card('Other // Brainstorm','other',card_faces=[{'name':'Brainstorm'}]),card('Brainstorm // Brainstorm','art',layout='art_series',card_faces=[{'name':'Brainstorm'}])]
        result=resolve(cards,{'Brainstorm'})
        self.assertEqual(result['names'],{'Brainstorm':'spell'})
        self.assertTrue(result['acquisition_complete'])

    def test_source_single_slash_matches_split_name(self):
        result=resolve([card('Fire // Ice','split')],{'Fire / Ice'})
        self.assertEqual(result['names'],{'Fire / Ice':'split'})

    def test_token_copy_is_not_a_deck_card(self):
        result=resolve([card('Ornithopter','card'),card('Ornithopter','token',layout='token')],{'Ornithopter'})
        self.assertEqual(result['names'],{'Ornithopter':'card'})

    def test_reviewed_override_requires_existing_identity(self):
        with self.assertRaises(ValueError):
            resolve([card('A','one')],{'Alias'},overrides={'Alias':{'oracle_id':'missing','reason':'test'}})

    def test_duplicate_identity_rejected(self):
        with self.assertRaises(ValueError):resolve([card('A','one'),card('B','one')],{'A'})
if __name__=='__main__':unittest.main()
