"""Synthetic negative tests for evidence validation; no native runtime credit."""
import copy
import hashlib
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
from m03c_trace_contract import compare_intermediate, protector_discrepancy, PIN
from compare_m03c_trace import bound, exact_files, junit, accept, rust_gate


def payloads(blocked=False):
    method='testAttackBattleBlock' if blocked else 'testAttackBattle'
    objects={}
    for i in range(1,4):objects[str(i)]=dict(id=i,card='Plains',owner='One',controller='One',zone='Battlefield',tapped=True,counters={})
    for i,name,seat in [(4,'Grizzly Bears','One'),(7,'Invasion of Belenon','One'),(8,'Knight Token','One')]+([(6,'Grizzly Bears','Two')] if blocked else []):
        objects[str(i)]=dict(id=i,card=name,owner=seat,controller=seat,zone='Battlefield',tapped=False,counters={'Defense':5} if i==7 else {})
    rph=['pre_attack','post_attack','pre_block','post_block','pre_damage','assigned_active','post_sba']
    snapshots=[];cps=[];native=[]
    for phase in rph:
        obs=copy.deepcopy(objects)
        post=phase=='post_sba'
        if post:
            if blocked:
                for i in (4,6):obs[str(i)]['zone']='Graveyard'
            else:obs['7']['counters']['Defense']=3
        if phase!='pre_attack':obs['4']['tapped']=True
        combat=dict(attackers={},blockers={},pending_damage=[])
        if phase!='pre_attack' and not (post and blocked):
            combat['attackers']['4']=dict(destination={'Object':7},defending_player='Two',blocked=blocked and phase in ('post_block','pre_damage','assigned_active'),blockers=[6] if blocked and phase in ('post_block','pre_damage','assigned_active') else [])
        if phase=='assigned_active':combat['pending_damage']=[dict(source=4,damage=[dict(recipient={'Object':6 if blocked else 7},amount=2)])]
        step='DeclareAttackers' if phase in ('pre_attack','post_attack') else 'DeclareBlockers' if phase in ('pre_block','post_block') else 'CombatDamage'
        pending={'pre_attack':'Attackers','pre_block':'Blockers','pre_damage':{'Damage':'One'},'assigned_active':{'Damage':'Two'}}.get(phase)
        snap=dict(state=dict(objects=obs,life=[20,20]),battle_protectors={'7':'Two'},turn=dict(step=step,pending=pending,combat=combat))
        snapshots.append(json.dumps(snap,separators=(',',':')))
        view=dict(turn=dict(combat=copy.deepcopy(combat)),state=dict(life=[20,20],public_objects=copy.deepcopy(list(obs.values()))),creatures=[],battles=[dict(object=7,protector='Two')])
        prompt=None
        if phase=='pre_attack':prompt={'Attackers':dict(actor='One',candidates=[4],destinations=[{'Player':'Two'},{'Object':7}])}
        if phase=='pre_block':prompt={'Blockers':dict(actor='Two',legal_pairs=[dict(blocker=6,attacker=4)] if blocked else [])}
        if phase=='assigned_active':prompt={'CombatDamage':dict(actor='Two',sources=[dict(source=6,recipients=[{'Object':4}],power=2)] if blocked else [])}
        cps.append(dict(state_hash=hashlib.sha256(snapshots[-1].encode()).hexdigest(),observations=[copy.deepcopy(view),copy.deepcopy(view)],turn_prompt=prompt))
        if phase=='assigned_active':continue
        battlefield=[dict(id='n'+str(o['id']),name=o['card'],owner=o['owner'],controller=o['controller'],protector='Two' if o['id']==7 else 'none',defense=o['counters'].get('Defense',0),tapped=o['tapped'],damage=0) for o in obs.values() if o['zone']=='Battlefield']
        groups=[] if phase=='pre_attack' or (post and blocked) else [dict(destination='n7',defender='Two',attackers=['n4'],blockers=['n6'] if blocked and phase in ('post_block','pre_damage') else [])]
        row=dict(phase='priority' if post else phase,step='Declare Attackers' if 'attack' in phase else 'Declare Blockers' if 'block' in phase else 'Combat Damage',turn=1,life=[20,20],battlefield=battlefield,groups=groups,legal_blocks=[dict(blocker='n6',attacker='n4')] if blocked else [],graveyards=[['Grizzly Bears'],['Grizzly Bears']] if post and blocked else [[],[]])
        row['attack_legality']=[dict(attacker='n4',destination='n7',allowed=True,attacker_can_attack=True,destination_in_defenders=True)]
        if post:
            pre=copy.deepcopy(native[-1]);pre['phase']='pre_sba'
            if blocked:
                for o in pre['battlefield']:
                    if o['name']=='Grizzly Bears':o['damage']=2
            else:next(o for o in pre['battlefield'] if o['name']=='Invasion of Belenon')['defense']=3
            damages=[('n4','n6' if blocked else 'n7',2)]+([('n6','n4',2)] if blocked else [])
            for source,recipient,amount in damages:
                event=copy.deepcopy(pre);event['phase']='damage_event';event['damage']=dict(source=source,recipient=recipient,amount=amount);native.append(event)
            native.append(pre)
        native.append(row)
    final=copy.deepcopy(native[-1]);final.update(step='End Turn',groups=[]);native.append(final)
    record=dict(schema=42,engine_source_hash='engine',content_hash='content',case=dict(source=dict(method=method,revision=PIN),decisions=[{}]*6),checkpoints=cps)
    trace=dict(snapshots=snapshots,replay_verified=True,engine_source_hash='engine',content_hash='content')
    return record,trace,dict(original_method=method,original_assertions_passed=True,strict_failure=None,checkpoints=native)


