"""Guard Gust counts, post-destruction effects, mana, callbacks and native receipts."""
import copy
import json
import shutil
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from compare_gust import verify_native, differences
from gust_projection import projection, check_diagnostics

ATTEMPTS = {'xmage': 'first', 'forge': 'first'}

class GustNativeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/gust').glob('gust*.json')}

    def record(self, name):
        return json.loads((ROOT / f'artifacts/gust-views/{name}/recording.json').read_text())

    def native(self, engine, name):
        return json.loads((ROOT / f'artifacts/gust-native/{engine}/{ATTEMPTS[engine]}/results/{name}.json').read_text())

    def test_all_fifteen_cases_match_both_native_engines(self):
        self.assertEqual(len(self.inputs), 15)
        for engine in ('xmage', 'forge'):
            verify_native(engine, ATTEMPTS[engine], self.inputs)
            for filename in self.inputs:
                with self.subTest(engine=engine, case=filename):
                    record = self.record(filename[:-5])
                    native = self.native(engine, filename[:-5])
                    self.assertEqual(projection(record), native['projection'])
                    check_diagnostics(record, native['native_diagnostics'], engine)

    def test_destroyed_count_life_gain_and_death_trigger_order_are_distinct(self):
        death = projection(self.record('gustDeath'))
        self.assertEqual([r['players'][0]['life'] for r in death['resolutions']], [22, 25])
        self.assertEqual(death['resolutions'][0]['stack'], ['Guardian Automaton|One|trigger'])
        self.assertEqual(projection(self.record('gustStatic'))['players'][0]['life'], 22)
        steel = projection(self.record('gustIndestructible'))
        self.assertEqual(steel['players'][0]['life'], 20)
        self.assertIn('Darksteel Gargoyle|3|3|0', steel['players'][1]['creatures'])
        self.assertEqual(projection(self.record('gustStifledDeath'))['players'][0]['life'], 22)
        self.assertEqual(projection(self.record('gustCreatureLeaves'))['players'][0]['life'], 23)
        for mutate in (lambda r: r['resolutions'][0]['players'][0].update(life=25),
                       lambda r: r['resolutions'][0]['stack'].clear(),
                       lambda r: r['resolutions'].pop()):
            bad = copy.deepcopy(death); mutate(bad)
            self.assertTrue(differences(death, bad))

    def test_departing_rip_exiles_itself_and_other_destroyed_permanents_but_not_gust(self):
        rip = projection(self.record('gustRip'))
        self.assertEqual(rip['players'][0]['life'], 24)
        self.assertEqual(rip['players'][0]['graveyard'], ['Fracturing Gust'])
        self.assertEqual(rip['players'][1]['exile'], ['Ornithopter', 'Rest in Peace'])
        overlap = projection(self.record('gustOverlap'))
        self.assertEqual(overlap['players'][0]['life'], 28)
        self.assertEqual(overlap['stack'], [])
        for engine in ('xmage', 'forge'):
            record = self.record('gustOverlap')
            native = self.native(engine, 'gustOverlap')['native_diagnostics']
            for mutate in (lambda d: d['replacement_calls'].clear(),
                           lambda d: d['replacement_calls'][0].update(actor='Two'),
                           lambda d: d['replacement_calls'][0]['candidates'].pop(),
                           lambda d: d['replacement_calls'][0].update(selected='forged')):
                bad = copy.deepcopy(native); mutate(bad)
                with self.assertRaises(AssertionError): check_diagnostics(record, bad, engine)
        compulsory = self.native('forge', 'gustRip')['native_diagnostics']
        self.assertEqual(len(compulsory['replacement_calls']), 2)
        compulsory['replacement_calls'].pop()
        with self.assertRaises(AssertionError): check_diagnostics(self.record('gustRip'), compulsory, 'forge')

    def test_hybrid_cast_pools_and_counter_targets_are_bound(self):
        for name in ('gustWhite', 'gustWhiteGreen', 'gustGreenWhite'):
            record = self.record(name); expected = projection(record)
            self.assertEqual(expected['casts'][0]['mana'], [[0]*6, [0]*6])
            bad = copy.deepcopy(expected); bad['casts'][0]['mana'][0][4] += 1
            self.assertTrue(differences(expected, bad))
        countered = projection(self.record('gustCountered'))
        self.assertEqual(countered['players'][0]['life'], 20)
        self.assertEqual(countered['targets'][-1]['selected'], 'Fracturing Gust|One|spell')
        self.assertEqual(projection(self.record('gustStifledDeath'))['targets'][-1]['selected'], 'Guardian Automaton|One|trigger')

    def test_native_receipts_and_every_executed_case_are_bound(self):
        for engine in ('xmage', 'forge'):
            with tempfile.TemporaryDirectory() as td:
                root = Path(td)
                base = root / f'artifacts/gust-native/{engine}/{ATTEMPTS[engine]}'
                shutil.copytree(ROOT / base.relative_to(root), base)
                for rel in ('data/reference-engines.json', f'tools/adapters/{engine}/MagicAiGustAdapterTest.java'):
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
                for rel in ('maven.log', 'junit.xml', 'MagicAiGustAdapterTest.java', 'results/gustDeath.json'):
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
                        xml.set('tests', '14')
                    xml_path.write_bytes(ET.tostring(xml))
                    bad = copy.deepcopy(receipt)
                    bad['report_sha256'] = sha(xml_path)
                    receipt_path.write_text(json.dumps(bad))
                    with self.assertRaises(AssertionError):
                        verify_native(engine, ATTEMPTS[engine], self.inputs, root)


if __name__ == '__main__':
    unittest.main()
