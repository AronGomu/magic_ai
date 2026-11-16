"""Native radiation evidence retains counters, trigger boundaries and source-less targets."""
import copy
import json
import shutil
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from compare_radiation import verify_native, differences
from radiation_projection import projection, check_diagnostics

ATTEMPTS = {'xmage':'first','forge':'first'}

class RadiationNativeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.inputs = {p.name:sha(p) for p in (ROOT/'fixtures/radiation').glob('*.json')}

    def record(self,name):
        return json.loads((ROOT/f'artifacts/radiation-views/{name}/recording.json').read_text())

    def native(self,engine,name):
        return json.loads((ROOT/f'artifacts/radiation-native/{engine}/first/results/{name}.json').read_text())

    def test_eight_cases_match_both_native_engines(self):
        self.assertEqual(len(self.inputs),8)
        for engine,attempt in ATTEMPTS.items():
            verify_native(engine,attempt,self.inputs)
            for filename in self.inputs:
                r=self.record(filename[:-5]);n=self.native(engine,filename[:-5])
                self.assertEqual(projection(r),n['projection'])
                check_diagnostics(r,n['native_diagnostics'],engine)

    def test_combat_rad_counters_precede_inherent_trigger_and_life_loss(self):
        for name,count,life,remaining in [('radroachRadiation',2,17,1),('glowingRadiation',4,16,2)]:
            p=projection(self.record(name))
            combat=p['triggers'][0]
            self.assertEqual(combat['turn']['step'],'CombatDamage')
            self.assertEqual(combat['players'][1]['life'],18)
            self.assertEqual(combat['rad_counters'],[0,0])
            self.assertEqual(p['resolutions'][0]['rad_counters'],[0,count])
            radiation=p['triggers'][1]
            self.assertEqual(radiation['stack'],['Radiation|Two|trigger'])
            self.assertEqual(radiation['turn'],{'number':2,'active':'Two','step':'PrecombatMain'})
            self.assertEqual(radiation['rad_counters'],[0,count])
            self.assertEqual(p['players'][1]['life'],life)
            self.assertEqual(p['rad_counters'],[0,remaining])
            for mutate in [lambda d:d['rad_counters'].__setitem__(1,99),
                           lambda d:d['triggers'][1]['stack'].__setitem__(0,'Radiation|One|trigger'),
                           lambda d:d['triggers'][1]['turn'].update(step='Upkeep'),
                           lambda d:d['resolutions'][0]['players'][1].update(life=20)]:
                bad=copy.deepcopy(p);mutate(bad);self.assertTrue(differences(p,bad))
        original=projection(self.record('radroachDamage'))
        self.assertEqual(original['rad_counters'],[0,2]);self.assertEqual(len(original['triggers']),1)

    def test_short_empty_libraries_and_witch_hunt_preserve_ordinary_phases(self):
        for name,life,counters in [('radiationShortLibrary',[21,17],3),('radiationEmptyLibrary',[20,18],2),('radiationNoGain',[20,12],2)]:
            p=projection(self.record(name))
            self.assertEqual([v['life'] for v in p['players']],life)
            self.assertEqual(p['rad_counters'],[0,counters])
            self.assertEqual(p['library_sizes'],[0,0])
            self.assertEqual(p['outcome'],'Active')
            self.assertEqual(len(p['phase_anchors']),8)
        p=projection(self.record('radiationNoGain'))
        self.assertIn('Witch Hunt|One|Two',p['permanent_owners'])
        self.assertEqual(p['triggers'][2]['turn']['step'],'Upkeep')
        self.assertEqual(p['triggers'][2]['stack'],['Witch Hunt|Two|trigger'])
        self.assertEqual(p['triggers'][3]['players'][1]['life'],14)

    def test_stifle_targets_and_counters_the_inherent_ability(self):
        p=projection(self.record('radiationStifled'))
        self.assertEqual(p['targets'],[{'actor':'One','source':'Stifle','candidates':['Radiation|Two|trigger'],'selected':'Radiation|Two|trigger'}])
        self.assertEqual(p['casts'][0]['stack'],['Stifle|One|spell','Radiation|Two|trigger'])
        self.assertEqual(p['rad_counters'],[0,2]);self.assertEqual(p['library_sizes'],[0,2])
        self.assertEqual(p['players'][1]['life'],18)
        self.assertEqual(p['players'][0]['graveyard'],['Stifle'])
        self.assertEqual(p['resolutions'][-1]['stack'],[])
        for mutate in [lambda d:d['targets'][0].update(actor='Two'),
                       lambda d:d['targets'][0].update(selected='Infesting Radroach|One|trigger'),
                       lambda d:d['targets'][0]['candidates'].append('Other|One|trigger')]:
            bad=copy.deepcopy(p);mutate(bad);self.assertTrue(differences(p,bad))

    def test_exile_replacements_preserve_nonland_count_and_mill_triggers(self):
        r=self.record('radiationExiled');p=projection(r)
        self.assertEqual(p['players'][1]['exile'],['Goblin Piker','Goblin Piker','Taiga','Taiga'])
        self.assertEqual(p['players'][1]['graveyard'],[])
        self.assertEqual([v['life'] for v in p['players']],[22,16])
        self.assertEqual(p['rad_counters'],[0,2])
        self.assertEqual(p['triggers'][2]['stack'],['Glowing One|One|trigger']*2)
        n=self.native('forge','radiationExiled')['native_diagnostics']
        self.assertEqual(len(n['replacement_calls']),4)
        for mutate in [lambda d:d['replacement_calls'].pop(),lambda d:d['replacement_calls'][0].update(actor='One')]:
            bad=copy.deepcopy(n);mutate(bad)
            with self.assertRaises(AssertionError):check_diagnostics(r,bad,'forge')

    def test_library_order_setup_boundary_and_counter_visibility_are_bound(self):
        r=self.record('radroachRadiation')
        for engine in ATTEMPTS:
            n=self.native(engine,'radroachRadiation')['native_diagnostics'];n['initial_libraries'][1].reverse()
            with self.assertRaises(AssertionError):check_diagnostics(r,n,engine)
        r=self.record('radiationNoGain');n=self.native('xmage','radiationNoGain')['native_diagnostics']
        self.assertEqual(n['deferred_setup_cards'],['Witch Hunt|One']);n['deferred_setup_cards']=[]
        with self.assertRaises(AssertionError):check_diagnostics(r,n,'xmage')
        cp=next(c for c in r['checkpoints'] if c['observations'][0]['state'].get('player_counters'))
        cp['observations'][1]['state']['player_counters'][1]['Rad']=999
        with self.assertRaises(AssertionError):projection(r)

    def test_native_receipts_bind_executed_cases_and_files(self):
        for engine,attempt in ATTEMPTS.items():
            with tempfile.TemporaryDirectory() as td:
                root=Path(td);rel=f'artifacts/radiation-native/{engine}/{attempt}'
                base=root/rel;shutil.copytree(ROOT/rel,base)
                for rel in ('data/reference-engines.json',f'tools/adapters/{engine}/MagicAiRadiationAdapterTest.java'):
                    dest=root/rel;dest.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(ROOT/rel,dest)
                verify_native(engine,attempt,self.inputs,root)
                rp=base/'receipt.json';receipt=json.loads(rp.read_text())
                for key in ('engine','revision','exit_code','adapter_sha256','inputs','results','junit','report_sha256','log_sha256'):
                    bad=copy.deepcopy(receipt);bad[key]='forged';rp.write_text(json.dumps(bad))
                    with self.subTest(key=key),self.assertRaises((AssertionError,TypeError,AttributeError)):verify_native(engine,attempt,self.inputs,root)
                rp.write_text(json.dumps(receipt))
                for rel in ('maven.log','junit.xml','MagicAiRadiationAdapterTest.java','results/glowingRadiation.json'):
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
