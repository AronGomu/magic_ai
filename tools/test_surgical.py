"""Keep Surgical evidence and explicitly diagnosed native differences fail-closed."""
import copy
import json
import shutil
import tempfile
import unittest
from pathlib import Path

from compare_damage_scenarios import ROOT, ENGINES, reference_results, sha
from compare_surgical_scenarios import SIGNATURES, check_diagnostics, check_differences
from surgical_projection import projection


class SurgicalComparisonTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.report = json.loads((ROOT / 'artifacts/differential/surgical-comparison.json').read_text())
        cls.signatures = json.loads(SIGNATURES.read_text())
        cls.rows = {r['scenario']: r for r in cls.report['cases']}

    def record(self, name):
        return json.loads((ROOT / self.rows[name]['rust_recording']).read_text())

    def test_all_nine_receipts_projections_and_diagnostics_remain_bound(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/surgical').glob('*.json')}
        self.assertEqual(set(inputs), {name + '.json' for name in self.rows})
        self.assertEqual(len(inputs), 9)
        self.assertEqual(sum(r['equal'] for r in self.rows.values()), 3)
        self.assertEqual(self.report['exact_per_engine'], {'xmage': 8, 'forge': 3})
        for path, digest in self.report['comparison_sources'].items():
            self.assertEqual(sha(ROOT / path), digest)
        for engine in ('xmage', 'forge'):
            results, receipt = reference_results(ROOT, engine, inputs, 'surgical')
            self.assertEqual(receipt, self.report['reference_receipts'][engine])
            for name, row in self.rows.items():
                record = self.record(name)
                self.assertEqual(sha(ROOT / row['rust_recording']), row['rust_recording_sha256'])
                self.assertEqual(projection(record), row['actual'])
                self.assertEqual(results[name + '.json']['projection'], row['references'][engine])
                check_differences(name, engine, row['actual'], row['references'][engine], self.signatures)
                check_diagnostics(record, engine, results[name + '.json']['native_diagnostics'])

    def test_changed_rust_or_native_state_is_not_hidden_by_known_discrepancies(self):
        for name, row in self.rows.items():
            for engine in ('xmage', 'forge'):
                for change_rust in (True, False):
                    actual, expected = copy.deepcopy(row['actual']), copy.deepcopy(row['references'][engine])
                    (actual if change_rust else expected)['players'][0]['life'] += 1
                    with self.subTest(name=name, engine=engine, rust=change_rust), self.assertRaises(ValueError):
                        check_differences(name, engine, actual, expected, self.signatures)

    def test_fixed_or_different_native_defect_requires_a_new_review(self):
        for name, row in self.rows.items():
            for engine in ('xmage', 'forge'):
                if row['matches'][engine]:
                    continue
                with self.subTest(name=name, engine=engine), self.assertRaises(ValueError):
                    check_differences(name, engine, row['actual'], row['actual'], self.signatures)
        row = self.rows['surgicalZero']
        changed = copy.deepcopy(row['references']['forge'])
        changed['players'][1]['exile'].pop()
        with self.assertRaises(ValueError):
            check_differences('surgicalZero', 'forge', row['actual'], changed, self.signatures)

    def test_private_actor_visibility_optional_selection_and_shuffle_are_checked(self):
        record = self.record('surgicalPartial')
        for engine in ('xmage', 'forge'):
            original = self.rows['surgicalPartial']['native_diagnostics'][engine]
            mutations = []
            for key, value in (('actor', 'Two'), ('visible', []), ('candidates', []),
                               ('selected', [] if engine == 'xmage' else None)):
                changed = copy.deepcopy(original)
                index = 1 if engine == 'xmage' else 0
                changed['search_calls'][index][key] = value
                mutations.append(changed)
            changed = copy.deepcopy(original)
            changed['shuffles'] = [1, 0]
            mutations.append(changed)
            changed = copy.deepcopy(original)
            changed['search_calls'].pop()
            mutations.append(changed)
            changed = copy.deepcopy(original)
            changed['search_calls'][0]['minimum' if engine == 'xmage' else 'optional'] = 1 if engine == 'xmage' else False
            mutations.append(changed)
            for index, changed in enumerate(mutations):
                self.assertNotEqual(original, changed)
                with self.subTest(engine=engine, mutation=index), self.assertRaises(ValueError):
                    check_diagnostics(record, engine, changed)

    def test_exact_phyrexian_payment_and_tax_are_checked(self):
        for name in ('surgicalAllBlack', 'surgicalTax', 'surgicalLastLife'):
            original = self.rows[name]['native_diagnostics']['forge']
            for key, value in (('life_paid', 99), ('adjusted_cost', '{B}'), ('actor', 'Wrong')):
                changed = copy.deepcopy(original)
                changed['payments'][-1][key] = value
                with self.subTest(name=name, key=key), self.assertRaises(ValueError):
                    check_diagnostics(self.record(name), 'forge', changed)

    def test_unknown_references_are_rejected_even_without_a_search(self):
        row = self.rows['surgicalLastLife']
        with self.assertRaises(ValueError):
            check_diagnostics(self.record('surgicalLastLife'), 'unknown', row['native_diagnostics']['xmage'])
        with self.assertRaises(ValueError):
            check_differences('unknown', 'xmage', row['actual'], row['actual'], self.signatures)

    def test_corrupt_native_inputs_outputs_adapters_reports_and_logs_are_rejected(self):
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/surgical').glob('*.json')}
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            pin = root / 'data/reference-engines.json'
            pin.parent.mkdir()
            shutil.copyfile(ROOT / 'data/reference-engines.json', pin)
            for engine, suite in ENGINES.items():
                paths = list((ROOT / 'artifacts/differential/surgical' / engine).glob('*.json'))
                paths += [ROOT / 'tools/adapters' / engine / 'MagicAiSurgicalAdapterTest.java',
                          ROOT / 'artifacts/reference-tests' / f'{engine}-surgical-adapter.log',
                          ROOT / 'artifacts/reference-tests' / ('TEST-' + suite.replace('Damage', 'Surgical') + '.xml')]
                for path in paths:
                    destination = root / path.relative_to(ROOT)
                    destination.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copyfile(path, destination)
                reference_results(root, engine, inputs, 'surgical')
                for path in paths:
                    if path.name == 'receipt.json':
                        continue
                    destination = root / path.relative_to(ROOT)
                    original = destination.read_bytes()
                    destination.write_bytes(original + b'corrupt')
                    with self.subTest(path=str(path)), self.assertRaises(ValueError):
                        reference_results(root, engine, inputs, 'surgical')
                    destination.write_bytes(original)
                wrong = dict(inputs)
                wrong['surgicalZero.json'] = 'wrong'
                with self.assertRaises(ValueError):
                    reference_results(root, engine, wrong, 'surgical')


if __name__ == '__main__':
    unittest.main()
