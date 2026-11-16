import copy
import json
import unittest

from compare_damage_scenarios import ROOT, compare, normalize, reference_results, sha
from verify_thoughtseize_upgrade import BASELINE, NEW_TURNS, load_baseline, unchanged_match, unchanged_rules


class ThoughtseizeEvidenceTests(unittest.TestCase):
    def test_native_reveals_choices_life_loss_and_countered_spell(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/thoughtseize').glob('*.json')}
        self.assertEqual(len(inputs), 8)
        refs = {e: reference_results(ROOT, e, inputs, 'thoughtseize')[0] for e in ('xmage', 'forge')}
        report = json.loads((ROOT / 'artifacts/differential/thoughtseize-comparison.json').read_text())
        self.assertEqual({r['scenario'] + '.json' for r in report['cases']}, set(inputs))
        for row in report['cases']:
            path = ROOT / row['rust_recording']
            self.assertEqual(sha(path), row['rust_recording_sha256'])
            record = json.loads(path.read_text())
            actual = normalize(record, 'thoughtseize')
            expected = {e: values[row['scenario'] + '.json'] for e, values in refs.items()}
            self.assertEqual(compare(actual, expected), {k: row[k] for k in ('equal', 'matches', 'actual', 'references', 'differences')})
            self.assertTrue(row['equal'])
            self.assertEqual(actual['players'][0]['life'], 20 if row['scenario'] == 'seizeCountered' else 18)
            if actual['discard_request']:
                for field, value in [('actor','Two'), ('candidates',[]), ('selected','Island'), ('life_before',18)]:
                    changed = copy.deepcopy(actual)
                    changed['discard_request'][field] = value
                    self.assertFalse(compare(changed, expected)['equal'], field)
            if actual['reveal_request']:
                changed = copy.deepcopy(record)
                checkpoint = next(c for c in changed['checkpoints'] if c.get('resolution_prompt') and 'RevealHandDiscardNonland' in c['resolution_prompt'])
                checkpoint['observations'][1]['revealed_hand'] = []
                with self.assertRaisesRegex(ValueError, 'Revealed hand differs'):
                    normalize(changed, 'thoughtseize')
            changed = copy.deepcopy(actual)
            changed['players'][0]['life'] -= 1
            self.assertFalse(compare(changed, expected)['equal'])

    def test_schema_upgrade_never_discards_case_checkpoint_or_prompt_changes(self):
        baseline = load_baseline(json.loads((ROOT / BASELINE).read_text()))
        row = next(r for r in baseline['scenarios'] if r['family'] == 'control')
        old = json.loads((ROOT / row['recording']).read_text())
        new = copy.deepcopy(old)
        new.update(schema=27, engine_source_hash='new-engine', content_hash=NEW_TURNS)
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
        changed['schema'] = 25
        with self.assertRaises(ValueError):
            unchanged_rules(changed, new, 'new-engine')

    def test_match_upgrade_keeps_decisions_results_and_nested_game_state(self):
        baseline = load_baseline(json.loads((ROOT / BASELINE).read_text()))
        old = json.loads((ROOT / baseline['featured_match']['recording']).read_text())
        new = copy.deepcopy(old)
        new.update(match_source_hash='a' * 64, engine_source_hash='new-engine', content_hash=NEW_TURNS)
        for event in new['events']:
            if 'Game' in event:
                event['Game'].update(schema=27, engine_source_hash='new-engine', content_hash=NEW_TURNS)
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
