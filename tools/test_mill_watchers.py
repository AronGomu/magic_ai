"""Preservation comparison must reject changed engine behavior, not normalize it."""
import copy
import json
import unittest
from compare_damage_scenarios import ROOT
from verify_mill_watchers_upgrade import compare_record, OLD_CONTENT, OLD_ENGINE, DAMAGE


class MillUpgradeTests(unittest.TestCase):
    def setUp(self):
        rows = json.loads((ROOT / 'artifacts/dauthi-readiness-combined-native.json').read_text())['scenarios']
        row = next(r for r in rows if r['scenario'] == 'dauthiBattlefield')
        self.old = json.loads((ROOT / row['path']).read_text())
        self.hashes = {'prior_turns': OLD_CONTENT, 'turns': 'new-content', 'damage': DAMAGE, 'engine': 'new-engine'}
        self.new = copy.deepcopy(self.old)
        self.new.update(schema=39, engine_source_hash='new-engine', content_hash='new-content')

    def test_only_validated_binding_headers_can_differ(self):
        compare_record(self.old, self.new, self.hashes)
        for key, value in [('schema', 38), ('engine_source_hash', OLD_ENGINE), ('content_hash', OLD_CONTENT)]:
            changed = copy.deepcopy(self.new)
            changed[key] = value
            with self.assertRaises(AssertionError):
                compare_record(self.old, changed, self.hashes)

    def test_old_binding_must_also_be_valid(self):
        for key, value in [('schema', 37), ('engine_source_hash', 'forged'), ('content_hash', 'forged')]:
            changed = copy.deepcopy(self.old)
            changed[key] = value
            with self.assertRaises(AssertionError):
                compare_record(changed, self.new, self.hashes)

    def test_state_hash_and_observations_cannot_change(self):
        for mutate in [lambda cp: cp.update(state_hash='0'*64),
                       lambda cp: cp['observations'][0]['state']['life'].__setitem__(0, 99)]:
            changed = copy.deepcopy(self.new)
            mutate(changed['checkpoints'][0])
            with self.assertRaises(AssertionError):
                compare_record(self.old, changed, self.hashes)

    def test_decisions_cannot_change(self):
        changed = copy.deepcopy(self.new)
        changed['case']['decisions'][0]['actor'] = 'Two'
        with self.assertRaises(AssertionError):
            compare_record(self.old, changed, self.hashes)

    def test_prompts_and_checkpoint_counts_cannot_change(self):
        changed = copy.deepcopy(self.new)
        cp = next(cp for cp in changed['checkpoints'] if cp['resolution_prompt'])
        cp['resolution_prompt'] = None
        with self.assertRaises(AssertionError):
            compare_record(self.old, changed, self.hashes)
        changed = copy.deepcopy(self.new)
        changed['checkpoints'].pop()
        with self.assertRaises(AssertionError):
            compare_record(self.old, changed, self.hashes)

    def test_four_original_cases_retain_exact_upstream_attribution(self):
        root = ROOT / 'fixtures/mill-watchers'
        originals = [json.loads(p.read_text()) for p in root.glob('*.json')]
        originals = [c for c in originals if c['source']['engine'] == 'xmage']
        expected = {(c,m) for c in ['GlowingOne','InfestingRadroach'] for m in ['test_MillSelf','test_MillOpponent']}
        actual = {(c['source']['file'].split('/')[-1].removesuffix('Test.java'), c['source']['method']) for c in originals}
        self.assertEqual(actual, expected)
        self.assertEqual(len(originals),4)
        for c in originals:
            self.assertEqual(c['source']['revision'],'688ee53a9a2dc4646bf0588cd900f2ab91ca45e8')
            self.assertEqual(c['source']['license'],'MIT')


if __name__ == '__main__':
    unittest.main()
