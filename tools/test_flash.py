import copy
import json
import unittest

from compare_damage_scenarios import ROOT, compare, normalize, reference_results, sha
from verify_flash_upgrade import BASELINE, NEW_TURNS, unchanged_match, unchanged_rules


class FlashEvidenceTests(unittest.TestCase):
    def test_seven_complete_native_projections_and_trigger_timing(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/flash').glob('*.json')}
        self.assertEqual(len(inputs), 7)
        refs = {e: reference_results(ROOT, e, inputs, 'flash')[0] for e in ('xmage', 'forge')}
        report = json.loads((ROOT / 'artifacts/differential/flash-comparison.json').read_text())
        self.assertEqual({r['scenario'] + '.json' for r in report['cases']}, set(inputs))
        for row in report['cases']:
            path = ROOT / row['rust_recording']
            self.assertEqual(sha(path), row['rust_recording_sha256'])
            actual = normalize(json.loads(path.read_text()), 'flash')
            expected = {e: values[row['scenario'] + '.json'] for e, values in refs.items()}
            self.assertEqual(compare(actual, expected), {k: row[k] for k in ('equal', 'matches', 'actual', 'references', 'differences')})
            self.assertTrue(row['equal'])
            changed = copy.deepcopy(actual)
            changed['after_entry']['stack_size'] += 1
            self.assertFalse(compare(changed, expected)['equal'])
            changed = copy.deepcopy(actual)
            changed['players'][0]['life'] -= 1
            self.assertFalse(compare(changed, expected)['equal'])

    def test_schema_upgrade_never_discards_case_checkpoint_or_prompt_changes(self):
        baseline = json.loads((ROOT / BASELINE).read_text())
        row = next(r for r in baseline['scenarios'] if r['family'] == 'control')
        old = json.loads((ROOT / row['recording']).read_text())
        new = copy.deepcopy(old)
        new.update(schema=23, engine_source_hash='new-engine', content_hash=NEW_TURNS)
        unchanged_rules(old, new, 'new-engine')
        for field in ('case', 'checkpoints', 'schema', 'content_hash', 'engine_source_hash'):
            changed = copy.deepcopy(new)
            changed[field] = None
            with self.assertRaises(ValueError, msg=field):
                unchanged_rules(old, changed, 'new-engine')
        changed = copy.deepcopy(new)
        changed['checkpoints'][0]['priority_prompt'] = None
        with self.assertRaises(ValueError):
            unchanged_rules(old, changed, 'new-engine')
        changed = copy.deepcopy(old)
        changed['schema'] = 21
        with self.assertRaises(ValueError):
            unchanged_rules(changed, new, 'new-engine')

    def test_match_upgrade_keeps_decisions_results_and_nested_game_state(self):
        baseline = json.loads((ROOT / BASELINE).read_text())
        old = json.loads((ROOT / baseline['featured_match']['recording']).read_text())
        new = copy.deepcopy(old)
        new.update(match_source_hash='a' * 64, engine_source_hash='new-engine', content_hash=NEW_TURNS)
        for event in new['events']:
            if 'Game' in event:
                event['Game'].update(schema=23, engine_source_hash='new-engine', content_hash=NEW_TURNS)
        unchanged_match(old, new, 'new-engine')
        for field in ('config', 'result'):
            changed = copy.deepcopy(new)
            changed[field] = None
            with self.assertRaises(ValueError):
                unchanged_match(old, changed, 'new-engine')
        changed = copy.deepcopy(new)
        changed['events'][0] = {'Decision': None}
        with self.assertRaises(ValueError):
            unchanged_match(old, changed, 'new-engine')
        changed = copy.deepcopy(new)
        game = next(e['Game'] for e in changed['events'] if 'Game' in e)
        game['checkpoints'][0]['state_hash'] = 'changed'
        with self.assertRaises(ValueError):
            unchanged_match(old, changed, 'new-engine')


if __name__ == '__main__':
    unittest.main()