class IntermediateTests(unittest.TestCase):
    def mutate(self,change,blocked=True):
        args=payloads(blocked);change(*args)
        with self.assertRaises((ValueError,StopIteration,KeyError)):compare_intermediate(*args)

    def test_expected_executed_projections(self):
        for blocked in (False,True):self.assertEqual(compare_intermediate(*payloads(blocked))['qualified_cards'],0)

    def test_destination_identity_mutation(self):
        self.mutate(lambda r,t,n:n['checkpoints'][1]['groups'][0].update(destination='n8'))

    def test_attack_candidate_set_mutation(self):
        self.mutate(lambda r,t,n:n['checkpoints'][0]['attack_legality'][0].update(allowed=False))

    def test_defender_mutation(self):
        self.mutate(lambda r,t,n:n['checkpoints'][2]['groups'][0].update(defender='One'))

    def test_blocker_set_mutation(self):
        self.mutate(lambda r,t,n:n['checkpoints'][2].update(legal_blocks=[]))

    def test_block_assignment_mutation(self):
        self.mutate(lambda r,t,n:n['checkpoints'][3]['groups'][0].update(blockers=[]))

    def test_damage_event_mutation(self):
        self.mutate(lambda r,t,n:next(row for row in n['checkpoints'] if row['phase']=='damage_event')['damage'].update(amount=1))

    def test_pre_sba_marked_damage_mutation(self):
        self.mutate(lambda r,t,n:next(o for row in n['checkpoints'] if row['phase']=='pre_sba' for o in row['battlefield'] if o['name']=='Grizzly Bears').update(damage=0))

    def test_native_priority_must_be_in_the_damage_step(self):
        self.mutate(lambda r,t,n:[row.update(step='End Combat') for row in n['checkpoints'] if row['phase']=='priority' and row['step']=='Combat Damage'])

    def test_missing_phase(self):
        self.mutate(lambda r,t,n:n['checkpoints'].pop(3))

    def test_phase_order_mutation(self):
        self.mutate(lambda r,t,n:n['checkpoints'].reverse())

    def test_snapshot_replay_hash_mutation(self):
        self.mutate(lambda r,t,n:t['snapshots'].__setitem__(1,t['snapshots'][1]+' '))

    def test_replay_verification_and_observations(self):
        self.mutate(lambda r,t,n:t.update(replay_verified=False))
        self.mutate(lambda r,t,n:r['checkpoints'][2]['observations'][1]['turn']['combat']['attackers']['4'].update(destination={'Object':8}))

    def test_input_echo_is_not_executed_damage(self):
        r,t,n=payloads();r['case']['decisions']=[dict(action='lies about attacks')]*6
        # Input actions are not read as combat evidence. Removing engine data fails.
        compare_intermediate(r,t,n)
        n['checkpoints'][1]['groups']=[]
        with self.assertRaises(ValueError):compare_intermediate(r,t,n)

    def test_post_sba_deaths_mutation(self):
        self.mutate(lambda r,t,n:n['checkpoints'][-1].update(graveyards=[[],[]]))

    def test_public_counter_and_tap_mutations(self):
        self.mutate(lambda r,t,n:r['checkpoints'][3]['observations'][1]['state']['public_objects'][4]['counters'].update(Defense=1))
        self.mutate(lambda r,t,n:n['checkpoints'][1]['battlefield'][3].update(tapped=False))

    def test_strict_protector_discrepancy(self):
        _,_,n=payloads(True)
        pre=copy.deepcopy(n['checkpoints'][0]);pre['turn']=2
        pre['battlefield']=[o for o in pre['battlefield'] if o['id']!='n4']
        pre['attack_legality']=[dict(attacker='n6',destination='n7',allowed=False,attacker_can_attack=True,destination_in_defenders=False)]
        post=copy.deepcopy(pre);post['phase']='post_attack'
        n.update(original_method='testCantAttackBattleYouProtect',original_assertions_passed=True,strict_failure=None,checkpoints=[pre,post,dict(copy.deepcopy(post),step='End Turn')])
        self.assertFalse(protector_discrepancy(n)['original_credit'])
        for mutate in [lambda x:x.update(original_assertions_passed=False),lambda x:x.update(strict_failure='different crash'),lambda x:x['checkpoints'][0]['attack_legality'][0].update(allowed=True),lambda x:x['checkpoints'][1]['battlefield'][-1].update(tapped=True)]:
            broken=copy.deepcopy(n);mutate(broken)
            with self.assertRaises(ValueError):protector_discrepancy(broken)


