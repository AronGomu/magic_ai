"""Guard sacrifice costs, independent abilities, tokens, callbacks and native receipts."""
import copy
import json
import shutil
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path

from compare_damage_scenarios import ROOT, sha
from compare_pashalik import verify_native, differences
from pashalik_projection import projection, check_diagnostics


ATTEMPTS = {'xmage': 'second', 'forge': 'third'}


class PashalikNativeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/pashalik').glob('*.json')}

    def record(self, name):
        return json.loads((ROOT / f'artifacts/pashalik-views/{name}/recording.json').read_text())

    def native(self, engine, name):
        return json.loads((ROOT / f'artifacts/pashalik-native/{engine}/{ATTEMPTS[engine]}/results/{name}.json').read_text())

    def test_all_fourteen_cases_match_both_native_engines(self):
        self.assertEqual(len(self.inputs), 14)
        for engine in ('xmage', 'forge'):
            verify_native(engine, ATTEMPTS[engine], self.inputs)
            for filename in self.inputs:
                with self.subTest(engine=engine, case=filename):
                    record = self.record(filename[:-5])
                    native = self.native(engine, filename[:-5])
                    self.assertEqual(projection(record), native['projection'])
                    check_diagnostics(record, native['native_diagnostics'], engine)

    def test_sacrifice_candidates_payment_and_independent_stack_kinds_are_bound(self):
        record = self.record('pashalikToken')
        expected = projection(record)
        self.assertEqual(expected['activations'][0]['stack'],
                         ['Pashalik Mons|One|trigger', 'Pashalik Mons|One|ability'])
        self.assertEqual(expected['sacrifices'][0]['candidates'], ['Goblin Token|One', 'Pashalik Mons|One'])
        self.assertEqual(expected['sacrifices'][0]['selected'], 'Goblin Token|One')
        self.assertFalse(expected['sacrifices'][0]['targeting'])
        for mutation in ('candidate', 'ability_kind', 'payment', 'token'):
            bad = copy.deepcopy(record)
            if mutation == 'candidate':
                for cp in bad['checkpoints']:
                    for prompt in cp.get('sacrifice_activation_prompts', []):
                        prompt['candidates'] = [prompt['source']]
            elif mutation == 'ability_kind':
                for cp in bad['checkpoints']:
                    for view in cp['observations']:
                        for item in view['stack']:
                            kind = item['kind']
                            if isinstance(kind, dict) and 'Ability' in kind:
                                kind['TriggeredAbility'] = kind.pop('Ability')
            elif mutation == 'payment':
                for cp in bad['checkpoints']:
                    cp['observations'][0]['mana'][0][3] += 1
            else:
                for obj in bad['checkpoints'][-1]['observations'][0]['state']['public_objects']:
                    obj['token'] = False
            with self.subTest(mutation=mutation):
                self.assertTrue(differences(expected, projection(bad)))

    def test_countering_each_ability_and_naming_remain_distinct(self):
        activation = projection(self.record('pashalikCounterActivation'))
        death = projection(self.record('pashalikCounterDeath'))
        self.assertEqual(activation['tokens'], [])
        self.assertEqual(activation['players'][1]['life'], 19)
        self.assertEqual(death['tokens'], ['Goblin Token|One'] * 2)
        self.assertEqual(death['players'][1]['life'], 20)
        self.assertEqual(activation['targets'][-1]['selected'], 'Pashalik Mons|One|ability')
        self.assertEqual(death['targets'][-1]['selected'], 'Pashalik Mons|One|trigger')
        named = projection(self.record('pashalikNamedActivationDisabled'))
        self.assertEqual(named['activations'], [])
        self.assertEqual(named['name_choices'], [{'actor': 'One', 'selected': 'Pashalik Mons', 'admitted': True}])
        self.assertEqual(named['players'][1]['life'], 19)
        for key in ('activations', 'sacrifices', 'targets', 'resolutions'):
            bad = copy.deepcopy(activation)
            bad[key].pop()
            self.assertTrue(differences(activation, bad))

    def test_replacement_actor_source_and_compulsory_callbacks_are_bound(self):
        for engine in ('xmage', 'forge'):
            record = self.record('pashalikOverlap')
            native = self.native(engine, 'pashalikOverlap')['native_diagnostics']
            for mutate in (lambda d: d['replacement_calls'].clear(),
                           lambda d: d['replacement_calls'][0].update(actor='Two'),
                           lambda d: d['replacement_calls'][0]['candidates'].pop(),
                           lambda d: d['replacement_calls'][0].update(selected='forged'),
                           lambda d: d['initial_libraries'][0].append('Island')):
                bad = copy.deepcopy(native)
                mutate(bad)
                with self.assertRaises(AssertionError):
                    check_diagnostics(record, bad, engine)
        for name in ('pashalikSelfRip', 'pashalikTokenRip', 'pashalikSelfLeyline', 'pashalikNamedActivationDisabled'):
            native = self.native('forge', name)['native_diagnostics']
            self.assertEqual(len(native['replacement_calls']), 1)
            native['replacement_calls'].clear()
            with self.assertRaises(AssertionError):
                check_diagnostics(self.record(name), native, 'forge')

    def test_native_receipts_and_every_executed_case_are_bound(self):
        for engine in ('xmage', 'forge'):
            with tempfile.TemporaryDirectory() as td:
                root = Path(td)
                base = root / f'artifacts/pashalik-native/{engine}/{ATTEMPTS[engine]}'
                shutil.copytree(ROOT / base.relative_to(root), base)
                for rel in ('data/reference-engines.json', f'tools/adapters/{engine}/MagicAiPashalikAdapterTest.java'):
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
                for rel in ('maven.log', 'junit.xml', 'MagicAiPashalikAdapterTest.java', 'results/pashalikToken.json'):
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
                        xml.set('tests', '13')
                    xml_path.write_bytes(ET.tostring(xml))
                    bad = copy.deepcopy(receipt)
                    bad['report_sha256'] = sha(xml_path)
                    receipt_path.write_text(json.dumps(bad))
                    with self.assertRaises(AssertionError):
                        verify_native(engine, ATTEMPTS[engine], self.inputs, root)


if __name__ == '__main__':
    unittest.main()
