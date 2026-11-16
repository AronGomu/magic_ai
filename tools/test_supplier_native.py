"""Guard Supplier stack, milling, native callbacks and complete executed-case evidence."""
import copy
import json
import shutil
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from compare_supplier import verify_native, differences
from supplier_projection import projection, check_diagnostics

ATTEMPTS = {'xmage':'first', 'forge':'first'}

class SupplierNativeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.inputs = {p.name:sha(p) for p in (ROOT/'fixtures/supplier').glob('*.json')}

    def record(self,name):
        return json.loads((ROOT/f'artifacts/death-events-local/{name}/recording.json').read_text())

    def native(self,engine,name):
        return json.loads((ROOT/f'artifacts/supplier-native/{engine}/first/results/{name}.json').read_text())

    def test_ten_cases_match_native_triggers_zones_targets_and_milling(self):
        for engine, attempt in ATTEMPTS.items():
            verify_native(engine,attempt,self.inputs)
            for filename in self.inputs:
                with self.subTest(engine=engine,case=filename):
                    record=self.record(filename[:-5]);native=self.native(engine,filename[:-5])
                    self.assertEqual(projection(record),native['projection'])
                    check_diagnostics(record,native['native_diagnostics'],engine)

    def test_projection_preserves_stack_sources_trigger_presence_and_milled_results(self):
        record=self.record('supplierEntryDeath');expected=projection(record)
        changes=[
            lambda r:r['checkpoints'][6]['observations'][0]['state']['library_sizes'].__setitem__(0,4),
            lambda r:r['checkpoints'][-1]['observations'][0]['state']['public_objects'].pop(),
            lambda r:r['checkpoints'][-1]['observations'][0]['state'].update(life=[1,1]),
            lambda r:r['checkpoints'][4]['observations'][0]['stack'][0]['kind']['TriggeredAbility'].update(source_card='forged'),
            lambda r:r['checkpoints'][4]['observations'][0]['stack'].clear(),
        ]
        for mutation in changes:
            bad=copy.deepcopy(record);mutation(bad)
            self.assertTrue(differences(expected,projection(bad)))
        bad=copy.deepcopy(record)
        for cp in bad['checkpoints']:
            for v in cp['observations']:
                for o in v['state']['public_objects']:
                    if o['zone']=='Graveyard' and o['card']=="Stitcher's Supplier":o['zone']='Exile'
        self.assertTrue(differences(expected,projection(bad)))
        for name in ('supplierEntryDeath','supplierTriggerCountered'):
            record=self.record(name);expected=projection(record)
            for key in ('casts','resolutions','targets'):
                bad=copy.deepcopy(expected);bad[key].pop()
                self.assertTrue(differences(expected,bad))
            bad=copy.deepcopy(expected);bad['targets'][0]['candidates'].append('forged')
            self.assertTrue(differences(expected,bad))

    def test_library_order_and_replacement_actor_candidates_and_source_are_bound(self):
        for engine in ATTEMPTS:
            record=self.record('supplierOverlap');native=self.native(engine,'supplierOverlap')['native_diagnostics']
            changes=[lambda d:d['initial_libraries'][0].reverse(),
                     lambda d:d['replacement_calls'].pop(),
                     lambda d:d['replacement_calls'][0].update(actor='Two'),
                     lambda d:d['replacement_calls'][0]['candidates'].pop(),
                     lambda d:d['replacement_calls'][0].update(selected='Leyline of the Void|Two'),
                     lambda d:d['discard_calls'].append({'actor':'One'})]
            for mutation in changes:
                bad=copy.deepcopy(native);mutation(bad)
                with self.assertRaises(AssertionError):check_diagnostics(record,bad,engine)
        record=self.record('supplierLeylineOwn');native=self.native('forge','supplierLeylineOwn')['native_diagnostics']
        for mutation in (lambda d:d['replacement_calls'].pop(),lambda d:d['replacement_calls'][0].update(actor='One')):
            bad=copy.deepcopy(native);mutation(bad)
            with self.assertRaises(AssertionError):check_diagnostics(record,bad,'forge')

    def test_native_receipts_and_each_executed_case_are_bound(self):
        for engine,attempt in ATTEMPTS.items():
            with tempfile.TemporaryDirectory() as td:
                root=Path(td);base=root/f'artifacts/supplier-native/{engine}/{attempt}'
                shutil.copytree(ROOT/base.relative_to(root),base)
                for rel in ('data/reference-engines.json',f'tools/adapters/{engine}/MagicAiSupplierAdapterTest.java'):
                    dest=root/rel;dest.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(ROOT/rel,dest)
                verify_native(engine,attempt,self.inputs,root)
                receipt_path=base/'receipt.json';receipt=json.loads(receipt_path.read_text())
                for key in ('engine','revision','exit_code','adapter_sha256','inputs','results','junit','report_sha256','log_sha256'):
                    bad=copy.deepcopy(receipt);bad[key]='forged';receipt_path.write_text(json.dumps(bad))
                    with self.subTest(key=key),self.assertRaises((AssertionError,TypeError,AttributeError)):
                        verify_native(engine,attempt,self.inputs,root)
                receipt_path.write_text(json.dumps(receipt))
                for rel in ('maven.log','junit.xml','MagicAiSupplierAdapterTest.java','results/supplierEntryDeath.json'):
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
