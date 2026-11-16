"""Guard real-turn projections and immutable native boundary evidence."""
import copy
import json
import shutil
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from compare_bowmasters_boundaries import verify_native, differences
from bowmasters_boundary_projection import projection, check_diagnostics

ATTEMPTS = {'xmage':'first', 'forge':'second'}

class BowmastersBoundaryTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.inputs = {p.name:sha(p) for p in (ROOT/'fixtures/bowmasters-boundaries').glob('*.json')}

    def record(self, name):
        return json.loads((ROOT/f'artifacts/bowmasters-boundaries-local/{name}/recording.json').read_text())

    def native(self, engine, name):
        return json.loads((ROOT/f'artifacts/bowmasters-boundaries-native/{engine}/{ATTEMPTS[engine]}/results/{name}.json').read_text())

    def test_six_cases_match_native_turn_history_subtypes_targets_and_choices(self):
        for engine, attempt in ATTEMPTS.items():
            verify_native(engine, attempt, self.inputs)
            for filename in self.inputs:
                with self.subTest(engine=engine, case=filename):
                    record = self.record(filename[:-5]); native = self.native(engine,filename[:-5])
                    self.assertEqual(projection(record), native['projection'])
                    check_diagnostics(record,native['native_diagnostics'],engine)

    def test_projection_preserves_draw_step_history_and_zombie_subtypes(self):
        record=self.record('bowEntryAfterFirstDraw'); expected=projection(record)
        index=next(i for i,c in enumerate(record['checkpoints']) if c['observations'][0]['turn']['step']=='Draw')
        for mutation in (lambda r:r['checkpoints'][index]['observations'][0]['turn'].update(draws_this_draw_step=[0,0]),
                         lambda r:r['checkpoints'][index]['observations'][0]['turn'].update(active='One'),
                         lambda r:r['checkpoints'][index]['observations'][0]['turn'].update(number=8)):
            bad=copy.deepcopy(record);mutation(bad)
            self.assertTrue(differences(expected,projection(bad)))
        record=self.record('bowRetainsZombieArmy');expected=projection(record)
        self.assertEqual(expected['armies'],['Zombie Army Token|One|One|2|Army,Orc,Zombie'])
        for field,value in [('added_subtypes',[]),('counters',{'PlusOnePlusOne':9})]:
            bad=copy.deepcopy(record)
            token=next(o for o in bad['checkpoints'][-1]['observations'][0]['state']['public_objects'] if o['card']=='Zombie Army Token')
            token[field]=value
            self.assertTrue(differences(expected,projection(bad)))
        for section in ('casts','resolutions','phase_anchors','targets'):
            expected=projection(self.record('bowEntryAfterFirstDraw'));bad=copy.deepcopy(expected);bad[section].pop()
            self.assertTrue(differences(expected,bad))

    def test_callbacks_cannot_omit_returns_or_forge_singleton_army_identity(self):
        record=self.record('bowRetainsZombieArmy');native=self.native('forge','bowRetainsZombieArmy')['native_diagnostics']
        for mutation in (lambda d:d['amass_calls'].pop(),
                         lambda d:d['amass_calls'][0].update(actor='Two'),
                         lambda d:d['amass_calls'][0].update(targeting=True),
                         lambda d:d['amass_calls'][0].update(candidates=['Orc Army Token|One'],selected='Orc Army Token|One')):
            bad=copy.deepcopy(native);mutation(bad)
            with self.assertRaises(AssertionError):check_diagnostics(record,bad,'forge')
        for engine in ATTEMPTS:
            record=self.record('bowForeignDrawStep');native=self.native(engine,'bowForeignDrawStep')['native_diagnostics']
            for mutation in (lambda d:d['brainstorm_returns'].pop(),
                             lambda d:d['brainstorm_returns'][0].update(actor='One'),
                             lambda d:d['brainstorm_returns'][0]['candidates'].pop()):
                bad=copy.deepcopy(native);mutation(bad)
                with self.assertRaises(AssertionError):check_diagnostics(record,bad,engine)

    def test_native_receipts_and_each_executed_case_are_bound(self):
        for engine,attempt in ATTEMPTS.items():
            with tempfile.TemporaryDirectory() as td:
                root=Path(td);base=root/f'artifacts/bowmasters-boundaries-native/{engine}/{attempt}'
                shutil.copytree(ROOT/base.relative_to(root),base)
                for rel in ('data/reference-engines.json',f'tools/adapters/{engine}/MagicAiBowmastersBoundariesAdapterTest.java'):
                    dest=root/rel;dest.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(ROOT/rel,dest)
                verify_native(engine,attempt,self.inputs,root)
                receipt_path=base/'receipt.json';receipt=json.loads(receipt_path.read_text())
                for key in ('engine','revision','exit_code','adapter_sha256','inputs','results','junit','report_sha256','log_sha256'):
                    bad=copy.deepcopy(receipt);bad[key]='forged';receipt_path.write_text(json.dumps(bad))
                    with self.subTest(key=key),self.assertRaises((AssertionError,TypeError,AttributeError)):
                        verify_native(engine,attempt,self.inputs,root)
                receipt_path.write_text(json.dumps(receipt))
                for rel in ('maven.log','junit.xml','MagicAiBowmastersBoundariesAdapterTest.java','results/bowForeignDrawStep.json'):
                    path=base/rel;original=path.read_bytes();path.write_bytes(original+b'changed')
                    with self.assertRaises(AssertionError):verify_native(engine,attempt,self.inputs,root)
                    path.write_bytes(original)
                xml_path=base/'junit.xml';original=xml_path.read_bytes()
                for mutation in ('duplicate','skipped','count'):
                    xml=ET.fromstring(original);cases=xml.findall('testcase')
                    if mutation=='duplicate':cases[1].set('name',cases[0].attrib['name'])
                    elif mutation=='skipped':ET.SubElement(cases[0],'skipped')
                    else:xml.set('tests','5')
                    xml_path.write_bytes(ET.tostring(xml));bad=copy.deepcopy(receipt);bad['report_sha256']=sha(xml_path);receipt_path.write_text(json.dumps(bad))
                    with self.assertRaises(AssertionError):verify_native(engine,attempt,self.inputs,root)

if __name__=='__main__':unittest.main()
