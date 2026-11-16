"""Native devour evidence binds choices, entry counters and death-trigger timing."""
import copy
import json
import shutil
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from compare_devour import verify_native, differences
from devour_projection import projection, check_diagnostics

ATTEMPTS = {'xmage':'first','forge':'first'}

class DevourNativeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.inputs={p.name:sha(p) for p in (ROOT/'fixtures/devour').glob('*.json')}

    def record(self,name):
        return json.loads((ROOT/f'artifacts/devour-views/{name}/recording.json').read_text())

    def native(self,engine,name):
        return json.loads((ROOT/f'artifacts/devour-native/{engine}/first/results/{name}.json').read_text())

    def test_eight_cases_match_both_native_engines(self):
        self.assertEqual(len(self.inputs),8)
        for engine,attempt in ATTEMPTS.items():
            verify_native(engine,attempt,self.inputs)
            for filename in self.inputs:
                r=self.record(filename[:-5]);n=self.native(engine,filename[:-5])
                self.assertEqual(projection(r),n['projection'])
                check_diagnostics(r,n['native_diagnostics'],engine)

    def test_optional_devour_choices_and_counters_are_bound(self):
        for name,chosen in [('devourDecline',[]),('devourPartial',['Zulaport Cutthroat|One']),('zulaportDevoured',['Grizzly Bears|One','Zulaport Cutthroat|One'])]:
            p=projection(self.record(name));choice=p['choices'][0]
            self.assertEqual(choice,{'actor':'One','source':'Gluttonous Slime','targeting':False,'candidates':['Grizzly Bears|One','Zulaport Cutthroat|One'],'selected':chosen})
            counters=['Gluttonous Slime|One|'+str(len(chosen))] if chosen else []
            self.assertEqual(p['plus_one_counters'],counters)
            for mutate in [lambda d:d['choices'][0]['selected'].append('Forest|One'),
                           lambda d:d['choices'][0]['candidates'].pop(),
                           lambda d:d['choices'][0].update(targeting=True),
                           lambda d:d.update(plus_one_counters=['Gluttonous Slime|One|99'])]:
                bad=copy.deepcopy(p);mutate(bad);self.assertTrue(differences(p,bad))

    def test_devoured_watcher_sees_both_deaths_before_trigger_resolution(self):
        p=projection(self.record('zulaportDevoured'))
        self.assertEqual(len(p['resolutions']),3)
        for i,r in enumerate(p['resolutions']):
            self.assertEqual([v['life'] for v in r['players']],[20+i,20-i])
            self.assertEqual(r['stack'],['Zulaport Cutthroat|One|trigger']*(2-i))
            self.assertEqual(r['plus_one_counters'],['Gluttonous Slime|One|2'])
            self.assertEqual(r['players'][0]['graveyard'],['Grizzly Bears','Zulaport Cutthroat'])
            self.assertEqual(r['players'][0]['creatures'],['Gluttonous Slime|4|4|0'])
        for mutate in [lambda d:d['resolutions'][0]['players'][0].update(life=22),
                       lambda d:d['resolutions'][0]['stack'].pop(),
                       lambda d:d['resolutions'][0].update(plus_one_counters=[])]:
            bad=copy.deepcopy(p);mutate(bad);self.assertTrue(differences(p,bad))

    def test_exiled_sacrifices_add_counters_without_death_triggers(self):
        for name in ('devourExiled','devourOverlap'):
            r=self.record(name);p=projection(r)
            self.assertEqual(p['players'][0]['exile'],['Grizzly Bears','Zulaport Cutthroat'])
            self.assertEqual(p['players'][0]['graveyard'],[])
            self.assertEqual([v['life'] for v in p['players']],[20,20])
            self.assertEqual(len(p['resolutions']),1)
            self.assertEqual(p['resolutions'][0]['stack'],[])
            self.assertEqual(p['plus_one_counters'],['Gluttonous Slime|One|2'])
            for engine in ATTEMPTS:
                n=self.native(engine,name)['native_diagnostics']
                check_diagnostics(r,n,engine)
                if n['replacement_calls']:
                    for mutate in [lambda d:d['replacement_calls'].pop(),lambda d:d['replacement_calls'][0].update(actor='Two'),lambda d:d['replacement_calls'][0].update(selected='Other')]:
                        bad=copy.deepcopy(n);mutate(bad)
                        with self.assertRaises(AssertionError):check_diagnostics(r,bad,engine)

    def test_flash_life_gain_prohibition_and_original_bolt_target(self):
        p=projection(self.record('devourFlash'))
        self.assertEqual([v['life'] for v in p['players']],[18,22])
        self.assertEqual(p['turn'],{'number':1,'active':'One','step':'BeginningCombat'})
        self.assertEqual(p['casts'][0]['stack'],['Gluttonous Slime|Two|spell'])
        self.assertEqual(p['choices'][0]['actor'],'Two')
        self.assertEqual(p['resolutions'][0]['stack'],['Zulaport Cutthroat|Two|trigger']*2)
        p=projection(self.record('devourNoGain'))
        self.assertEqual([v['life'] for v in p['players']],[20,18])
        self.assertEqual([r['players'][0]['life'] for r in p['resolutions']],[20,20,20])
        p=projection(self.record('zulaportDies'))
        self.assertEqual(p['choices'],[])
        self.assertEqual(p['targets'],[{'actor':'Two','source':'Lightning Bolt','candidates':['Player:One','Player:Two','Zulaport Cutthroat|One'],'selected':'Zulaport Cutthroat|One'}])
        self.assertEqual(p['resolutions'][0]['stack'],['Zulaport Cutthroat|One|trigger'])
        self.assertEqual([v['life'] for v in p['players']],[21,19])

    def test_both_perspectives_and_native_entry_replacement_are_checked(self):
        r=self.record('zulaportDevoured')
        o=next(o for o in r['checkpoints'][-1]['observations'][1]['state']['public_objects'] if o['card']=='Gluttonous Slime')
        o['counters']['PlusOnePlusOne']=999
        with self.assertRaises(AssertionError):projection(r)
        r=self.record('devourFlash');n=self.native('forge','devourFlash')['native_diagnostics']
        n['entry_replacements'][0]['actor']='One'
        with self.assertRaises(AssertionError):check_diagnostics(r,n,'forge')
        n=self.native('xmage','devourFlash')['native_diagnostics'];n['initial_libraries'][0].append('Island')
        with self.assertRaises(AssertionError):check_diagnostics(r,n,'xmage')

    def test_native_receipts_bind_executed_cases_and_files(self):
        for engine,attempt in ATTEMPTS.items():
            with tempfile.TemporaryDirectory() as td:
                root=Path(td);rel=f'artifacts/devour-native/{engine}/{attempt}'
                base=root/rel;shutil.copytree(ROOT/rel,base)
                for rel in ('data/reference-engines.json',f'tools/adapters/{engine}/MagicAiDevourAdapterTest.java'):
                    dest=root/rel;dest.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(ROOT/rel,dest)
                verify_native(engine,attempt,self.inputs,root)
                rp=base/'receipt.json';receipt=json.loads(rp.read_text())
                for key in ('engine','revision','exit_code','adapter_sha256','inputs','results','junit','report_sha256','log_sha256'):
                    bad=copy.deepcopy(receipt);bad[key]='forged';rp.write_text(json.dumps(bad))
                    with self.subTest(key=key),self.assertRaises((AssertionError,TypeError,AttributeError)):verify_native(engine,attempt,self.inputs,root)
                rp.write_text(json.dumps(receipt))
                for rel in ('maven.log','junit.xml','MagicAiDevourAdapterTest.java','results/zulaportDevoured.json'):
                    path=base/rel;original=path.read_bytes();path.write_bytes(original+b'changed')
                    with self.assertRaises(AssertionError):verify_native(engine,attempt,self.inputs,root)
                    path.write_bytes(original)
                xml_path=base/'junit.xml';original=xml_path.read_bytes()
                for mutation in ('duplicate','skipped','count'):
                    xml=ET.fromstring(original);cases=xml.findall('testcase')
                    if mutation=='duplicate':cases[1].set('name',cases[0].attrib['name'])
                    elif mutation=='skipped':ET.SubElement(cases[0],'skipped')
                    else:xml.set('tests','2')
                    xml_path.write_bytes(ET.tostring(xml));bad=copy.deepcopy(receipt);bad['report_sha256']=sha(xml_path);rp.write_text(json.dumps(bad))
                    with self.assertRaises(AssertionError):verify_native(engine,attempt,self.inputs,root)

if __name__=='__main__':
    unittest.main()
