"""Reject forged native receipts, omitted callback choices and projection drift."""
import copy
import json
import shutil
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from compare_bowmasters_scenarios import verify_native, differences
from bowmasters_projection import projection, check_diagnostics

class BowmastersTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.inputs={p.name:sha(p) for p in (ROOT/'fixtures/bowmasters').glob('*.json')}
        cls.rows=json.loads((ROOT/'artifacts/bowmasters-local/verification.json').read_text())['scenarios']

    def record(self,name):
        return json.loads((ROOT/next(r['recording'] for r in self.rows if r['scenario']==name)).read_text())

    def native(self,engine,name):
        return json.loads((ROOT/f'artifacts/bowmasters-native/{engine}/second/results/{name}.json').read_text())

    def test_ten_cases_have_identical_native_states_and_checked_callbacks(self):
        for engine in ('xmage','forge'):
            verify_native(engine,'second',self.inputs)
            for row in self.rows:
                with self.subTest(engine=engine,case=row['scenario']):
                    record=self.record(row['scenario']);native=self.native(engine,row['scenario'])
                    self.assertEqual(projection(record),native['projection'])
                    check_diagnostics(record,native['native_diagnostics'],engine)

    def test_damage_counters_types_owners_targets_and_resolution_history_are_not_erased(self):
        base=projection(self.record('bowMultipleArmies'))
        changes=[lambda r:r['players'][0].update(life=1),
                 lambda r:r['players'][0]['creatures'].pop(),
                 lambda r:r['armies'].pop(),
                 lambda r:r['armies'].__setitem__(0,r['armies'][0].replace('Army,Orc','Army,Zombie')),
                 lambda r:r['permanent_owners'].pop(),
                 lambda r:r['targets'][0]['candidates'].pop(),
                 lambda r:r['targets'][0].update(selected='Player:One'),
                 lambda r:r['resolutions'].pop(),
                 lambda r:r['mana'][0].__setitem__(2,9)]
        for i,change in enumerate(changes):
            bad=copy.deepcopy(base);change(bad)
            with self.subTest(change=i):self.assertTrue(differences(base,bad))
        # Counter count and marked damage come from the actual Rust checkpoint.
        record=self.record('bowDamagedArmy');expected=projection(record)
        object=next(o for o in record['checkpoints'][-1]['observations'][0]['state']['public_objects'] if o.get('counters'))
        object['counters']['PlusOnePlusOne']=9
        self.assertTrue(differences(expected,projection(record)))

    def test_non_target_army_choice_and_private_returns_are_mandatory_evidence(self):
        for engine in ('xmage','forge'):
            record=self.record('bowMultipleArmies');original=self.native(engine,'bowMultipleArmies')['native_diagnostics']
            index=next(i for i,c in enumerate(original['amass_calls']) if len(c['candidates'])>1)
            for change in (lambda r:r['amass_calls'].__delitem__(index),
                           lambda r:r['amass_calls'][index].update(targeting=True),
                           lambda r:r['amass_calls'][index].update(selected='Orc Army Token|One'),
                           lambda r:r['amass_calls'][index]['candidates'].pop()):
                bad=copy.deepcopy(original);change(bad)
                with self.assertRaises(AssertionError):check_diagnostics(record,bad,engine)
            record=self.record('bowThreeDraws');original=self.native(engine,'bowThreeDraws')['native_diagnostics']
            for change in (lambda r:r['brainstorm_returns'].pop(),
                           lambda r:r['brainstorm_returns'][0].update(actor='One'),
                           lambda r:r['brainstorm_returns'][0].update(selected='Mountain'),
                           lambda r:r['brainstorm_returns'][0]['candidates'].pop()):
                bad=copy.deepcopy(original);change(bad)
                with self.assertRaises(AssertionError):check_diagnostics(record,bad,engine)
            with self.assertRaises(AssertionError):check_diagnostics(record,original,'unknown')

    def test_native_execution_headers_sources_reports_and_outputs_are_bound(self):
        for engine in ('xmage','forge'):
            with tempfile.TemporaryDirectory() as td:
                root=Path(td);base=root/f'artifacts/bowmasters-native/{engine}/second'
                shutil.copytree(ROOT/f'artifacts/bowmasters-native/{engine}/second',base)
                for relative in ('data/reference-engines.json',f'tools/adapters/{engine}/MagicAiBowmastersAdapterTest.java'):
                    dest=root/relative;dest.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(ROOT/relative,dest)
                verify_native(engine,'second',self.inputs,root)
                receipt_path=base/'receipt.json';receipt=json.loads(receipt_path.read_text())
                for key in ('engine','revision','exit_code','adapter_sha256','inputs','results','junit','report_sha256','log_sha256'):
                    changed=copy.deepcopy(receipt);changed[key]='forged';receipt_path.write_text(json.dumps(changed))
                    with self.subTest(engine=engine,key=key),self.assertRaises((AssertionError,TypeError,AttributeError)):
                        verify_native(engine,'second',self.inputs,root)
                receipt_path.write_text(json.dumps(receipt))
                for relative in ('maven.log','junit.xml','MagicAiBowmastersAdapterTest.java','results/bowEntry.json'):
                    path=base/relative;original=path.read_bytes();path.write_bytes(original+b'changed')
                    with self.subTest(engine=engine,file=relative),self.assertRaises(AssertionError):verify_native(engine,'second',self.inputs,root)
                    path.write_bytes(original)
                report_path=base/'junit.xml';original_report=report_path.read_bytes()
                for mutation in ('duplicate','skipped','count'):
                    report=ET.fromstring(original_report);cases=report.findall('testcase')
                    if mutation=='duplicate':cases[1].set('name',cases[0].attrib['name'])
                    elif mutation=='skipped':ET.SubElement(cases[0],'skipped')
                    else:report.set('tests','9')
                    report_path.write_bytes(ET.tostring(report))
                    changed=copy.deepcopy(receipt);changed['report_sha256']=sha(report_path);receipt_path.write_text(json.dumps(changed))
                    with self.subTest(engine=engine,report=mutation),self.assertRaises(AssertionError):verify_native(engine,'second',self.inputs,root)
                report_path.write_bytes(original_report);receipt_path.write_text(json.dumps(receipt))

if __name__=='__main__':unittest.main()
