"""Guard readiness across untaps, off-turn activation and tapped sources."""
import copy
import json
import shutil
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from compare_dauthi_readiness import verify_native, differences
from dauthi_readiness_projection import projection, check_diagnostics

ATTEMPTS = {'xmage': 'first', 'forge': 'first'}

class DauthiReadinessTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/dauthi-readiness').glob('*.json')}

    def record(self, name):
        return json.loads((ROOT / f'artifacts/dauthi-readiness-views/{name}/recording.json').read_text())

    def native(self, engine, name):
        return json.loads((ROOT / f'artifacts/dauthi-readiness-native/{engine}/{ATTEMPTS[engine]}/results/{name}.json').read_text())

    def test_three_cases_match_both_native_engines(self):
        self.assertEqual(len(self.inputs), 3)
        for engine, attempt in ATTEMPTS.items():
            verify_native(engine, attempt, self.inputs)
            for filename in self.inputs:
                record = self.record(filename[:-5]); native = self.native(engine, filename[:-5])
                self.assertEqual(projection(record), native['projection'])
                check_diagnostics(record, native['native_diagnostics'], engine)

    def test_new_creature_waits_for_controllers_untap(self):
        p=projection(self.record('dauthiReadyNew'));checks=p['readiness']
        self.assertEqual([(r['turn']['number'],r['turn']['step'],r['available']) for r in checks],
                         [(1,'PrecombatMain',False),(1,'PostcombatMain',False),(2,'Upkeep',False),
                          (2,'PrecombatMain',False),(2,'PostcombatMain',False),(3,'Upkeep',True)])
        self.assertTrue(all(r['actor']=='One' and not r['tapped'] for r in checks))
        self.assertEqual(p['turn'],{'number':3,'active':'One','step':'Upkeep'})
        self.assertEqual(p['activations'][0]['turn'],p['turn'])
        self.assertEqual(p['players'][0]['graveyard'],['Dauthi Voidwalker'])
        for mutate in (lambda d:d['readiness'][2].update(available=True),
                       lambda d:d['readiness'][0].update(available=True),
                       lambda d:d['readiness'][-1].update(available=False)):
            bad=copy.deepcopy(p);mutate(bad);self.assertTrue(differences(p,bad))

    def test_established_source_activates_on_opponents_turn(self):
        p=projection(self.record('dauthiReadyOffTurn'))
        self.assertEqual(p['readiness'],[{'turn':{'number':1,'active':'One','step':'PrecombatMain'},
            'actor':'Two','source':'Dauthi Voidwalker|Two','tapped':False,'available':True}])
        self.assertEqual(p['players'][1]['graveyard'],['Dauthi Voidwalker'])
        self.assertEqual(p['activations'][0]['stack'],['Dauthi Voidwalker|Two|ability'])
        self.assertEqual(len(p['resolutions']),1)

    def test_tapped_attacker_cannot_pay_tap_cost(self):
        p=projection(self.record('dauthiReadyTapped'))
        self.assertEqual([(r['tapped'],r['available']) for r in p['readiness']],[(False,True),(True,False)])
        self.assertEqual(p['players'][1]['life'],17)
        self.assertEqual(p['players'][0]['battlefield'],['Dauthi Voidwalker|true'])
        self.assertEqual(p['activations'],[])
        bad=copy.deepcopy(p);bad['readiness'][-1]['available']=True;self.assertTrue(differences(p,bad))

    def test_empty_resolution_callbacks_are_checked(self):
        for name in ('dauthiReadyNew','dauthiReadyOffTurn','dauthiReadyTapped'):
            record=self.record(name)
            for engine in ATTEMPTS:
                d=self.native(engine,name)['native_diagnostics'];check_diagnostics(record,d,engine)
                bad=copy.deepcopy(d);bad['empty_choice_callbacks']+=1
                with self.assertRaises(AssertionError):check_diagnostics(record,bad,engine)

    def test_native_receipts_bind_executed_cases_and_files(self):
        for engine, attempt in ATTEMPTS.items():
            with tempfile.TemporaryDirectory() as td:
                root = Path(td); rel = f'artifacts/dauthi-readiness-native/{engine}/{attempt}'
                base = root / rel; shutil.copytree(ROOT / rel, base)
                for rel in ('data/reference-engines.json', f'tools/adapters/{engine}/MagicAiDauthiReadinessAdapterTest.java'):
                    dest = root / rel; dest.parent.mkdir(parents=True, exist_ok=True); shutil.copy2(ROOT / rel, dest)
                verify_native(engine, attempt, self.inputs, root)
                rp = base / 'receipt.json'; receipt = json.loads(rp.read_text())
                for key in ('engine', 'revision', 'exit_code', 'adapter_sha256', 'inputs', 'results', 'junit', 'report_sha256', 'log_sha256'):
                    bad = copy.deepcopy(receipt); bad[key] = 'forged'; rp.write_text(json.dumps(bad))
                    with self.subTest(key=key), self.assertRaises((AssertionError, TypeError, AttributeError)):
                        verify_native(engine, attempt, self.inputs, root)
                rp.write_text(json.dumps(receipt))
                for rel in ('maven.log', 'junit.xml', 'MagicAiDauthiReadinessAdapterTest.java', 'results/dauthiReadyNew.json'):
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
