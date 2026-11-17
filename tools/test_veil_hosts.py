"""Result parser adversaries; synthetic logs receive no execution credit."""
import unittest
import copy
import json
import tempfile
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch
from run_veil_hosts import build
from verify_veil_hosts import spell_witnesses
from run_veil_hosts import outcome


class HostProvenanceTests(unittest.TestCase):
    def test_summary_alone_duplicate_missing_rows_failure_and_unexpected_ignored_fail(self):
        log='test actual ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n'
        self.assertTrue(outcome('test-test-veil_forms',log,0)['passed'])
        for invalid, code in [(log.replace('test actual ... ok\n',''),0),
                              ('test actual ... ok\n'+log,0),
                              (log.replace('1 passed','2 passed'),0),
                              (log.replace('0 ignored','1 ignored'),0),
                              (log,101)]:
            self.assertFalse(outcome('test-test-veil_forms',invalid,code)['passed'])

    def test_only_exact_child_fixture_dispositions_are_allowed(self):
        names=outcome('test-lib-mtg_desktop','',0)['child_fixture_dispositions']
        log='test actual ... ok\n'+''.join('test '+n+' ... ignored, child-only fixture; reexecuted by supervisor tests\n' for n in names)
        log+='test result: ok. 1 passed; 0 failed; 8 ignored; 0 measured; 0 filtered out;\n'
        self.assertTrue(outcome('test-lib-mtg_desktop',log,0)['passed'])
        self.assertTrue(outcome('test-test-m03b_live',log,0)['passed'])
        self.assertFalse(outcome('test-test-m03b_live',log.replace(names[0], 'unknown'),0)['passed'])
        self.assertFalse(outcome('test-test-veil_forms',log,0)['passed'])
        self.assertFalse(outcome('test-lib-mtg_desktop',log.replace(names[0],'unknown'),0)['passed'])

    def test_duplicate_cargo_client_rows_bind_latest_inventory_without_overwriting_frozen_elf(self):
        # Synthetic parser-layer fixture only, never compilation/execution credit.
        with tempfile.TemporaryDirectory() as directory:
            base=Path(directory); binary=base/'fake';binary.write_bytes(b'\x7fELFsynthetic')
            calls=[]
            def cargo(command,**kwargs):
                fresh=bool(calls);calls.append(command)
                row=dict(reason='compiler-artifact',package_id='path+file:///synthetic/mtg-desktop#0.1.0',executable=str(binary),target=dict(kind=['bin'],name='mtg-desktop-worker'),profile=dict(test=False),fresh=fresh)
                kwargs['stdout'].write(json.dumps(row)+'\n'+json.dumps(dict(reason='build-finished',success=True))+'\n')
                return SimpleNamespace(returncode=0)
            out=base/'package'
            with patch('run_veil_hosts.sources',return_value={}),patch('run_veil_hosts.commands',return_value=[['synthetic0'],['synthetic1']]),patch('run_veil_hosts.subprocess.run',side_effect=cargo):
                self.assertEqual(build(out),0)
            receipt=json.loads((out/'receipt.json').read_text())
            self.assertTrue(receipt['binaries']['client-bin-mtg-desktop-worker']['artifact']['fresh'])

    def witness(self):
        view=dict(state=dict(own_hand=[dict(id=1,card='VEIL counter 0')],life=[20,20]),stack=[dict(object=2,controller='Two',kind={'Targeted':{}})],uncounterable_players=['Two'])
        after=dict(state=dict(life=[0,20]),stack=[])
        return dict(events=[dict(Game=dict(case=dict(decisions=[dict(actor='One',action={'Cast':dict(spell=1,target={'Object':2})})]),checkpoints=[dict(observations=[view,view]),dict(observations=[after,after])]))])

    def test_triggered_or_activated_ability_never_supplies_a_protected_spell_witness(self):
        record=self.witness()
        self.assertEqual(len(spell_witnesses(record,'One')),1)
        for kind in ('TriggeredAbility','TargetedAbility','TargetedTrigger','PlayerTrigger','Ability','unknown'):
            changed=copy.deepcopy(record)
            changed['events'][0]['Game']['checkpoints'][0]['observations'][0]['stack'][0]['kind']={kind:{}}
            self.assertEqual(spell_witnesses(changed,'One'),[])

    def test_witness_requires_actual_protected_damage_resolution_after_counter(self):
        record=self.witness()
        record['events'][0]['Game']['checkpoints'][1]['observations'][0]['state']['life']=[20,20]
        with self.assertRaises(ValueError):spell_witnesses(record,'One')


if __name__=='__main__':
    unittest.main()
