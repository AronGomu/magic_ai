"""Guard native void counters, permissions, control, chooser boundaries and receipts."""
import copy
import json
import shutil
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from compare_dauthi import verify_native, differences
from dauthi_projection import projection, check_diagnostics
from verify_dauthi_choice import verify_probe, verify_rust_rejection

ATTEMPTS = {'xmage': 'fourth', 'forge': 'third'}


class DauthiNativeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/dauthi').glob('*.json')}

    def record(self, name):
        return json.loads((ROOT / f'artifacts/dauthi-views/{name}/recording.json').read_text())

    def native(self, engine, name):
        return json.loads((ROOT / f'artifacts/dauthi-native/{engine}/{ATTEMPTS[engine]}/results/{name}.json').read_text())

    def test_three_cases_match_both_native_engines(self):
        self.assertEqual(len(self.inputs), 3)
        for engine, attempt in ATTEMPTS.items():
            verify_native(engine, attempt, self.inputs)
            for filename in self.inputs:
                record = self.record(filename[:-5])
                native = self.native(engine, filename[:-5])
                self.assertEqual(projection(record), native['projection'])
                check_diagnostics(record, native['native_diagnostics'], engine)

    def test_void_permission_ownership_and_target_changes_are_visible(self):
        p = projection(self.record('dauthiBattlefield'))
        self.assertEqual(p['resolutions'][0]['void_counters'], ['Balduvian Bears|Two|Exile|1'])
        self.assertEqual(p['resolutions'][1]['permissions'], ['Balduvian Bears|Two|One'])
        self.assertIn('Balduvian Bears|Two|One', p['permanent_owners'])
        self.assertEqual(p['casts'][1]['spell_owners'], ['Balduvian Bears|Two|One'])
        self.assertEqual(p['permissions'], [])
        for mutate in (lambda d: d['resolutions'][0].update(void_counters=[]),
                       lambda d: d['resolutions'][1].update(permissions=[]),
                       lambda d: d['casts'][1].update(spell_owners=['Balduvian Bears|One|One']),
                       lambda d: d.update(permanent_owners=['Balduvian Bears|Two|Two']),
                       lambda d: d['targets'][0].update(candidates=[]),
                       lambda d: d['choices'][0].update(selected='Balduvian Bears|One'),
                       lambda d: d['players'][0].update(life=19)):
            bad = copy.deepcopy(p); mutate(bad)
            self.assertTrue(differences(p, bad))
        stack = projection(self.record('dauthiStack'))
        self.assertEqual(stack['players'][1]['life'], 17)
        self.assertEqual(stack['resolutions'][0]['void_counters'], ['Lightning Bolt|Two|Exile|1'])
        wrong = projection(self.record('dauthiWrongZone'))
        self.assertEqual(wrong['void_counters'], [])
        self.assertEqual(wrong['players'][1]['graveyard'], ['Balduvian Bears'])

    def test_native_range_difference_is_preserved(self):
        record = self.record('dauthiBattlefield')
        for engine in ATTEMPTS:
            diagnostics = self.native(engine, 'dauthiBattlefield')['native_diagnostics']
            for mutate in (lambda d: d['choice_ranges'].clear(),
                           lambda d: d['choice_ranges'][0].update(minimum=2),
                           lambda d: d['choice_ranges'][0].update(maximum=0)):
                bad = copy.deepcopy(diagnostics); mutate(bad)
                with self.assertRaises(AssertionError): check_diagnostics(record, bad, engine)

    def test_native_receipts_bind_executed_cases_and_files(self):
        for engine, attempt in ATTEMPTS.items():
            with tempfile.TemporaryDirectory() as td:
                root = Path(td); rel = f'artifacts/dauthi-native/{engine}/{attempt}'
                base = root / rel; shutil.copytree(ROOT / rel, base)
                for rel in ('data/reference-engines.json', f'tools/adapters/{engine}/MagicAiDauthiAdapterTest.java'):
                    dest = root / rel; dest.parent.mkdir(parents=True, exist_ok=True); shutil.copy2(ROOT / rel, dest)
                verify_native(engine, attempt, self.inputs, root)
                rp = base / 'receipt.json'; receipt = json.loads(rp.read_text())
                for key in ('engine', 'revision', 'exit_code', 'adapter_sha256', 'inputs', 'results', 'junit', 'report_sha256', 'log_sha256'):
                    bad = copy.deepcopy(receipt); bad[key] = 'forged'; rp.write_text(json.dumps(bad))
                    with self.subTest(key=key), self.assertRaises((AssertionError, TypeError, AttributeError)):
                        verify_native(engine, attempt, self.inputs, root)
                rp.write_text(json.dumps(receipt))
                for rel in ('maven.log', 'junit.xml', 'MagicAiDauthiAdapterTest.java', 'results/dauthiBattlefield.json'):
                    path = base / rel; original = path.read_bytes(); path.write_bytes(original + b'changed')
                    with self.assertRaises(AssertionError): verify_native(engine, attempt, self.inputs, root)
                    path.write_bytes(original)
                xml_path = base / 'junit.xml'; original = xml_path.read_bytes()
                for mutation in ('duplicate', 'skipped', 'count'):
                    xml = ET.fromstring(original); cases = xml.findall('testcase')
                    if mutation == 'duplicate': cases[1].set('name', cases[0].attrib['name'])
                    elif mutation == 'skipped': ET.SubElement(cases[0], 'skipped')
                    else: xml.set('tests', '2')
                    xml_path.write_bytes(ET.tostring(xml)); bad = copy.deepcopy(receipt)
                    bad['report_sha256'] = sha(xml_path); rp.write_text(json.dumps(bad))
                    with self.assertRaises(AssertionError): verify_native(engine, attempt, self.inputs, root)

    def test_native_skip_and_rust_pending_choice_rejection(self):
        verify_probe()
        verify_rust_rejection()

    def test_probe_rejects_rehashed_skip_result_and_duplicate_execution(self):
        with tempfile.TemporaryDirectory() as td:
            root = Path(td); rel = 'artifacts/dauthi-choice-probe/xmage/first'
            base = root / rel; shutil.copytree(ROOT / rel, base)
            for rel in ('data/reference-engines.json', 'tools/adapters/xmage/MagicAiDauthiChoiceProbeTest.java'):
                dest = root / rel; dest.parent.mkdir(parents=True, exist_ok=True); shutil.copy2(ROOT / rel, dest)
            verify_probe(root)
            rp = base / 'receipt.json'; receipt = json.loads(rp.read_text())
            path = base / 'results/skip.json'; original = path.read_bytes()
            for mutate in (lambda d: d['choice'].update(minimum=1),
                           lambda d: d['choice'].update(candidate_count=0),
                           lambda d: d['after_resolution'].update(permission_granted=True)):
                bad = json.loads(original); mutate(bad); path.write_text(json.dumps(bad))
                changed = copy.deepcopy(receipt); changed['results']['skip.json'] = sha(path); rp.write_text(json.dumps(changed))
                with self.assertRaises(AssertionError): verify_probe(root)
            path.write_bytes(original)
            xml_path = base / 'junit.xml'; xml = ET.parse(xml_path).getroot()
            cases = xml.findall('testcase'); cases[1].set('name', cases[0].attrib['name'])
            xml_path.write_bytes(ET.tostring(xml)); changed = copy.deepcopy(receipt)
            changed['report_sha256'] = sha(xml_path); rp.write_text(json.dumps(changed))
            with self.assertRaises(AssertionError): verify_probe(root)


if __name__ == '__main__':
    unittest.main()
