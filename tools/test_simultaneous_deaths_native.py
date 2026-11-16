"""Guard native simultaneous death, pre-event sources, APNAP and actual target prompts."""
import copy
import json
import shutil
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from compare_simultaneous_deaths import verify_native, differences
from simultaneous_deaths_projection import projection, normalize_native_projection, check_diagnostics

ATTEMPTS = {'xmage': 'first', 'forge': 'second'}

class SimultaneousDeathsNativeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/simultaneous-deaths').glob('*.json')}

    def record(self, name):
        return json.loads((ROOT / f'artifacts/simultaneous-deaths-views/{name}/recording.json').read_text())

    def native(self, engine, name):
        return json.loads((ROOT / f'artifacts/simultaneous-deaths-native/{engine}/{ATTEMPTS[engine]}/results/{name}.json').read_text())

    def test_nine_cases_match_native_states_choices_and_direct_rust_prompts(self):
        self.assertEqual(len(self.inputs), 9)
        for engine, attempt in ATTEMPTS.items():
            verify_native(engine, attempt, self.inputs)
            for filename in self.inputs:
                with self.subTest(engine=engine, case=filename):
                    record = self.record(filename[:-5]); native = self.native(engine, filename[:-5])
                    self.assertEqual(projection(record), normalize_native_projection(native['projection']))
                    check_diagnostics(record, native['native_diagnostics'], engine)
                    raw = native['projection']['divided_targets'][0]
                    self.assertEqual((raw['minimum'], raw['maximum'], raw['total']), (0, 4, 4))
                    self.assertEqual(len(raw['candidates']), 2)

    def test_apnap_reverses_with_active_player_and_exiled_source_observes_token_death(self):
        for name, controllers in [('deathBatchBothPlayers', ['Two', 'One']),
                                  ('deathBatchBothPlayersActiveTwo', ['One', 'Two'])]:
            result = projection(self.record(name))
            self.assertEqual(result['resolutions'][0]['stack'], [f'Pashalik Mons|{actor}|trigger' for actor in controllers])
            self.assertEqual([p['life'] for p in result['players']], [19, 19])
        result = projection(self.record('deathBatchLeyline'))
        self.assertEqual(result['resolutions'][0]['stack'], ['Pashalik Mons|One|trigger'])
        self.assertEqual(result['players'][0]['exile'], ['Pashalik Mons'])
        self.assertEqual(result['players'][1]['life'], 19)
        self.assertEqual(result['tokens'], [])
        self.assertEqual(projection(self.record('deathBatchSelfToken'))['players'][1]['life'], 18)
        self.assertEqual(projection(self.record('deathBatchOpponentToken'))['players'][1]['life'], 19)
        self.assertEqual(projection(self.record('deathBatchRip'))['resolutions'][0]['stack'], [])

    def test_real_prompt_limits_allocation_and_stack_order_are_bound(self):
        record = self.record('deathBatchBothPlayers')
        expected = projection(record)
        queries = json.loads((ROOT / 'artifacts/simultaneous-deaths-local/prompt-queries.json').read_text())
        for key, value in [('minimum_targets', 1), ('maximum_targets', 1), ('total_damage', 3), ('candidates', [1])]:
            bad = copy.deepcopy(queries)
            next(q for q in bad['queries'] if q['scenario'] == record['case']['name'])['prompt'][key] = value
            self.assertTrue(differences(expected, projection(record, bad)))
        for key in ('engine_source_hash', 'content_hash'):
            bad = copy.deepcopy(queries); bad[key] = 'forged'
            with self.assertRaises(AssertionError): projection(record, bad)
        bad = copy.deepcopy(record)
        for cp in bad['checkpoints']:
            for view in cp['observations']:
                if len(view['stack']) == 2: view['stack'].reverse()
        self.assertTrue(differences(expected, projection(bad)))
        native = self.native('forge', 'deathBatchBothPlayers')['projection']
        for value in (0, 1, 99):
            bad = copy.deepcopy(native); bad['divided_targets'][0]['maximum'] = value
            with self.assertRaises(AssertionError): normalize_native_projection(bad)
        bad = copy.deepcopy(native); bad['divided_targets'][0]['allocations'][0] = 'Pashalik Mons|One|3'
        self.assertTrue(differences(expected, normalize_native_projection(bad)))

    def test_replacement_callbacks_preserve_actor_source_and_order(self):
        for engine in ATTEMPTS:
            record = self.record('deathBatchOverlap')
            native = self.native(engine, 'deathBatchOverlap')['native_diagnostics']
            for mutate in (lambda d: d['replacement_calls'].pop(),
                           lambda d: d['replacement_calls'][-1].update(actor='Two'),
                           lambda d: d['replacement_calls'][-1].update(selected='forged'),
                           lambda d: d['initial_libraries'][0].append('Island')):
                bad = copy.deepcopy(native); mutate(bad)
                with self.assertRaises(AssertionError): check_diagnostics(record, bad, engine)

    def test_native_receipts_and_every_executed_case_are_bound(self):
        for engine in ('xmage', 'forge'):
            with tempfile.TemporaryDirectory() as td:
                root = Path(td)
                base = root / f'artifacts/simultaneous-deaths-native/{engine}/{ATTEMPTS[engine]}'
                shutil.copytree(ROOT / base.relative_to(root), base)
                for rel in ('data/reference-engines.json', f'tools/adapters/{engine}/MagicAiSimultaneousDeathsAdapterTest.java'):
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
                for rel in ('maven.log', 'junit.xml', 'MagicAiSimultaneousDeathsAdapterTest.java', 'results/deathBatchLeyline.json'):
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
                        xml.set('tests', '8')
                    xml_path.write_bytes(ET.tostring(xml))
                    bad = copy.deepcopy(receipt)
                    bad['report_sha256'] = sha(xml_path)
                    receipt_path.write_text(json.dumps(bad))
                    with self.assertRaises(AssertionError):
                        verify_native(engine, ATTEMPTS[engine], self.inputs, root)


if __name__ == '__main__':
    unittest.main()
