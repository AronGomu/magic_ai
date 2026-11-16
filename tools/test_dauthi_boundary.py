"""Guard Dauthi cleanup, fresh identity, countered ability and empty selection evidence."""
import copy
import json
import shutil
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from compare_dauthi_boundary import verify_native, differences
from dauthi_boundary_projection import projection, check_diagnostics

ATTEMPTS = {'xmage': 'second', 'forge': 'second'}

class DauthiBoundaryTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/dauthi-boundary').glob('*.json')}

    def record(self, name):
        return json.loads((ROOT / f'artifacts/dauthi-boundary-views/{name}/recording.json').read_text())

    def native(self, engine, name):
        return json.loads((ROOT / f'artifacts/dauthi-boundary-native/{engine}/{ATTEMPTS[engine]}/results/{name}.json').read_text())

    def test_four_cases_match_both_native_engines(self):
        self.assertEqual(len(self.inputs), 4)
        for engine, attempt in ATTEMPTS.items():
            verify_native(engine, attempt, self.inputs)
            for filename in self.inputs:
                record = self.record(filename[:-5]); native = self.native(engine, filename[:-5])
                self.assertEqual(projection(record), native['projection'])
                check_diagnostics(record, native['native_diagnostics'], engine)

    def test_permission_survives_end_step_and_expires_by_next_upkeep(self):
        p = projection(self.record('dauthiBoundaryExpires'))
        anchors = p['phase_anchors']
        self.assertEqual([(a['turn']['number'], a['turn']['step']) for a in anchors],
                         [(1, 'PrecombatMain'), (1, 'PostcombatMain'), (1, 'End'), (2, 'Upkeep')])
        self.assertEqual([a['permissions'] for a in anchors],
                         [[], ['Balduvian Bears|Two|One'], ['Balduvian Bears|Two|One'], []])
        self.assertEqual(p['void_counters'], ['Balduvian Bears|Two|Exile|1'])
        self.assertEqual(p['players'][1]['exile'], ['Balduvian Bears'])
        for mutate in (lambda d: d['phase_anchors'][2].update(permissions=[]),
                       lambda d: d.update(permissions=['Balduvian Bears|Two|One']),
                       lambda d: d['phase_anchors'][-1]['turn'].update(active='One')):
            bad = copy.deepcopy(p); mutate(bad); self.assertTrue(differences(p,bad))

    def test_reexiled_creature_loses_counter_and_permission_and_correct_player_gains_life(self):
        p = projection(self.record('dauthiBoundaryReexiled'))
        self.assertEqual([a['players'][0]['life'] for a in p['resolutions']], [20,20,20,22])
        self.assertEqual(p['players'][1]['life'],20)
        self.assertEqual(p['players'][1]['exile'], ['Balduvian Bears'])
        self.assertEqual(p['void_counters'],[]); self.assertEqual(p['permissions'],[])
        self.assertIn('Balduvian Bears|Two|One',p['resolutions'][2]['permanent_owners'])
        self.assertEqual(p['casts'][1]['spell_owners'],['Balduvian Bears|Two|One'])
        self.assertEqual(p['targets'][-1]['selected'],'Balduvian Bears|Two')
        for mutate in (lambda d: d.update(void_counters=['Balduvian Bears|Two|Exile|1']),
                       lambda d: d.update(permissions=['Balduvian Bears|Two|One']),
                       lambda d: d['players'][1].update(life=22)):
            bad=copy.deepcopy(p); mutate(bad); self.assertTrue(differences(p,bad))

    def test_stifle_counters_permission_ability_without_refunding_sacrifice(self):
        p=projection(self.record('dauthiBoundaryStifled'))
        self.assertEqual(p['choices'],[]);self.assertEqual(p['permissions'],[])
        self.assertEqual(p['void_counters'],['Balduvian Bears|Two|Exile|1'])
        self.assertIn('Dauthi Voidwalker',p['players'][0]['graveyard'])
        self.assertIn('Stifle',p['players'][1]['graveyard'])
        self.assertEqual(p['targets'][-1]['selected'],'Dauthi Voidwalker|One|ability')
        self.assertEqual(len(p['resolutions']),2)

    def test_no_eligible_card_still_pays_cost_and_resolves_without_permission(self):
        p=projection(self.record('dauthiBoundaryEmpty'))
        self.assertEqual(p['casts'],[]);self.assertEqual(p['choices'],[])
        self.assertEqual(p['permissions'],[]);self.assertEqual(p['void_counters'],[])
        self.assertEqual(p['players'][0]['graveyard'],['Dauthi Voidwalker'])
        self.assertEqual(len(p['activations']),1);self.assertEqual(len(p['resolutions']),1)
        record=self.record('dauthiBoundaryEmpty')
        for engine in ATTEMPTS:
            diagnostic=self.native(engine,'dauthiBoundaryEmpty')['native_diagnostics']
            check_diagnostics(record,diagnostic,engine)
            bad=copy.deepcopy(diagnostic);bad['empty_choice_callbacks']+=1
            with self.assertRaises(AssertionError):check_diagnostics(record,bad,engine)

    def test_native_receipts_bind_executed_cases_and_files(self):
        for engine, attempt in ATTEMPTS.items():
            with tempfile.TemporaryDirectory() as td:
                root = Path(td); rel = f'artifacts/dauthi-boundary-native/{engine}/{attempt}'
                base = root / rel; shutil.copytree(ROOT / rel, base)
                for rel in ('data/reference-engines.json', f'tools/adapters/{engine}/MagicAiDauthiBoundaryAdapterTest.java'):
                    dest = root / rel; dest.parent.mkdir(parents=True, exist_ok=True); shutil.copy2(ROOT / rel, dest)
                verify_native(engine, attempt, self.inputs, root)
                rp = base / 'receipt.json'; receipt = json.loads(rp.read_text())
                for key in ('engine', 'revision', 'exit_code', 'adapter_sha256', 'inputs', 'results', 'junit', 'report_sha256', 'log_sha256'):
                    bad = copy.deepcopy(receipt); bad[key] = 'forged'; rp.write_text(json.dumps(bad))
                    with self.subTest(key=key), self.assertRaises((AssertionError, TypeError, AttributeError)):
                        verify_native(engine, attempt, self.inputs, root)
                rp.write_text(json.dumps(receipt))
                for rel in ('maven.log', 'junit.xml', 'MagicAiDauthiBoundaryAdapterTest.java', 'results/dauthiBoundaryExpires.json'):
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
