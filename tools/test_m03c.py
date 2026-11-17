"""Comparator validation with synthetic payloads, never native runtime credit."""
import copy
import unittest
from compare_m03c import compare


class ComparisonTests(unittest.TestCase):
    def payloads(self, blocked=False):
        method='testAttackBattleBlock' if blocked else 'testAttackBattle'
        defense=5 if blocked else 3
        objects=[dict(id=1,card='Invasion of Belenon',owner='One',controller='One',zone='Battlefield',counters={'Defense':defense}),
                 dict(id=2,card='Knight Token',owner='One',controller='One',zone='Battlefield')]
        for seat in (['One','Two'] if blocked else ['One']):
            objects.append(dict(id=len(objects)+1,card='Grizzly Bears',owner=seat,controller=seat,zone='Graveyard' if blocked else 'Battlefield',tapped=True))
        view=dict(state=dict(life=[20,20],public_objects=objects),creatures=[dict(object=2,power=2,toughness=2)],battles=[dict(protector='Two')])
        record=dict(case=dict(source=dict(method=method)),checkpoints=[dict(observations=[copy.deepcopy(view),copy.deepcopy(view)])])
        native=dict(original_method=method,original_assertions_passed=True,checkpoints=[dict(life=[20,20],battlefield=[
            dict(name='Invasion of Belenon',controller='One',protector='Two',defense=defense),dict(name='Knight Token',controller='One',power=2,toughness=2)] + ([] if blocked else [dict(name='Grizzly Bears',controller='One',tapped=True)]),graveyards=[['Grizzly Bears'],['Grizzly Bears']] if blocked else [[],[]])])
        return record,native

    def test_expected_projections(self):
        for blocked in (False,True):
            self.assertEqual(compare(*self.payloads(blocked))['qualified_cards'],0)

    def test_rejects_missing_real_companion(self):
        r,n=self.payloads();n['checkpoints'][0]['battlefield'].pop(1)
        with self.assertRaises(StopIteration):compare(r,n)

    def test_rejects_false_native_pass(self):
        r,n=self.payloads();n['original_assertions_passed']=False
        with self.assertRaises(ValueError):compare(r,n)

    def test_rejects_perspective_tamper(self):
        r,n=self.payloads();r['checkpoints'][0]['observations'][1]['state']['life'][0]=19
        with self.assertRaises(ValueError):compare(r,n)

    def test_rejects_agreed_but_wrong_damage(self):
        r,n=self.payloads();n['checkpoints'][0]['battlefield'][0]['defense']=4
        for v in r['checkpoints'][0]['observations']:v['state']['public_objects'][0]['counters']['Defense']=4
        with self.assertRaises(ValueError):compare(r,n)

    def test_rejects_wrong_original(self):
        r,n=self.payloads();n['original_method']='testDefeated'
        with self.assertRaises(ValueError):compare(r,n)
