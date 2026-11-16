"""Guard phase ownership, independent trigger lifetime, random-target metadata and receipts."""
import copy
import json
import shutil
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from compare_witch_phase import verify_native, differences
from witch_phase_projection import projection, check_diagnostics

ATTEMPTS = {'xmage': 'second', 'forge': 'first'}


class WitchPhaseNativeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/gust').glob('witch*.json')}

    def record(self, name):
        return json.loads((ROOT / f'artifacts/gust-views/{name}/recording.json').read_text())

    def native(self, engine, name):
        return json.loads((ROOT / f'artifacts/witch-phase-native/{engine}/{ATTEMPTS[engine]}/results/{name}.json').read_text())

    def test_all_four_cases_match_both_native_engines(self):
        self.assertEqual(len(self.inputs), 4)
        for engine in ATTEMPTS:
            verify_native(engine, ATTEMPTS[engine], self.inputs)
            for filename in self.inputs:
                with self.subTest(engine=engine, case=filename):
                    record = self.record(filename[:-5])
                    native = self.native(engine, filename[:-5])
                    self.assertEqual(projection(record), native['projection'])
                    check_diagnostics(record, native['native_diagnostics'], engine)

    def test_cycle_captures_controllers_targets_and_real_phase_boundaries(self):
        expected = projection(self.record('witchCycle'))
        phases = expected['phase_anchors']
        self.assertEqual([(p['turn']['number'], p['turn']['step']) for p in phases],
                         [(1, 'PrecombatMain'), (1, 'End'), (2, 'Upkeep'), (2, 'Draw'),
                          (2, 'PrecombatMain'), (2, 'End'), (3, 'Upkeep')])
        self.assertEqual([p['life'] for p in phases[0]['players']], [20, 20])
        self.assertEqual(phases[0]['library_sizes'], [4, 4])
        self.assertEqual(expected['library_sizes'], [4, 3])
        self.assertEqual([p['life'] for p in expected['players']], [16, 16])
        self.assertEqual([p['stack'][0] for p in expected['phase_triggers']],
                         ['Witch Hunt|One|trigger', 'Witch Hunt|Two|trigger', 'Witch Hunt|Two|trigger', 'Witch Hunt|One|trigger'])
        self.assertEqual([p['stack_targets'][0]['targets'] for p in expected['phase_triggers']],
                         [['Player:Two'], [], ['Player:One'], []])
        self.assertEqual([p['permanent_owners'] for p in expected['resolutions']],
                         [['Witch Hunt|One|Two'], ['Witch Hunt|One|Two'], ['Witch Hunt|One|One'], ['Witch Hunt|One|One']])
        for mutate in (lambda d: d['phase_triggers'].pop(),
                       lambda d: d['phase_triggers'][0]['stack_targets'][0].update(targets=['Player:One']),
                       lambda d: d['phase_triggers'][1]['turn'].update(active='One'),
                       lambda d: d['resolutions'][0].update(permanent_owners=['Witch Hunt|Two|Two']),
                       lambda d: d['phase_anchors'][0]['players'][0].update(life=16)):
            bad = copy.deepcopy(expected); mutate(bad)
            self.assertTrue(differences(expected, bad))

    def test_destroyed_sources_and_countered_triggers_keep_distinct_lifetimes(self):
        upkeep = projection(self.record('witchDestroyedUpkeep'))
        self.assertEqual([[p['life'] for p in r['players']] for r in upkeep['resolutions']], [[22, 20], [22, 16]])
        first = upkeep['resolutions'][0]
        self.assertEqual(first['stack'], ['Witch Hunt|Two|trigger'])
        self.assertEqual(first['players'][1]['graveyard'], ['Witch Hunt'])
        self.assertEqual(first['players'][0]['graveyard'], ['Fracturing Gust'])
        end = projection(self.record('witchDestroyedEnd'))
        self.assertEqual([[p['life'] for p in r['players']] for r in end['resolutions']], [[22, 20], [22, 20]])
        self.assertIn('Witch Hunt', end['players'][0]['graveyard'])
        self.assertTrue(all(not s.startswith('Witch Hunt|') for s in end['permanent_owners']))
        stifle = projection(self.record('witchStifledEnd'))
        self.assertEqual(len(stifle['resolutions']), 1)
        self.assertIn('Witch Hunt|One|One', stifle['permanent_owners'])
        self.assertEqual(stifle['targets'], [{'actor': 'One', 'source': 'Stifle',
                                             'candidates': ['Witch Hunt|One|trigger'], 'selected': 'Witch Hunt|One|trigger'}])
        self.assertEqual(stifle['casts'][0]['stack_targets'][0],
                         {'object': 'Stifle|One|spell', 'targets': ['Witch Hunt|One|trigger']})

    def test_native_target_flags_choices_and_initial_libraries_are_bound(self):
        record = self.record('witchCycle')
        for engine in ATTEMPTS:
            diagnostics = self.native(engine, 'witchCycle')['native_diagnostics']
            for mutate in (lambda d: d['trigger_targets'].pop(),
                           lambda d: d['trigger_targets'][0].update(random=False),
                           lambda d: d['trigger_targets'][0].update(controller='Two'),
                           lambda d: d['trigger_targets'][0].update(selected=['Player:One']),
                           lambda d: d['trigger_targets'][0]['candidates'].append('Player:One'),
                           lambda d: d['trigger_targets'][1].update(selected=['Player:Two']),
                           lambda d: d['initial_libraries'][0].pop()):
                bad = copy.deepcopy(diagnostics); mutate(bad)
                with self.assertRaises(AssertionError): check_diagnostics(record, bad, engine)

    def test_native_receipts_and_every_executed_case_are_bound(self):
        for engine in ('xmage', 'forge'):
            with tempfile.TemporaryDirectory() as td:
                root = Path(td)
                base = root / f'artifacts/witch-phase-native/{engine}/{ATTEMPTS[engine]}'
                shutil.copytree(ROOT / base.relative_to(root), base)
                for rel in ('data/reference-engines.json', f'tools/adapters/{engine}/MagicAiWitchPhaseAdapterTest.java'):
                    dest = root / rel
                    dest.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copy2(ROOT / rel, dest)
                verify_native(engine, ATTEMPTS[engine], self.inputs, root)
                receipt_path = base / 'receipt.json'
                receipt = json.loads(receipt_path.read_text())
                for key in ('engine', 'revision', 'exit_code', 'adapter_sha256', 'inputs', 'results', 'junit', 'report_sha256', 'log_sha256'):
                    bad = copy.deepcopy(receipt)
                    bad[key] = 'forged'
                    receipt_path.write_text(json.dumps(bad))
                    with self.subTest(key=key), self.assertRaises((AssertionError, TypeError, AttributeError)):
                        verify_native(engine, ATTEMPTS[engine], self.inputs, root)
                receipt_path.write_text(json.dumps(receipt))
                for rel in ('maven.log', 'junit.xml', 'MagicAiWitchPhaseAdapterTest.java', 'results/witchCycle.json'):
                    path = base / rel
                    original = path.read_bytes()
                    path.write_bytes(original + b'changed')
                    with self.assertRaises(AssertionError):
                        verify_native(engine, ATTEMPTS[engine], self.inputs, root)
                    path.write_bytes(original)
                xml_path = base / 'junit.xml'
                original = xml_path.read_bytes()
                for mutation in ('duplicate', 'skipped', 'count'):
                    xml = ET.fromstring(original)
                    cases = xml.findall('testcase')
                    if mutation == 'duplicate':
                        cases[1].set('name', cases[0].attrib['name'])
                    elif mutation == 'skipped':
                        ET.SubElement(cases[0], 'skipped')
                    else:
                        xml.set('tests', '3')
                    xml_path.write_bytes(ET.tostring(xml))
                    bad = copy.deepcopy(receipt)
                    bad['report_sha256'] = sha(xml_path)
                    receipt_path.write_text(json.dumps(bad))
                    with self.assertRaises(AssertionError):
                        verify_native(engine, ATTEMPTS[engine], self.inputs, root)


if __name__ == '__main__':
    unittest.main()
