"""Non-native contract guards; no Rust or Java execution credit."""
import copy
import json
import unittest
from pathlib import Path
from verify_m01_native import differences
ROOT=Path(__file__).resolve().parents[1]

from verify_veil_projections import cases, compare_expected

class VeilImplementationTests(unittest.TestCase):
    def test_native_inputs_are_full_card_casts_with_paid_green_and_explicit_draw_outcomes(self):
        rows=cases();self.assertEqual(len(rows),12)
        for name,c in rows.items():
            self.assertEqual(c['objects'][0]['card'],'Veil of Summer')
            self.assertFalse(any(op['op']=='grant' for op in c['operations']))
            cast=next(o for o in c['operations'] if o.get('key')=='source')
            self.assertEqual(cast['payment'],[0,0,0,0,1,0])
            self.assertEqual(len(c['expected']['checkpoints']),len(c['operations'])+1)
            draw='BlueCounter' in name or 'HistoryAfterCounter' in name or 'BlackResponse' in name
            seat=1 if name.endswith('SeatTwo') else 0
            expected=[2,2];expected[seat]=1 if draw else 2
            self.assertEqual(c['expected']['checkpoints'][-1]['library_sizes'],expected)
            result=compare_expected(c,{e:copy.deepcopy(c['expected']) for e in ['rust','forge','xmage']})
            self.assertFalse(result['execution_verified']);self.assertFalse(result['whole_card_qualified'])
    def test_identical_forged_draw_stack_or_mana_and_missing_engine_fail(self):
        for c in cases().values():
            for mutate in [lambda t:t['checkpoints'][-1]['library_sizes'].__setitem__(0,99),lambda t:t['checkpoints'].pop(),lambda t:t['checkpoints'][0]['mana'][0].__setitem__(4,1)]:
                bad=copy.deepcopy(c['expected']);mutate(bad)
                with self.assertRaises(ValueError): compare_expected(c,{e:copy.deepcopy(bad) for e in ['rust','forge','xmage']})
            with self.assertRaises(ValueError):compare_expected(c,{'rust':c['expected']})
    def test_original_dispositions_close_no_companions_or_translations_implicitly(self):
        d=json.loads((ROOT/'data/references/veil-implementation-dispositions.json').read_text())
        self.assertEqual(len(d['original_methods']),15)
        self.assertEqual(sum(r['owner']=='VEIL' for r in d['original_methods']),3)
        self.assertFalse(d['whole_card_qualified']);self.assertFalse(d['provisional_release_membership_changed'])
        for r in d['original_methods']:
            self.assertEqual(r['original_translation_credit'],0)
            self.assertEqual(r['rust_translation'],'pending');self.assertTrue(r['companion_closure'])
        self.assertEqual({e:p['revision'] for e,p in d['reference_pins'].items()},{e:p['revision'] for e,p in json.loads((ROOT/'data/reference-engines.json').read_text()).items()})
    def test_replay_cases_have_exact_registered_name_and_no_fixture_grant(self):
        for p in (ROOT/'fixtures/veil').glob('*.json'):
            c=json.loads(p.read_text());self.assertEqual(c['schema'],5)
            self.assertEqual(c['setup']['objects'][0]['card'],'Veil of Summer')
            self.assertTrue(any('CastSpell' in d['action'] for d in c['decisions'] if isinstance(d['action'],dict)))
            self.assertIn('Authored',c['source']['method'])

if __name__=='__main__':unittest.main()
