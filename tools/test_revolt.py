import copy
import json
import unittest

from compare_damage_scenarios import ROOT, normalize, reference_results, sha


class RevoltProjectionTests(unittest.TestCase):
    def test_native_results_bind_inputs_outputs_and_rust_projections(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/revolt').glob('*.json')}
        native = {engine: reference_results(ROOT, engine, inputs, 'revolt') for engine in ('xmage', 'forge')}
        report = json.loads((ROOT / 'artifacts/differential/revolt-comparison.json').read_text())
        self.assertEqual(len(inputs), 8)
        self.assertEqual({engine: receipt for engine, (_, receipt) in native.items()}, report['reference_receipts'])
        self.assertEqual({r['scenario'] + '.json' for r in report['cases']}, set(inputs))
        for row in report['cases']:
            path = ROOT / row['rust_recording']
            self.assertEqual(sha(path), row['rust_recording_sha256'])
            record = json.loads(path.read_text())
            for refs, _ in native.values():
                self.assertEqual(normalize(record, 'revolt'), refs[row['scenario'] + '.json'])
            forged = copy.deepcopy(record)
            for view in forged['checkpoints'][-1]['observations']:
                view['permanent_left_battlefield_this_turn'][0] = not view['permanent_left_battlefield_this_turn'][0]
            for refs, _ in native.values():
                self.assertNotEqual(normalize(forged, 'revolt'), refs[row['scenario'] + '.json'])

    def test_inconsistent_public_history_is_rejected(self):
        report = json.loads((ROOT / 'artifacts/differential/revolt-comparison.json').read_text())
        record = json.loads((ROOT / report['cases'][0]['rust_recording']).read_text())
        view = record['checkpoints'][-1]['observations'][1]
        view['permanent_left_battlefield_this_turn'][0] = not view['permanent_left_battlefield_this_turn'][0]
        with self.assertRaisesRegex(ValueError, 'Revolt history'):
            normalize(record, 'revolt')


if __name__ == '__main__':
    unittest.main()