class ReceiptTests(unittest.TestCase):
    def test_missing_receipts_cannot_accept_valid_traces(self):
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaises(FileNotFoundError):accept(Path(tmp),Path(tmp))

    def test_hash_and_input_mutations(self):
        with tempfile.TemporaryDirectory() as tmp:
            p=Path(tmp)/'input.json';p.write_text('original')
            digest=hashlib.sha256(p.read_bytes()).hexdigest();bound(p,digest)
            exact_files(Path(tmp),{'input.json':digest})
            p.write_text('mutation')
            with self.assertRaises(ValueError):bound(p,digest)
            with self.assertRaises(ValueError):exact_files(Path(tmp),{'input.json':digest})
            p.unlink()
            with self.assertRaises(ValueError):bound(p,digest)

    def test_junit_strict_cases_outcomes(self):
        from run_m03c_trace_native import CLASS
        cases=''.join(f'<testcase name="{name}" classname="org.mage.test.magicai.{CLASS}"/>' for name in ['recordAttack','recordBlocked','recordProtector'])
        xml=f'<testsuite tests="3" failures="0" errors="0" skipped="0">{cases}</testsuite>'
        with tempfile.TemporaryDirectory() as tmp:
            p=Path(tmp)/'junit.xml';p.write_text(xml);junit(p)
            for bad in [xml.replace('skipped="0"','skipped="1"'),xml.replace('recordBlocked','wrong'),xml.replace('recordAttack','recordBlocked'),xml.replace('classname="org.mage','classname="wrong'),xml.replace('/>','><failure/></testcase>',1)]:
                p.write_text(bad)
                with self.assertRaises(ValueError):junit(p)

    def test_stale_source_and_failed_run_gate(self):
        with tempfile.TemporaryDirectory() as tmp:
            p=Path(tmp);r=dict(format='m03c-intermediate-v2',build_exit_code=0,exit_code=0,source_unchanged=True,sources={'fake':'digest'})
            (p/'receipt.json').write_text(json.dumps(r))
            with patch('compare_m03c_trace.sources',return_value={'actual':'digest'}):
                with self.assertRaisesRegex(ValueError,'source/content'):rust_gate(p)
            r.update(exit_code=1);(p/'receipt.json').write_text(json.dumps(r))
            with self.assertRaisesRegex(ValueError,'build/run'):rust_gate(p)

