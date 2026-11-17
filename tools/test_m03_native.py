"""Negative checks for the bounded M03 checkpoint contract, no native credit."""
import copy
import unittest
from verify_m03_native import compare_domains, compare_original, domains_expected, original_expected

class M03ContractTests(unittest.TestCase):
    def test_exact_domain_contract_and_real_original_stages(self):
        self.assertEqual(compare_domains({e:domains_expected() for e in ['rust','xmage','forge']})['checkpoints'],5)
        self.assertEqual(compare_original(original_expected(),original_expected())['checkpoints'],4)

    def test_missing_engine_checkpoint_and_illegal_heat_target_fail(self):
        for mutate in [lambda p:p.pop('forge'),lambda p:p['xmage'].pop(),lambda p:p['forge'][0]['candidates']['Unholy Heat'].append('Invasion of Belenon'),lambda p:p['rust'][1]['candidates']['Lightning Bolt'].remove('Jace Beleren'),lambda p:p['xmage'][4].update(loyalty=3),lambda p:p['forge'][4].update(protector='One')]:
            p={e:domains_expected() for e in ['rust','xmage','forge']};mutate(p)
            with self.assertRaises(ValueError):compare_domains(p)

    def test_siege_substitution_early_death_wrong_owner_and_missing_tokens_fail(self):
        for stage,field,value in [('entered','defense',5),('defeated','siege_zone','Graveyard'),('defeated','protector',None),('stifle','stack_size',1),('final','siege_zone','Exile'),('final','thopters',[]),('final','graveyard',['Explosive Impact','Stifle'])]:
            p=copy.deepcopy(original_expected());p[stage][field]=value
            with self.assertRaises(ValueError):compare_original(original_expected(),p)

if __name__=='__main__':unittest.main()
