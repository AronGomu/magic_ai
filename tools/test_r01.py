"""Focused fail-closed rules adjudication checks; no builds or historical writes."""
import copy
import json
import unittest
from audit_r01 import CONTRACT, ROOT, adjudicate


class R01Tests(unittest.TestCase):
    def setUp(self):
        self.contract = json.loads(CONTRACT.read_text())
        self.case = next(c for c in self.contract['cases'] if c['scenario'] == 'brainstormOne')
        self.diffs = copy.deepcopy(self.case['before']['differences'])
        self.actual = dict(outcome='Winner:Two', library_sizes=[1,0],
                           players=[dict(graveyard=['Brainstorm']),dict(graveyard=[])],
                           live_choices=['put-back'])
        self.natives = {'forge': copy.deepcopy(self.actual), 'xmage': copy.deepcopy(self.actual)}
        self.natives['xmage']['library_sizes'][0] = 0
        self.natives['xmage']['players'][0]['graveyard'] = []

    def adjudicate(self, diffs=None, outcome='Winner:Two', native_outcome='Winner:Two'):
        self.natives['xmage']['outcome'] = native_outcome
        return adjudicate(self.case, self.actual, self.natives,
                          self.diffs if diffs is None else diffs, outcome)

    def test_inventory_is_exact_and_chooser_is_separate(self):
        cases = self.contract['cases']
        self.assertEqual(len({c['scenario'] for c in cases}), 15)
        self.assertEqual([sum(c['group'] == g for c in cases) for g in ('terminal','surgical','supplier')], [7,5,3])
        self.assertIn('dauthi', self.contract['separate_chooser']['path'])

    def test_terminal_disposition_never_claims_raw_equality(self):
        self.assertEqual(self.adjudicate()['status'], 'post-game-container-nonapplicable')
        self.assertFalse(self.adjudicate()['raw_equal'])
        self.assertFalse(self.adjudicate()['behavioral_exemption'])

    def test_changed_missing_or_additional_signature_fails(self):
        for changed in (dict(xmage=[], forge=[]), {**self.diffs, 'new': []}):
            with self.assertRaises(ValueError): self.adjudicate(changed)
        changed = copy.deepcopy(self.diffs)
        changed['xmage'][0]['actual'] = 99
        with self.assertRaises(ValueError): self.adjudicate(changed)
        changed = copy.deepcopy(self.diffs)
        changed['xmage'].append(dict(path='/players/1/life', actual=20, expected=0))
        with self.assertRaises(ValueError): self.adjudicate(changed)

    def test_live_or_changed_outcome_cannot_use_terminal_exemption(self):
        for args in ({'outcome': 'Active'}, {'native_outcome': 'Winner:One'}):
            with self.assertRaises(ValueError): self.adjudicate(**args)

    def test_full_agreement_recomputed_instead_of_trusting_caller_signature(self):
        self.natives['xmage']['live_choices'] = ['incorrect']
        with self.assertRaises(ValueError): self.adjudicate()

    def test_live_reference_defects_stay_required_and_pending(self):
        for case in self.contract['cases']:
            if case['group'] == 'terminal': continue
            result = adjudicate(case, {}, {}, case['before']['differences'])
            self.assertEqual(result['status'], 'required-native-correction-pending')
            self.assertFalse(result['behavioral_exemption'])

    def test_reduced_supplier_fixtures_preserve_actual_replacement_overlap(self):
        f = json.loads((ROOT / 'fixtures/r01/supplierNewControllerOverlap.json').read_text())
        self.assertEqual(len(f['setup']['objects']), 8)
        self.assertEqual({o['card'] for o in f['setup']['objects'][-2:]}, {'Rest in Peace','Leyline of the Void'})
        self.assertFalse(any(o['zone'] == 'Library' for o in f['setup']['objects']))
        self.assertEqual(f['decisions'][5]['action']['ChooseTriggerTarget']['ability'], 11)
        zero = json.loads((ROOT / 'fixtures/r01/surgicalSingleZero.json').read_text())
        self.assertEqual(len(zero['setup']['objects']), 2)
        self.assertEqual(zero['decisions'][-1]['action']['Resolve']['choice']['ExileNamed']['cards'], [])


if __name__ == '__main__':
    unittest.main()
