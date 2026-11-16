"""Guard transferred-source control, native target sets and replacement actors."""
import copy
import json
import shutil
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from compare_supplier_control import verify_native, differences
from supplier_control_projection import projection, check_diagnostics

ATTEMPTS = {'xmage': 'first', 'forge': 'first'}

class SupplierControlNativeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.inputs = {p.name: sha(p) for p in (ROOT / 'fixtures/supplier-control').glob('*.json')}

    def record(self, name):
        return json.loads((ROOT / f'artifacts/supplier-control-views/{name}/recording.json').read_text())

    def native(self, engine, name):
        return json.loads((ROOT / f'artifacts/supplier-control-native/{engine}/{ATTEMPTS[engine]}/results/{name}.json').read_text())

    def test_four_cases_match_native_control_death_milling_and_targets(self):
        self.assertEqual(len(self.inputs), 4)
        for engine, attempt in ATTEMPTS.items():
            verify_native(engine, attempt, self.inputs)
            for filename in self.inputs:
                with self.subTest(engine=engine, case=filename):
                    record = self.record(filename[:-5])
                    native = self.native(engine, filename[:-5])
                    self.assertEqual(projection(record), native['projection'])
                    actual = check_diagnostics(record, native['native_diagnostics'], engine)['differences']
                    mismatch = engine == 'forge' and filename in (
                        'supplierNewControllerLeylineController.json', 'supplierNewControllerRip.json')
                    self.assertEqual(actual, self.actor_difference() if mismatch else [])

    @staticmethod
    def actor_difference():
        return [{'path': '$.native_diagnostics.replacement_calls[1].actor',
                 'rust': 'One', 'native': 'Two'}]

    def test_overlap_confirms_actual_choice_actor_disagreement_without_state_difference(self):
        family = 'supplier-control-overlap'
        name = 'supplierNewControllerOverlap'
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures' / family).glob('*.json')}
        record = json.loads((ROOT / f'artifacts/{family}-views/{name}/recording.json').read_text())
        for engine, attempt in ATTEMPTS.items():
            base, _, _ = verify_native(engine, attempt, inputs, family=family)
            native = json.loads((base / 'results' / (name + '.json')).read_text())
            self.assertEqual(projection(record), native['projection'])
            checked = check_diagnostics(record, native['native_diagnostics'], engine)
            self.assertEqual(checked['differences'], self.actor_difference() if engine == 'forge' else [])
            calls = native['native_diagnostics']['replacement_calls']
            self.assertEqual(len(calls), 2)
            self.assertTrue(all(len(c['candidates']) == 2 for c in calls))
            for mutation in ('missing', 'duplicate', 'selected'):
                bad = copy.deepcopy(native['native_diagnostics'])
                if mutation == 'missing':
                    bad['replacement_calls'].pop()
                elif mutation == 'duplicate':
                    bad['replacement_calls'].append(copy.deepcopy(calls[0]))
                else:
                    bad['replacement_calls'][1]['selected'] = 'Leyline of the Void|One'
                self.assertNotEqual(check_diagnostics(record, bad, engine)['differences'], checked['differences'])

    def test_projection_binds_transferred_controller_owner_targets_and_mill(self):
        record = self.record('supplierNewController')
        expected = projection(record)
        changes = [
            lambda r: r['checkpoints'][-1]['observations'][0]['state'].update(library_sizes=[4,1]),
            lambda r: r['checkpoints'][-1]['observations'][0]['state']['public_objects'].pop(),
        ]
        for field in ('controller', 'owner'):
            def change(r, field=field):
                for cp in r['checkpoints']:
                    for view in cp['observations']:
                        for o in view['state']['public_objects']:
                            if o['card'] == "Stitcher's Supplier" and o['zone'] == 'Battlefield':
                                o[field] = 'Two' if field == 'controller' else 'One'
            changes.append(change)
        def trigger_controller(r):
            for cp in r['checkpoints']:
                for view in cp['observations']:
                    for s in view['stack']:
                        if isinstance(s['kind'], dict) and 'TriggeredAbility' in s['kind']:
                            s['controller'] = 'Two'
        changes.append(trigger_controller)
        for change in changes:
            bad = copy.deepcopy(record)
            change(bad)
            self.assertTrue(differences(expected, projection(bad)))
        for field in ('minimum', 'targets'):
            bad = copy.deepcopy(record)
            prompt = next(cp['trigger_target_prompt'] for cp in bad['checkpoints'] if cp.get('trigger_target_prompt'))
            prompt[field] = 1 if field == 'minimum' else []
            self.assertTrue(differences(expected, projection(bad)))
        for key in ('casts', 'resolutions', 'targets'):
            bad = copy.deepcopy(expected)
            bad[key].pop()
            self.assertTrue(differences(expected, bad))

    def test_native_diagnostics_bind_library_setup_and_affected_actor(self):
        name = 'supplierNewControllerLeylineController'
        record = self.record(name)
        for engine in ATTEMPTS:
            native = self.native(engine, name)['native_diagnostics']
            changes = [lambda d: d['initial_libraries'][0].__setitem__(0, 'Plains'),
                       lambda d: d['discard_calls'].append({'actor': 'One'})]
            if engine == 'forge':
                changes.extend([
                    lambda d: d['replacement_calls'].pop(),
                    lambda d: d['replacement_calls'][0].update(actor='One'),
                    lambda d: d['replacement_calls'][0].update(candidates=['Leyline of the Void|Two']),
                    lambda d: d['replacement_calls'][0].update(selected='Leyline of the Void|Two'),
                ])
            else:
                changes.append(lambda d: d['replacement_calls'].append({'actor': 'One', 'candidates': ['Leyline of the Void|One'], 'selected': 'Leyline of the Void|One'}))
            for change in changes:
                bad = copy.deepcopy(native)
                change(bad)
                self.assertNotEqual(check_diagnostics(record, bad, engine)['differences'],
                                    check_diagnostics(record, native, engine)['differences'])

    def test_native_receipts_and_each_executed_case_are_bound(self):
        for engine,attempt in ATTEMPTS.items():
            with tempfile.TemporaryDirectory() as td:
                root=Path(td);base=root/f'artifacts/supplier-control-native/{engine}/{attempt}'
                shutil.copytree(ROOT/base.relative_to(root),base)
                for rel in ('data/reference-engines.json',f'tools/adapters/{engine}/MagicAiSupplierControlAdapterTest.java'):
                    dest=root/rel;dest.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(ROOT/rel,dest)
                verify_native(engine,attempt,self.inputs,root)
                receipt_path=base/'receipt.json';receipt=json.loads(receipt_path.read_text())
                for key in ('engine','revision','exit_code','adapter_sha256','inputs','results','junit','report_sha256','log_sha256'):
                    bad=copy.deepcopy(receipt);bad[key]='forged';receipt_path.write_text(json.dumps(bad))
                    with self.subTest(key=key),self.assertRaises((AssertionError,TypeError,AttributeError)):
                        verify_native(engine,attempt,self.inputs,root)
                receipt_path.write_text(json.dumps(receipt))
                for rel in ('maven.log','junit.xml','MagicAiSupplierControlAdapterTest.java','results/supplierNewController.json'):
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

if __name__ == '__main__':
    unittest.main()
