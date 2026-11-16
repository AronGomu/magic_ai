"""Reject altered opening choices, missing native cases and corrupt receipts."""
import copy
import json
import shutil
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from compare_leyline_opening import verify_native, differences
from leyline_opening_projection import projection, native_projection, check_diagnostics
from run_leyline_opening_references import verify as verify_original

ATTEMPTS = {'xmage': 'second', 'forge': 'first'}

class LeylineOpeningNativeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.inputs = {p.name:sha(p) for p in (ROOT/'fixtures/leyline-opening').glob('*.json')}

    def record(self, name):
        return json.loads((ROOT/f'artifacts/leyline-opening-shared-local/{name}/recording.json').read_text())

    def native(self, engine, name):
        return json.loads((ROOT/f'artifacts/leyline-opening-native/{engine}/{ATTEMPTS[engine]}/results/{name}.json').read_text())

    def test_eight_cases_match_native_hands_zones_and_opening_decisions(self):
        for engine, attempt in ATTEMPTS.items():
            verify_native(engine, attempt, self.inputs)
            for filename in self.inputs:
                with self.subTest(engine=engine, case=filename):
                    record = self.record(filename[:-5]); native = self.native(engine,filename[:-5])
                    self.assertEqual(projection(record), native_projection(native))
                    check_diagnostics(record,native['native_diagnostics'],engine)

    def test_final_states_and_all_choice_parts_remain_significant(self):
        for name in ('leylineBothStartTwo', 'leylineBottomStartOne', 'leylineMulliganRetained'):
            record = self.record(name); expected = projection(record)
            mutations = [
                lambda r:r['checkpoints'][-1]['observations'][0]['state']['life'].__setitem__(0, 1),
                lambda r:r['checkpoints'][-1]['observations'][0]['state']['library_sizes'].__setitem__(0, 3),
                lambda r:r['checkpoints'][-1]['observations'][0]['state']['own_hand'].pop(),
                lambda r:r['checkpoints'][-1]['observations'][0]['mana'][0].__setitem__(0, 1),
                lambda r:r['checkpoints'][-1]['observations'][0]['turn'].update(active='forged'),
            ]
            for mutation in mutations:
                bad = copy.deepcopy(record); mutation(bad)
                self.assertTrue(differences(expected, projection(bad)))
            for key in ('opening_choices', 'bottom_choices'):
                for index, row in enumerate(expected[key]):
                    for field in ('actor', 'candidates', 'selected'):
                        bad = copy.deepcopy(expected)
                        bad[key][index][field] = 'forged'
                        self.assertTrue(differences(expected,bad))
            for actor in ('One', 'Two'):
                for key in ('take', 'hand'):
                    bad = copy.deepcopy(expected); bad['mulligan_choices'][actor][0][key] = 'forged'
                    self.assertTrue(differences(expected,bad))
        expected = projection(self.record('leylineBothStartTwo'))
        bad = copy.deepcopy(expected); bad['opening_choices'].reverse()
        self.assertTrue(differences(expected,bad))
        for engine in ATTEMPTS:
            native = self.native(engine, 'leylineBottomStartOne')
            expected = native_projection(native)
            native['projection']['players'][0]['library'][0] = 'hidden order excluded'
            self.assertEqual(expected,native_projection(native))
            native['projection']['players'][0]['library'].append('extra card')
            self.assertTrue(differences(expected,native_projection(native)))

    def test_native_lifecycle_and_prompt_counts_are_bound(self):
        record = self.record('leylineBothStartOne')
        for engine in ATTEMPTS:
            native = self.native(engine, 'leylineBothStartOne')['native_diagnostics']
            for key in native:
                bad = copy.deepcopy(native); bad[key] = False if isinstance(bad[key],bool) else bad[key]-1
                with self.assertRaises(AssertionError): check_diagnostics(record,bad,engine)
            bad = copy.deepcopy(record)
            cp = next(c for c in bad['checkpoints'] if c.get('opening_prompt') and 'BeginOnBattlefield' in c['opening_prompt'])
            for view in cp['observations']: view['opening']['kept'] = [False, False]
            with self.assertRaises(AssertionError): projection(bad)

    def test_native_receipts_and_each_executed_case_are_bound(self):
        for engine,attempt in ATTEMPTS.items():
            with tempfile.TemporaryDirectory() as td:
                root=Path(td);base=root/f'artifacts/leyline-opening-native/{engine}/{attempt}'
                shutil.copytree(ROOT/base.relative_to(root),base)
                for rel in ('data/reference-engines.json',f'tools/adapters/{engine}/MagicAiLeylineOpeningAdapterTest.java'):
                    dest=root/rel;dest.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(ROOT/rel,dest)
                verify_native(engine,attempt,self.inputs,root)
                receipt_path=base/'receipt.json';receipt=json.loads(receipt_path.read_text())
                for key in ('engine','revision','exit_code','adapter_sha256','inputs','results','junit','report_sha256','log_sha256'):
                    bad=copy.deepcopy(receipt);bad[key]='forged';receipt_path.write_text(json.dumps(bad))
                    with self.subTest(key=key),self.assertRaises((AssertionError,TypeError,AttributeError)):
                        verify_native(engine,attempt,self.inputs,root)
                receipt_path.write_text(json.dumps(receipt))
                for rel in ('maven.log','junit.xml','MagicAiLeylineOpeningAdapterTest.java','results/leylineBothStartOne.json'):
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

    def test_original_methods_sources_and_xml_are_bound(self):
        self.assertEqual(verify_original(), {'xmage':7,'forge':0})
        with tempfile.TemporaryDirectory() as td:
            root=Path(td);base=root/'artifacts/leyline-opening-reference-original'
            shutil.copytree(ROOT/base.relative_to(root),base)
            (root/'data').mkdir();shutil.copy2(ROOT/'data/reference-engines.json',root/'data/reference-engines.json')
            path=base/'receipt.json';receipt=json.loads(path.read_text())
            for key in ('revisions','sources','expected_methods','executed_methods','junit','report_sha256'):
                bad=copy.deepcopy(receipt);bad[key]={};path.write_text(json.dumps(bad))
                with self.subTest(key=key),self.assertRaises(AssertionError):verify_original(root)
            xml_path=base/'junit.xml';original=xml_path.read_bytes()
            for mutation in ('duplicate','missing','skipped'):
                xml=ET.fromstring(original);cases=xml.findall('testcase')
                if mutation=='duplicate':cases[1].set('name',cases[0].attrib['name'])
                elif mutation=='missing':xml.remove(cases[0])
                else:ET.SubElement(cases[0],'skipped')
                xml_path.write_bytes(ET.tostring(xml));bad=copy.deepcopy(receipt);bad['report_sha256']=sha(xml_path)
                bad['executed_methods']=[c.attrib['name'] for c in xml.findall('testcase')];path.write_text(json.dumps(bad))
                with self.assertRaises(AssertionError):verify_original(root)

if __name__=='__main__':unittest.main()
