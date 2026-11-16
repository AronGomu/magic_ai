"""Guard real-turn projections and immutable native boundary evidence."""
import copy
import json
import shutil
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from compare_graveyard_replacements import verify_native, differences
from graveyard_replacement_projection import projection, check_diagnostics

ATTEMPTS = {'xmage':'second', 'forge':'second'}

class GraveyardReplacementNativeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.inputs = {p.name:sha(p) for p in (ROOT/'fixtures/graveyard-replacements-native').glob('*.json')}

    def record(self, name):
        return json.loads((ROOT/f'artifacts/graveyard-replacement-shared-local/{name}/recording.json').read_text())

    def native(self, engine, name):
        return json.loads((ROOT/f'artifacts/graveyard-replacements-native/{engine}/{ATTEMPTS[engine]}/results/{name}.json').read_text())

    def test_ten_cases_match_native_zones_targets_and_replacement_choices(self):
        for engine, attempt in ATTEMPTS.items():
            verify_native(engine, attempt, self.inputs)
            for filename in self.inputs:
                with self.subTest(engine=engine, case=filename):
                    record = self.record(filename[:-5]); native = self.native(engine,filename[:-5])
                    self.assertEqual(projection(record), native['projection'])
                    check_diagnostics(record,native['native_diagnostics'],engine)

    def test_projection_preserves_destinations_costs_and_all_checkpoints(self):
        for name in ('replaceRipDeaths','replaceRipMana','replaceRipDiscard'):
            record=self.record(name);expected=projection(record)
            for mutation in (
                lambda r:r['checkpoints'][-1]['observations'][0]['state'].update(life=[1,1]),
                lambda r:r['checkpoints'][-1]['observations'][0].update(mana=[[0]*6,[0]*6]),
                lambda r:r['checkpoints'][-1]['observations'][0]['state']['public_objects'].pop(),
            ):
                bad=copy.deepcopy(record);mutation(bad)
                if bad != record:self.assertTrue(differences(expected,projection(bad)))
            for section in ('casts','resolutions','targets'):
                if expected[section]:
                    bad=copy.deepcopy(expected);bad[section].pop();self.assertTrue(differences(expected,bad))
        record=self.record('replaceRipDeaths');expected=projection(record)
        bad=copy.deepcopy(record)
        for cp in bad['checkpoints']:
            for v in cp['observations']:
                for o in v['state']['public_objects']:
                    if o['zone']=='Exile':o['zone']='Graveyard'
        self.assertTrue(differences(expected,projection(bad)))

    def test_replacement_actor_candidates_source_and_discard_choice_are_bound(self):
        for engine in ATTEMPTS:
            record=self.record('replaceRipDiscard');native=self.native(engine,'replaceRipDiscard')['native_diagnostics']
            for mutation in (
                lambda d:d['replacement_calls'].pop(),
                lambda d:d['replacement_calls'][0].update(actor='One'),
                lambda d:d['replacement_calls'][0]['candidates'].pop(),
                lambda d:d['replacement_calls'][0].update(selected='Rest in Peace|Two'),
                lambda d:d['discard_calls'][0].update(selected='Ponder'),
                lambda d:d['discard_calls'][0]['candidates'].append('Swamp'),
            ):
                bad=copy.deepcopy(native);mutation(bad)
                with self.assertRaises(AssertionError):check_diagnostics(record,bad,engine)
        record=self.record('replaceLeylineManaOpponent');native=self.native('forge','replaceLeylineManaOpponent')['native_diagnostics']
        for mutation in (lambda d:d['replacement_calls'].pop(),
                         lambda d:d['replacement_calls'][0].update(actor='Two'),
                         lambda d:d['replacement_calls'][0].update(candidates=['forged'],selected='forged')):
            bad=copy.deepcopy(native);mutation(bad)
            with self.assertRaises(AssertionError):check_diagnostics(record,bad,'forge')

    def test_native_receipts_and_each_executed_case_are_bound(self):
        for engine,attempt in ATTEMPTS.items():
            with tempfile.TemporaryDirectory() as td:
                root=Path(td);base=root/f'artifacts/graveyard-replacements-native/{engine}/{attempt}'
                shutil.copytree(ROOT/base.relative_to(root),base)
                for rel in ('data/reference-engines.json',f'tools/adapters/{engine}/MagicAiGraveyardReplacementAdapterTest.java'):
                    dest=root/rel;dest.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(ROOT/rel,dest)
                verify_native(engine,attempt,self.inputs,root)
                receipt_path=base/'receipt.json';receipt=json.loads(receipt_path.read_text())
                for key in ('engine','revision','exit_code','adapter_sha256','inputs','results','junit','report_sha256','log_sha256'):
                    bad=copy.deepcopy(receipt);bad[key]='forged';receipt_path.write_text(json.dumps(bad))
                    with self.subTest(key=key),self.assertRaises((AssertionError,TypeError,AttributeError)):
                        verify_native(engine,attempt,self.inputs,root)
                receipt_path.write_text(json.dumps(receipt))
                for rel in ('maven.log','junit.xml','MagicAiGraveyardReplacementAdapterTest.java','results/replaceRipDiscard.json'):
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
