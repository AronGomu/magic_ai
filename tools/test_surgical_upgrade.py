"""Reject replay changes beyond the explicitly bound schema/source/content update."""
import copy
import json
import unittest

from compare_damage_scenarios import ROOT
from verify_surgical_upgrade import compare_record


class SurgicalUpgradeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.audit = json.loads((ROOT / 'artifacts/surgical-upgrade-regression/verification.json').read_text())
        cls.baseline = json.loads((ROOT / 'artifacts/revolt-evidence.json').read_text())
        cls.records = []
        # Exercise both the unchanged damage catalogue and expanded turn catalogue.
        for family in ('/damage/', '/thoughtseize/'):
            row = next(r for r in cls.audit['scenarios'] if family in r['path'])
            cls.records.append((json.loads((ROOT / row['previous']).read_text()),
                                json.loads((ROOT / row['path']).read_text())))

    def check(self, old, new):
        compare_record(old, new, self.baseline, self.audit['content_hashes'])

    def test_verified_old_trajectories_accept_only_bound_header_update(self):
        for old, new in self.records:
            self.check(old, new)

    def test_wrong_old_or_new_schema_source_and_content_are_rejected(self):
        for old, new in self.records:
            for side in ('old', 'new'):
                for key, value in (('schema', 28), ('engine_source_hash', 'wrong'),
                                   ('content_hash', 'wrong')):
                    with self.subTest(flow=old['case']['flow'], side=side, key=key):
                        before, after = copy.deepcopy(old), copy.deepcopy(new)
                        (before if side == 'old' else after)[key] = value
                        with self.assertRaises(AssertionError):
                            self.check(before, after)

    def test_case_hash_observation_and_prompt_changes_are_rejected(self):
        old, new = self.records[1]
        altered = []
        changed = copy.deepcopy(new)
        changed['case']['decisions'][0]['actor'] = ('Two' if changed['case']['decisions'][0]['actor'] == 'One' else 'One')
        altered.append(changed)
        changed = copy.deepcopy(new)
        changed['checkpoints'][0]['state_hash'] = '0' * 64
        altered.append(changed)
        changed = copy.deepcopy(new)
        changed['checkpoints'][0]['observations'][0]['state']['life'][0] += 1
        altered.append(changed)
        changed = copy.deepcopy(new)
        changed['checkpoints'][0]['resolution_prompt'] = {'ForgedPrivatePrompt': {}}
        altered.append(changed)
        changed = copy.deepcopy(new)
        changed['checkpoints'].pop()
        altered.append(changed)
        for index, changed in enumerate(altered):
            with self.subTest(mutation=index), self.assertRaises(AssertionError):
                self.check(old, changed)


if __name__ == '__main__':
    unittest.main()
