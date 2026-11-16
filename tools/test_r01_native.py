"""Search protocol regressions, including same-name cards in distinct zones."""
import copy
import unittest
from verify_r01_native import corrected_searches


class CorrectedSearchTests(unittest.TestCase):
    def setUp(self):
        objects=[dict(id=1,card='Lightning Bolt',owner='Two',zone='Graveyard'),
                 dict(id=2,card='Lightning Bolt',owner='Two',zone='Hand')]
        prompt=dict(actor='One',player='Two',name='Lightning Bolt',cards=objects,candidates=[1,2])
        self.record=dict(case=dict(decisions=[dict(action=dict(Resolve=dict(choice=dict(ExileNamed=dict(cards=[2])))))]),
                         checkpoints=[dict(resolution_prompt=dict(SearchNameAndExile=prompt),
                                           observations=[dict(state=dict(hand_sizes=[0,1],library_sizes=[0,0],public_objects=objects[:1]))])])
        first=dict(actor='One',origins=['Graveyard','Hand','Library'],optional=True,
                   candidate_zones=[dict(card='Lightning Bolt|Two',zone='Graveyard'),dict(card='Lightning Bolt|Two',zone='Hand')],
                   candidates=['Lightning Bolt|Two','Lightning Bolt|Two'],visible=['Lightning Bolt|Two'],selected='Lightning Bolt|Two')
        second={**copy.deepcopy(first),'candidate_zones':[dict(card='Lightning Bolt|Two',zone='Graveyard')],
                'candidates':['Lightning Bolt|Two'],'visible':[],'selected':None}
        self.diagnostics=dict(search_calls=[first,second],shuffles=[0,1])

    def test_selected_zone_inferred_from_actual_candidate_removal(self):
        self.assertEqual(corrected_searches(self.record,self.diagnostics),2)

    def test_identical_name_from_wrong_zone_is_rejected(self):
        self.diagnostics['search_calls'][1]['candidate_zones'][0]['zone']='Hand'
        with self.assertRaises(ValueError):corrected_searches(self.record,self.diagnostics)

    def test_every_actor_candidate_visibility_optional_and_shuffle_field_matters(self):
        for field,value in [('actor','Two'),('optional',False),('visible',[]),('candidates',[])]:
            mutated=copy.deepcopy(self.diagnostics);mutated['search_calls'][0][field]=value
            with self.assertRaises(ValueError,msg=field):corrected_searches(self.record,mutated)
        self.diagnostics['shuffles']=[1,0]
        with self.assertRaises(ValueError):corrected_searches(self.record,self.diagnostics)

    def test_missing_extra_and_early_cancelled_callbacks_fail(self):
        for calls in [self.diagnostics['search_calls'][:1],self.diagnostics['search_calls']*2]:
            with self.assertRaises(ValueError):corrected_searches(self.record,dict(search_calls=calls,shuffles=[0,1]))
        self.diagnostics['search_calls'][0]['selected']=None
        with self.assertRaises(ValueError):corrected_searches(self.record,self.diagnostics)


if __name__=='__main__':unittest.main()
