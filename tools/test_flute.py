import copy
import json
import unittest

from compare_damage_scenarios import ROOT, compare, normalize, reference_results, sha
from verify_flute_upgrade import BASELINE, NEW_TURNS, load_baseline, unchanged_match, unchanged_rules


class FluteUpgradeTests(unittest.TestCase):
    def test_native_naming_costs_mana_and_nonmana_restrictions(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/flute').glob('*.json')}
        self.assertEqual(len(inputs), 12)
        refs = {e: reference_results(ROOT, e, inputs, 'flute')[0] for e in ('xmage', 'forge')}
        report = json.loads((ROOT / 'artifacts/differential/flute-comparison.json').read_text())
        self.assertEqual({r['scenario'] + '.json' for r in report['cases']}, set(inputs))
        for row in report['cases']:
            path = ROOT / row['rust_recording']
            self.assertEqual(sha(path), row['rust_recording_sha256'])
            actual = normalize(json.loads(path.read_text()), 'flute')
            expected = {e: values[row['scenario'] + '.json'] for e, values in refs.items()}
            self.assertEqual(compare(actual, expected), {k: row[k] for k in ('equal', 'matches', 'actual', 'references', 'differences')})
            self.assertTrue(row['equal'])
            self.assertEqual(len(actual['entries']), 2 if row['scenario'] == 'fluteDoubleTax' else 1)
            for choice in actual['name_choices']:
                self.assertTrue(choice['admitted'])
                self.assertFalse(choice['source_on_battlefield'])
            for field, value in [('selected', 'Island'), ('admitted', False), ('source_on_battlefield', True)]:
                changed = copy.deepcopy(actual)
                changed['name_choices'][0][field] = value
                self.assertFalse(compare(changed, expected)['equal'], field)
            changed = copy.deepcopy(actual)
            changed['casts'][0]['mana'][0][5] += 1
            self.assertFalse(compare(changed, expected)['equal'])
            changed = copy.deepcopy(actual)
            changed['entries'][0]['named_permanents'] = []
            self.assertFalse(compare(changed, expected)['equal'])
            if row['scenario'] == 'fluteStopsWasteland':
                self.assertTrue(actual['activation_before'])
                self.assertFalse(actual['activation_after'])
            if row['scenario'] == 'fluteManaPetal':
                self.assertEqual(actual['mana'][0], [0, 1, 0, 0, 0, 0])
            if row['scenario'] == 'fluteRemoved':
                self.assertEqual(actual['named_permanents'], [])

    def test_public_names_and_restrictions_must_agree_between_players(self):
        report = json.loads((ROOT / 'artifacts/differential/flute-comparison.json').read_text())
        row = next(r for r in report['cases'] if r['scenario'] == 'fluteTaxesBolt')
        record = json.loads((ROOT / row['rust_recording']).read_text())
        for field in ('named_card_restrictions', 'public_objects'):
            changed = copy.deepcopy(record)
            checkpoint = next(c for c in changed['checkpoints'] if c['observations'][0].get('named_card_restrictions'))
            other = checkpoint['observations'][1]
            if field == 'named_card_restrictions':
                other[field][0]['name'] = 'Island'
            else:
                next(o for o in other['state'][field] if o.get('chosen_name'))['chosen_name'] = 'Island'
            with self.assertRaises(ValueError):
                normalize(changed, 'flute')

    def test_schema_upgrade_never_discards_case_checkpoint_or_prompt_changes(self):
        baseline = load_baseline(json.loads((ROOT / BASELINE).read_text()))
        row = next(r for r in baseline['scenarios'] if r['family'] == 'control')
        old = json.loads((ROOT / row['recording']).read_text())
        new = copy.deepcopy(old)
        new.update(schema=28, engine_source_hash='new-engine', content_hash=NEW_TURNS)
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
        changed['schema'] = 26
        with self.assertRaises(ValueError):
            unchanged_rules(changed, new, 'new-engine')

    def test_match_upgrade_keeps_decisions_results_and_nested_game_state(self):
        baseline = load_baseline(json.loads((ROOT / BASELINE).read_text()))
        old = json.loads((ROOT / baseline['featured_match']['recording']).read_text())
        new = copy.deepcopy(old)
        new.update(match_source_hash='a' * 64, engine_source_hash='new-engine', content_hash=NEW_TURNS)
        for event in new['events']:
            if 'Game' in event:
                event['Game'].update(schema=28, engine_source_hash='new-engine', content_hash=NEW_TURNS)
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


if __name__ == "__main__":
    unittest.main()