class ReceiptBundleTests(unittest.TestCase):
    """Byte-binding gate tests with clearly synthetic binaries/JUnit, no run credit."""
    def setUp(self):
        import tarfile
        from compare_damage_scenarios import sha
        from run_m03c_trace_native import CLASS,CLASSES
        from run_m03c_trace_rust import COMMAND,TEST
        self.tmp=tempfile.TemporaryDirectory();self.addCleanup(self.tmp.cleanup)
        self.root=Path(self.tmp.name);self.rust=self.root/'rust';self.native=self.root/'native/runs/xmage/attempt';self.source=self.root/'native/xmage'
        for p in [self.rust,self.native,self.source,self.root/'tools/m03-adapters/xmage',self.root/'fixtures/m03c/originals']:p.mkdir(parents=True,exist_ok=True)
        for file in ['run_m03c_trace_rust.py','run_m03c_trace_native.py','run_m03c_originals.py']:(self.root/'tools'/file).write_text('synthetic runner')
        adapter='Mage.Tests/src/test/java/org/mage/test/magicai/'+CLASS+'.java'
        (self.root/'tools/m03-adapters/xmage'/f'{CLASS}.java').write_text('synthetic adapter')
        (self.source/'original.java').write_text('synthetic original')
        modules=sorted({path.split('/')[0] for path in CLASSES})
        for module in modules:
            (self.source/module).mkdir(exist_ok=True);(self.source/module/'pom.xml').write_text('<project/>')
        archive=self.source.parent/'xmage.tar'
        with tarfile.open(archive,'w') as tar:
            for path in ['original.java']+[m+'/pom.xml' for m in modules]:tar.add(self.source/path,arcname=path)
        pins=dict(revision=PIN,archive_sha256=sha(archive),sources={'original.java':sha(self.source/'original.java')})
        self.write(self.root/'fixtures/m03c/trace-source-pins.json',pins)
        (self.source/adapter).parent.mkdir(parents=True,exist_ok=True);(self.source/adapter).write_text('synthetic adapter')
        for path in CLASSES:
            p=self.source/path;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(b'synthetic class')
        for method in ['testAttackBattle','testAttackBattleBlock','testCantAttackBattleYouProtect']:self.write(self.root/'fixtures/m03c/originals'/f'{method}.json',{'method':method})
        import shutil
        from prepare_r01_native import inventory
        shutil.copytree(self.root/'fixtures/m03c/originals',self.native/'inputs');shutil.copytree(self.root/'fixtures/m03c',self.rust/'inputs')
        shutil.copy2(self.root/'tools/run_m03c_trace_native.py',self.native/'trace-runner.py');shutil.copy2(self.root/'tools/m03-adapters/xmage'/f'{CLASS}.java',self.native/f'{CLASS}.java')
        manifest=inventory(self.source);self.write(self.native/'sources.json',manifest)
        (self.native/'maven.log').write_text('synthetic Maven success')
        cases=''.join(f'<testcase name="{name}" classname="org.mage.test.magicai.{CLASS}"/>' for name in ['recordAttack','recordBlocked','recordProtector'])
        (self.native/'junit.xml').write_text(f'<testsuite tests="3" failures="0" errors="0" skipped="0">{cases}</testsuite>')
        (self.native/'results').mkdir()
        for method in ['testAttackBattle','testAttackBattleBlock','testCantAttackBattleYouProtect']:self.write(self.native/'results'/f'{method}.json',{})
        self.nr=dict(exit_code=0,sources_unchanged=True,acceptance_checks={'all':True},junit=dict(tests=3,failures=0,errors=0,skipped=0),junit_sha256=sha(self.native/'junit.xml'),log_sha256=sha(self.native/'maven.log'),source_manifest_sha256=sha(self.native/'sources.json'),pin=dict(revision=PIN,archive_sha256=sha(archive)),cwd=str(self.source),adapter_sha256=sha(self.source/adapter),inputs=inventory(self.native/'inputs'),results=inventory(self.native/'results'),command=['-Dtest='+CLASS+'#recordAttack+recordBlocked+recordProtector','-Djava.awt.headless=true'])
        self.nt=dict(format='m03c-intermediate-v2',runner_sha256=sha(self.root/'tools/run_m03c_trace_native.py'),base_runner_sha256=sha(self.root/'tools/run_m03c_originals.py'),source=str(self.source),classes={p:sha(self.source/p) for p in CLASSES})
        for path in CLASSES:
            frozen=self.native/'frozen-classes'/path;frozen.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(self.source/path,frozen)
        self.save_native()
        (self.rust/'runner.py').write_text('synthetic runner');(self.rust/'probe.rs').write_text('synthetic probe');(self.rust/'test-binary').write_bytes(b'synthetic test binary');(self.rust/'cargo.stderr').write_text('')
        self.artifact=dict(reason='compiler-artifact',target=dict(name='m03c'),profile=dict(test=True),executable='/synthetic/original-binary')
        (self.rust/'cargo.jsonl').write_text(json.dumps(self.artifact)+'\n'+json.dumps(dict(reason='build-finished',success=True))+'\n')
        (self.rust/'tests.log').write_text('test '+TEST+' ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n')
        (self.rust/'results').mkdir()
        for method in ['testAttackBattle','testAttackBattleBlock']:
            for suffix in ['.json','.trace.json']:self.write(self.rust/'results'/(method+suffix),{})
        self.rsources={'crates/mtg-replay/tests/m03c.rs':sha(self.rust/'probe.rs')}
        self.rr=dict(format='m03c-intermediate-v2',build_exit_code=0,exit_code=0,source_unchanged=True,sources=self.rsources,runner_sha256=sha(self.rust/'runner.py'),inputs=inventory(self.rust/'inputs'),command=COMMAND,cargo_sha256=sha(self.rust/'cargo.jsonl'),stderr_sha256=sha(self.rust/'cargo.stderr'),artifact=self.artifact,binary_sha256=sha(self.rust/'test-binary'),run_command=[str(self.rust/'test-binary'),TEST,'--exact','--nocapture'],log_sha256=sha(self.rust/'tests.log'),results=inventory(self.rust/'results'))
        self.write(self.rust/'receipt.json',self.rr)
        self.addCleanup(patch.stopall)
        patch('compare_m03c_trace.ROOT',self.root).start();patch('compare_m03c_trace.sources',return_value=self.rsources).start()

    def write(self,path,value):path.write_text(json.dumps(value))
    def save_native(self):
        from compare_damage_scenarios import sha
        self.write(self.native/'receipt.json',self.nr);self.nt['base_receipt_sha256']=sha(self.native/'receipt.json');self.write(self.native/'trace-receipt.json',self.nt)

    def test_complete_synthetic_gate_bundle(self):
        from compare_m03c_trace import native_gate
        native_gate(self.native);rust_gate(self.rust)

    def test_receipt_failure_not_promoted(self):
        from compare_m03c_trace import native_gate
        self.nr['exit_code']=1;self.save_native()
        with self.assertRaisesRegex(ValueError,'native execution'):native_gate(self.native)

    def test_native_junit_mutation_with_resealed_hash(self):
        from compare_m03c_trace import native_gate
        from compare_damage_scenarios import sha
        p=self.native/'junit.xml';p.write_text(p.read_text().replace('recordBlocked','wrong'))
        self.nr['junit_sha256']=sha(p);self.save_native()
        with self.assertRaisesRegex(ValueError,'JUnit cases'):native_gate(self.native)

    def test_native_source_pin_mutation(self):
        from compare_m03c_trace import native_gate
        from compare_damage_scenarios import sha
        p=self.source/'original.java';p.write_text('changed source')
        manifest=json.loads((self.native/'sources.json').read_text());manifest['original.java']=sha(p);self.write(self.native/'sources.json',manifest)
        self.nr['source_manifest_sha256']=sha(self.native/'sources.json');self.save_native()
        with self.assertRaisesRegex(ValueError,'pinned engine'):native_gate(self.native)

    def test_missing_native_class_or_result(self):
        from compare_m03c_trace import native_gate
        (self.source/next(iter(self.nt['classes']))).unlink()
        with self.assertRaisesRegex(ValueError,'missing/changed evidence'):native_gate(self.native)

    def test_input_and_replay_output_gate_mutations(self):
        (self.rust/'inputs/originals/testAttackBattle.json').write_text('changed input')
        with self.assertRaisesRegex(ValueError,'input inventory'):rust_gate(self.rust)
        # Restore inputs to reach the separate replay inventory/hash gate.
        import shutil
        shutil.copy2(self.root/'fixtures/m03c/originals/testAttackBattle.json',self.rust/'inputs/originals/testAttackBattle.json')
        (self.rust/'results/testAttackBattle.trace.json').write_text('changed replay trace')
        with self.assertRaisesRegex(ValueError,'input inventory'):rust_gate(self.rust)

    def test_rust_artifact_and_binary_gate_mutations(self):
        from compare_damage_scenarios import sha
        p=self.rust/'cargo.jsonl';p.write_text(p.read_text().replace('/synthetic/original-binary','/wrong-binary'))
        self.rr['cargo_sha256']=sha(p);self.write(self.rust/'receipt.json',self.rr)
        with self.assertRaisesRegex(ValueError,'artifact identity'):rust_gate(self.rust)
        p.write_text(p.read_text().replace('/wrong-binary','/synthetic/original-binary'))
        self.rr['cargo_sha256']=sha(p);self.write(self.rust/'receipt.json',self.rr)
        (self.rust/'test-binary').write_bytes(b'changed binary')
        with self.assertRaisesRegex(ValueError,'missing/changed evidence'):rust_gate(self.rust)

class SourceInventoryTests(unittest.TestCase):
    def test_native_target_source_package_is_not_hidden_as_build_output(self):
        from run_m03c_trace_native import source_inventory,source_unchanged
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp);(root/'Mage/src/main/java/mage/target').mkdir(parents=True);(root/'Mage/pom.xml').write_text('<project/>')
            source=root/'Mage/src/main/java/mage/target/Target.java';source.write_text('original')
            (root/'Mage/target/classes').mkdir(parents=True);(root/'Mage/target/classes/Target.class').write_bytes(b'synthetic class')
            expected=source_inventory(root)
            self.assertIn('Mage/src/main/java/mage/target/Target.java',expected)
            self.assertNotIn('Mage/target/classes/Target.class',expected)
            source.write_text('mutated')
            self.assertFalse(source_unchanged(root,expected))

    def test_extra_target_directory_in_inputs_is_not_hidden(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp);(root/'target').mkdir();(root/'target/extra.json').write_text('{}')
            with self.assertRaises(ValueError):exact_files(root,{})
