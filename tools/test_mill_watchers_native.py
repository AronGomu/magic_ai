"""Native mill comparisons retain choices, source conditions and full shared states."""
import copy
import json
import shutil
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from compare_mill_watchers import verify_native, differences
from mill_watchers_projection import projection, check_diagnostics

ATTEMPTS = {'xmage': 'second', 'forge': 'first'}

class MillNativeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/mill-watchers').glob('*.json')}

    def record(self, name):
        return json.loads((ROOT / f'artifacts/mill-watchers-views/{name}/recording.json').read_text())

    def native(self, engine, name):
        return json.loads((ROOT / f'artifacts/mill-watchers-native/{engine}/{ATTEMPTS[engine]}/results/{name}.json').read_text())

    def test_eight_cases_match_both_native_engines(self):
        self.assertEqual(len(self.inputs), 8)
        for engine, attempt in ATTEMPTS.items():
            verify_native(engine, attempt, self.inputs)
            for filename in self.inputs:
                record = self.record(filename[:-5]); native = self.native(engine, filename[:-5])
                self.assertEqual(projection(record), native['projection'])
                check_diagnostics(record, native['native_diagnostics'], engine)

    def test_nonland_player_filters_and_life_prevention(self):
        for name, life, triggers in [('glowingMillSelf',22,2),('glowingMillOpponent',21,1),('glowingMillNoGain',20,2)]:
            p = projection(self.record(name))
            self.assertEqual(p['players'][0]['life'], life)
            self.assertEqual(len(p['resolutions']),2+triggers)
            self.assertEqual(p['resolutions'][1]['stack'],['Glowing One|One|trigger']*triggers)
            self.assertEqual(p['initial']['players'][0]['life'],20)
        p = projection(self.record('radroachMillSelf'))
        self.assertEqual(p['players'][0]['hand'],[])
        self.assertEqual(len(p['players'][0]['graveyard']),4)
        self.assertEqual(p['choices'],[])
        self.assertEqual(len(p['resolutions']),2)

    def test_optional_returns_recheck_source_and_preserve_declines(self):
        for name, decisions, hand in [('radroachMillOpponent',[True],['Infesting Radroach']),
                                      ('radroachMillDecline',[False,False],[])]:
            p = projection(self.record(name))
            self.assertEqual([c['return_card'] for c in p['choices']], decisions)
            self.assertEqual(p['players'][0]['hand'], hand)
            self.assertEqual(p['resolutions'][1]['stack'],['Infesting Radroach|One|trigger']*2)
            self.assertEqual(len(p['resolutions']),4)
            for mutate in [lambda d:d['choices'][0].update(actor='Two'),
                           lambda d:d['choices'][0].update(source_zone='Exile'),
                           lambda d:d['choices'][0].update(return_card=not decisions[0]),
                           lambda d:d['choices'].append(copy.deepcopy(d['choices'][0]))]:
                bad=copy.deepcopy(p);mutate(bad);self.assertTrue(differences(p,bad))
        record=self.record('radroachMillOpponent')
        cp=next(c for c in record['checkpoints'] if c.get('resolution_prompt'))
        cp['resolution_prompt']['ReturnSourceToHand']['source']=999999
        with self.assertRaises(AssertionError):projection(record)

    def test_exile_replacements_preserve_mill_events_and_void_counters(self):
        for name in ['radroachMillExiled','glowingMillVoid']:
            p=projection(self.record(name))
            self.assertEqual(len(p['players'][1]['exile']),3)
            self.assertEqual(p['players'][1]['graveyard'],[])
            self.assertEqual(p['library_sizes'],[0,0])
            if name=='glowingMillVoid':
                self.assertEqual(p['players'][0]['life'],21)
                self.assertEqual(p['void_counters'],['Goblin Piker|Two|Exile|1','Taiga|Two|Exile|1','Taiga|Two|Exile|1'])
            else:
                self.assertEqual(p['players'][0]['hand'],['Infesting Radroach'])
                self.assertEqual(p['void_counters'],[])
            record=self.record(name)
            native=self.native('forge',name)['native_diagnostics']
            self.assertEqual(len(native['replacement_calls']),3)
            native['replacement_calls'][0]['actor']='One'
            with self.assertRaises(AssertionError):check_diagnostics(record,native,'forge')

    def test_initial_library_order_and_setup_boundary_are_explicit(self):
        record=self.record('radroachMillOpponent')
        for engine in ATTEMPTS:
            native=self.native(engine,'radroachMillOpponent')['native_diagnostics']
            native['initial_libraries'][1].reverse()
            with self.assertRaises(AssertionError):check_diagnostics(record,native,engine)
        record=self.record('glowingMillNoGain')
        native=self.native('xmage','glowingMillNoGain')['native_diagnostics']
        self.assertEqual(native['deferred_setup_cards'],['Witch Hunt|One'])
        native['deferred_setup_cards']=[]
        with self.assertRaises(AssertionError):check_diagnostics(record,native,'xmage')

    def test_initial_harness_differences_and_sources_are_preserved(self):
        base=ROOT/'artifacts/mill-watchers-comparison/first'
        report=json.loads((base/'comparison.json').read_text())
        self.assertEqual(report['exact_in_both'],4)
        by_name={r['scenario']:r for r in report['cases']}
        self.assertTrue(all(r['matches']['forge'] for r in report['cases']))
        life=by_name['glowingMillNoGain']['differences']['xmage']
        self.assertTrue(all(d['path'].endswith('.players[0].life') and d['native']==16 and d['rust']==20 for d in life))
        for name in ['radroachMillOpponent','radroachMillDecline','radroachMillExiled']:
            self.assertTrue(all(d['path'].startswith('$.choices[') and d['path'].endswith('.source') for d in by_name[name]['differences']['xmage']))
        archived=json.loads((base/'source-archive.json').read_text())
        self.assertEqual(set(archived),set(report['sources']))
        for source,digest in report['sources'].items():
            self.assertEqual(archived[source]['sha256'],digest)
            self.assertEqual(sha(ROOT/archived[source]['path']),digest)

    def test_native_receipts_bind_executed_cases_and_files(self):
        for engine, attempt in ATTEMPTS.items():
            with tempfile.TemporaryDirectory() as td:
                root = Path(td); rel = f'artifacts/mill-watchers-native/{engine}/{attempt}'
                base = root / rel; shutil.copytree(ROOT / rel, base)
                for rel in ('data/reference-engines.json', f'tools/adapters/{engine}/MagicAiMillWatchersAdapterTest.java'):
                    dest = root / rel; dest.parent.mkdir(parents=True, exist_ok=True); shutil.copy2(ROOT / rel, dest)
                verify_native(engine, attempt, self.inputs, root)
                rp = base / 'receipt.json'; receipt = json.loads(rp.read_text())
                for key in ('engine', 'revision', 'exit_code', 'adapter_sha256', 'inputs', 'results', 'junit', 'report_sha256', 'log_sha256'):
                    bad = copy.deepcopy(receipt); bad[key] = 'forged'; rp.write_text(json.dumps(bad))
                    with self.subTest(key=key), self.assertRaises((AssertionError, TypeError, AttributeError)):
                        verify_native(engine, attempt, self.inputs, root)
                rp.write_text(json.dumps(receipt))
                for rel in ('maven.log', 'junit.xml', 'MagicAiMillWatchersAdapterTest.java', 'results/glowingMillSelf.json'):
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
