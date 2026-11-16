"""Guard Dauthi replacement choice, departed-source lifetime and native evidence."""
import copy
import json
import shutil
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from compare_dauthi_replacement import verify_native, differences
from dauthi_replacement_projection import projection, check_diagnostics

ATTEMPTS = {'xmage': 'first', 'forge': 'first'}

class DauthiReplacementTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/dauthi-replacement').glob('*.json')}

    def record(self, name):
        return json.loads((ROOT / f'artifacts/dauthi-replacement-views/{name}/recording.json').read_text())

    def native(self, engine, name):
        return json.loads((ROOT / f'artifacts/dauthi-replacement-native/{engine}/{ATTEMPTS[engine]}/results/{name}.json').read_text())

    def test_six_cases_match_both_native_engines(self):
        self.assertEqual(len(self.inputs), 6)
        for engine, attempt in ATTEMPTS.items():
            verify_native(engine, attempt, self.inputs)
            for filename in self.inputs:
                record = self.record(filename[:-5]); native = self.native(engine, filename[:-5])
                self.assertEqual(projection(record), native['projection'])
                check_diagnostics(record, native['native_diagnostics'], engine)

    def test_only_chosen_dauthi_replacement_adds_void_counter(self):
        for other in ('Rip', 'Leyline'):
            for chosen in ('Dauthi', 'Other'):
                record=self.record('dauthiReplace'+other+chosen);p=projection(record)
                self.assertEqual(p['void_counters'],['Balduvian Bears|Two|Exile|1'] if chosen=='Dauthi' else [])
                self.assertEqual(p['players'][1]['exile'],['Balduvian Bears'])
                self.assertEqual(p['permissions'],[]);self.assertEqual(p['choices'],[])
                prompts=[cp['replacement_prompt'] for cp in record['checkpoints'] if cp.get('replacement_prompt')]
                self.assertEqual(len(prompts),1);self.assertEqual(prompts[0]['actor'],'Two');self.assertEqual(len(prompts[0]['effects']),2)
                self.assertEqual(p['players'][0]['exile'],['Lightning Bolt'] if other=='Rip' else [])
                self.assertEqual(len(p['resolutions']),1)
                bad=copy.deepcopy(p);bad['void_counters']=[] if chosen=='Dauthi' else ['Balduvian Bears|Two|Exile|1']
                self.assertTrue(differences(p,bad))

    def test_sacrificed_source_can_be_exiled_without_losing_ability(self):
        p=projection(self.record('dauthiReplaceSourceExiled'))
        self.assertEqual(p['activations'][0]['void_counters'],['Balduvian Bears|Two|Exile|1','Dauthi Voidwalker|One|Exile|1','Lightning Bolt|One|Exile|1'])
        self.assertEqual(p['activations'][0]['stack'],['Dauthi Voidwalker|One|ability'])
        self.assertEqual(p['resolutions'][1]['permissions'],['Balduvian Bears|Two|One'])
        self.assertEqual(p['choices'],[{'actor':'One','candidates':['Balduvian Bears|Two'],'selected':'Balduvian Bears|Two'}])
        self.assertIn('Balduvian Bears|Two|One',p['permanent_owners'])
        self.assertEqual(p['players'][0]['exile'],['Dauthi Voidwalker','Lightning Bolt'])
        self.assertEqual(p['void_counters'],['Dauthi Voidwalker|One|Exile|1','Lightning Bolt|One|Exile|1'])

    def test_simultaneous_combat_deaths_keep_both_replacements(self):
        record=self.record('dauthiReplaceCombat');p=projection(record)
        self.assertEqual([x['turn']['step'] for x in p['phase_anchors']],['PrecombatMain','PostcombatMain'])
        self.assertEqual(p['void_counters'],['Dauthi Voidwalker|One|Exile|1','Dauthi Voidwalker|Two|Exile|1'])
        self.assertEqual(p['permanent_owners'],[])
        self.assertEqual([x['graveyard'] for x in p['players']],[[],[]])
        self.assertEqual([x['exile'] for x in p['players']],[['Dauthi Voidwalker'],['Dauthi Voidwalker']])
        self.assertEqual([x['life'] for x in p['players']],[20,20])
        for mutate in (lambda d:d['void_counters'].pop(),lambda d:d['players'][1].update(exile=[],graveyard=['Dauthi Voidwalker'])):
            bad=copy.deepcopy(p);mutate(bad);self.assertTrue(differences(p,bad))

    def test_replacement_actor_candidates_and_selected_source_are_bound(self):
        record=self.record('dauthiReplaceRipDauthi')
        for engine in ATTEMPTS:
            d=self.native(engine,'dauthiReplaceRipDauthi')['native_diagnostics']
            for mutate in (lambda d:d['replacement_calls'].pop(),
                           lambda d:d['replacement_calls'][-1].update(actor='One'),
                           lambda d:d['replacement_calls'][-1].update(selected='Rest in Peace|One'),
                           lambda d:d['replacement_calls'][-1].update(candidates=['Dauthi Voidwalker|One'])):
                bad=copy.deepcopy(d);mutate(bad)
                with self.assertRaises(AssertionError):check_diagnostics(record,bad,engine)

    def test_native_receipts_bind_executed_cases_and_files(self):
        for engine, attempt in ATTEMPTS.items():
            with tempfile.TemporaryDirectory() as td:
                root = Path(td); rel = f'artifacts/dauthi-replacement-native/{engine}/{attempt}'
                base = root / rel; shutil.copytree(ROOT / rel, base)
                for rel in ('data/reference-engines.json', f'tools/adapters/{engine}/MagicAiDauthiReplacementAdapterTest.java'):
                    dest = root / rel; dest.parent.mkdir(parents=True, exist_ok=True); shutil.copy2(ROOT / rel, dest)
                verify_native(engine, attempt, self.inputs, root)
                rp = base / 'receipt.json'; receipt = json.loads(rp.read_text())
                for key in ('engine', 'revision', 'exit_code', 'adapter_sha256', 'inputs', 'results', 'junit', 'report_sha256', 'log_sha256'):
                    bad = copy.deepcopy(receipt); bad[key] = 'forged'; rp.write_text(json.dumps(bad))
                    with self.subTest(key=key), self.assertRaises((AssertionError, TypeError, AttributeError)):
                        verify_native(engine, attempt, self.inputs, root)
                rp.write_text(json.dumps(receipt))
                for rel in ('maven.log', 'junit.xml', 'MagicAiDauthiReplacementAdapterTest.java', 'results/dauthiReplaceRipDauthi.json'):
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


if __name__ == '__main__':
    unittest.main()
