"""Adversarial checker tests use synthetic receipts, never executed-engine credit."""
import copy,json,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
from verify_veil_native import junit,snapshot_bindings,rust_build,verify
from verify_veil_projections import cases
from run_veil_rust import sources,ROOT,PROBE
from compare_damage_scenarios import sha
from build_veil_probe import COMMAND,artifact

class VeilNativeTests(unittest.TestCase):
    def test_compiled_manifest_binds_all_current_runtime_and_feature_inputs(self):
        import re
        text=PROBE.read_text()
        names=set(re.findall(r'"((?:crates|data)/[^" ]+|Cargo\.(?:lock|toml))"\s*,\s*hash\(include_bytes!',text))
        self.assertEqual(names,set(sources()))
        # The oracle is used exactly once, only for the final equality assertion.
        self.assertEqual(text.count('input["expected"]'),1)
        self.assertLess(text.index('"projection":projection'),text.index('input["expected"]'))
    def test_junit_rejects_zero_skip_failure_duplicate_wrong_class(self):
        valid='<testsuite tests="2" failures="0" errors="0" skipped="0">'+''.join('<testcase classname="pkg.MagicAiVeilTest" name="runScenario['+str(i)+']"/>' for i in range(2))+'</testsuite>'
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)/'junit.xml';p.write_text(valid);junit(p,2,'pkg')
            for invalid in [valid.replace('runScenario[1]','runScenario[0]'),valid.replace('tests="2"','tests="0"'),valid.replace('pkg.','other.'),valid.replace('/>','><skipped/></testcase>',1),valid.replace('/>','><failure/></testcase>',1)]:
                p.write_text(invalid)
                with self.assertRaises(ValueError):junit(p,2,'pkg')
    def build(self,b):
        row=dict(reason='compiler-artifact',package_id='path+file:///repo/mtg-cards#0.1.0',executable='/unused/cargo/binary',target={'name':'veil_native','kind':['test']},profile={'test':True},features=['qualification'])
        (b/'cargo.jsonl').write_text(json.dumps(row)+'\n'+json.dumps(dict(reason='build-finished',success=True))+'\n');(b/'cargo.stderr').write_text('')
        (b/'veil-tests').write_bytes(b'\x7fELFsynthetic-fixture-not-an-executed-test')
        (b/'build_veil_probe.py').write_bytes((ROOT/'tools/build_veil_probe.py').read_bytes())
        r=dict(exit_code=0,sources_unchanged=True,command=COMMAND,source_sha256=sources(),probe_sha256=sha(PROBE),log_sha256=sha(b/'cargo.jsonl'),stderr_sha256=sha(b/'cargo.stderr'),artifact=row,binary_sha256=sha(b/'veil-tests'),build_tool_sha256=sha(b/'build_veil_probe.py'))
        (b/'receipt.json').write_text(json.dumps(r));(b/'context.json').write_text(json.dumps(dict(command=COMMAND,cwd=str(ROOT),sources=sources(),probe_sha256=sha(PROBE))))
        return r
    def test_build_source_binary_and_cargo_inventory_mutations_fail_closed(self):
        with tempfile.TemporaryDirectory() as d:
            b=Path(d);r=self.build(b);rust_build(b) # Synthetic acceptance of one validation layer, not full verify.
            for mutate in [lambda r:r.update(exit_code=143),lambda r:r.update(binary_sha256='0'*64),lambda r:r.update(sources_unchanged=False),lambda r:r['source_sha256'].clear(),lambda r:r.update(probe_sha256='0'*64),lambda r:r.update(command=['cargo','test']),lambda r:r['artifact'].update(features=[])]:
                changed=copy.deepcopy(r);mutate(changed);(b/'receipt.json').write_text(json.dumps(changed))
                with self.assertRaises(ValueError):rust_build(b)
            (b/'receipt.json').write_text(json.dumps(r));(b/'veil-tests').write_bytes(b'changed-after-build')
            with self.assertRaises(ValueError):rust_build(b)
    def test_zero_test_or_wrong_target_cargo_inventory_cannot_supply_binary(self):
        with self.assertRaises(ValueError):artifact(json.dumps(dict(reason='build-finished',success=False)))
        with self.assertRaises(ValueError):artifact(json.dumps(dict(reason='build-finished',success=True)))
    def test_missing_rust_or_native_execution_never_becomes_projection_acceptance(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d)
            with self.assertRaises(FileNotFoundError):verify(root/'native',root/'rust','first','first',root/'comparison')
            failure=json.loads((root/'comparison/failure.json').read_text());self.assertFalse(failure['accepted'])
            self.assertFalse((root/'comparison/comparison.json').exists())
            with self.assertRaises(FileExistsError):verify(root/'native',root/'rust','first','first',root/'comparison')
    def test_native_loaded_classes_are_bound_to_runtime_resources(self):
        from veil_evidence import CLASSES
        for engine,names in CLASSES.items():
            source=(ROOT/'tools/veil-adapters'/engine/'MagicAiVeilTest.java').read_text()
            for name in names:self.assertIn('"'+name+'"',source)
            self.assertIn('getResourceAsStream',source)
            self.assertIn('"input_sha256"',source)
            self.assertIn('"loaded_classes"',source)
    def test_native_receipt_failures_do_not_get_accepted_from_matching_projections(self):
        from verify_veil_native import native
        import tarfile,io
        from veil_evidence import CLASSES,tooling,TOOLS
        from run_m02_native import SPECS,HISTORY
        for engine in ['forge','xmage']:
            with tempfile.TemporaryDirectory() as d:
                base=Path(d);out=base/'runs'/engine/'first';out.mkdir(parents=True)
                (out/'inputs').mkdir();(out/'results').mkdir();module,package=SPECS[engine]
                pins=json.loads((ROOT/'data/reference-engines.json').read_text());prep={engine:dict(revision=pins[engine]['revision'],archive_sha256='synthetic')};(base/'preparation.json').write_text(json.dumps(prep))
                adapter=ROOT/'tools/veil-adapters'/engine/'MagicAiVeilTest.java';(out/adapter.name).write_bytes(adapter.read_bytes())
                installed=module+'/src/test/java/'+package.replace('.','/')+'/'+adapter.name
                files={installed:sha(adapter)};(out/'sources.json').write_text(json.dumps(files))
                with tarfile.open(base/(engine+'.tar'),'w'):pass
                expected={}
                classes={name:dict(path='synthetic/'+name,sha256='a'*64) for name in CLASSES[engine]}
                for name,c in cases().items():
                    src=ROOT/'fixtures/veil-native/scenarios'/(name+'.json');(out/'inputs'/src.name).write_bytes(src.read_bytes());expected[src.name]=sha(src)
                    (out/'results'/src.name).write_text(json.dumps(dict(projection=c['expected'],input_sha256=sha(src),loaded_classes={k:v['sha256'] for k,v in classes.items()})))
                count=len(expected);xml='<testsuite tests="'+str(count)+'" failures="0" errors="0" skipped="0">'+''.join('<testcase classname="'+package+'.MagicAiVeilTest" name="runScenario['+str(i)+']"/>' for i in range(count))+'</testsuite>'
                (out/'junit.xml').write_text(xml);(out/'maven.log').write_text('synthetic layer fixture, never an executed native pass')
                command=[str(HISTORY/'.tmp/toolchains/apache-maven-3.9.11/bin/mvn'),'-B','-ntp','-o','-Dmaven.repo.local='+str(base/'m2'),'-pl',module,'-am','-Dtest=MagicAiVeilTest','-Dsurefire.failIfNoSpecifiedTests=false','-Djava.awt.headless=true','-Dmagicai.scenarios='+str(out/'inputs'),'-Dmagicai.output='+str(out/'results'),'test']
                context=dict(command=command,cwd=str(base/engine),pin=prep[engine]);(out/'context.json').write_text(json.dumps(context));(out/'execution.json').write_text(json.dumps(dict(exit_code=0)))
                r=dict(**context,exit_code=0,sources_unchanged=True,log_sha256=sha(out/'maven.log'),junit_sha256=sha(out/'junit.xml'),junit=dict(tests=count,failures=0,errors=0,skipped=0),inputs=expected,results={p.name:sha(p) for p in (out/'results').iterdir()},adapter_sha256=sha(adapter),source_manifest_sha256=sha(out/'sources.json'));(out/'receipt.json').write_text(json.dumps(r))
                for name in TOOLS:
                    p=out/'tooling'/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes((ROOT/name).read_bytes())
                b=dict(shared_receipt_sha256=sha(out/'receipt.json'),execution_sha256=sha(out/'execution.json'),tooling_sha256=tooling(),tooling_unchanged=True,compiled_classes=classes,loaded_classes_verified=True);(out/'veil-bindings.json').write_text(json.dumps(b))
                # Mock expensive physical archive/source/class inventories, never
                # the receipt/resource/JUnit checks under test or full verify().
                with patch('verify_veil_native.pristine_archive',return_value={}),patch('verify_veil_native.check_snapshot',return_value=True),patch('verify_veil_native.compiled',return_value=classes):
                    native(base,engine,'first')
                    for mutate in [lambda b:b.update(loaded_classes_verified=False),lambda b:b.update(compiled_classes={}),lambda b:b.update(execution_sha256='b'*64),lambda b:b.update(tooling_unchanged=False)]:
                        bad=copy.deepcopy(b);mutate(bad);(out/'veil-bindings.json').write_text(json.dumps(bad))
                        with self.assertRaises(ValueError):native(base,engine,'first')
                    (out/'veil-bindings.json').write_text(json.dumps(b))
                    result=out/'results/veilNoDraw.json';trace=json.loads(result.read_text());trace['loaded_classes'].pop(next(iter(trace['loaded_classes'])));result.write_text(json.dumps(trace));r['results'][result.name]=sha(result);(out/'receipt.json').write_text(json.dumps(r));b['shared_receipt_sha256']=sha(out/'receipt.json');(out/'veil-bindings.json').write_text(json.dumps(b))
                    with self.assertRaises(ValueError):native(base,engine,'first')

    def test_snapshot_fields_identity_history_and_hash_mutations_are_rejected(self):
        from verify_veil_native import digest
        c=cases()['veilNoDraw'];trace={'projection':copy.deepcopy(c['expected']),'snapshots':[],'identities':[]}
        mapping={'source':1,'probe':2,'forest':3}
        for i,row in enumerate(trace['projection']['checkpoints']):
            if i:mapping['source']=7+i
            ids=copy.deepcopy(mapping);trace['identities'].append(ids)
            objects={str(ids[o['key']]):{k:o[k] for k in ['card','owner','controller','zone','tapped']} for o in row['objects']}
            raw=dict(state={'life':row['life'],'objects':objects},mana=row['mana'],turn={'libraries':[[4,5],[6,7]]},stack=[dict(object=ids[x['key']]) for x in reversed(row['stack'])],cast_colors_this_turn=[['Green'] if i else [],[]])
            trace['snapshots'].append(raw)
        trace['snapshot_hashes']=[digest(s) for s in trace['snapshots']];snapshot_bindings(c,trace)
        for mutate in [lambda t:t['snapshots'][-1]['cast_colors_this_turn'].__setitem__(1,['Blue']),lambda t:t['snapshots'][0]['state']['objects']['1'].update(controller='Two'),lambda t:t['identities'][0].update(source=99),lambda t:t['snapshots'][-1]['turn']['libraries'][0].pop(),lambda t:t['snapshots'][1]['stack'].clear()]:
            bad=copy.deepcopy(trace);mutate(bad);bad['snapshot_hashes']=[digest(s) for s in bad['snapshots']]
            with self.assertRaises((ValueError,KeyError)):snapshot_bindings(c,bad)
        bad=copy.deepcopy(trace);bad['snapshot_hashes'][0]='0'*64
        with self.assertRaises(ValueError):snapshot_bindings(c,bad)

    def test_raw_snapshot_bindings_reject_oracle_only_data(self):
        for c in cases().values():
            with self.assertRaises(KeyError):snapshot_bindings(c,{'projection':c['expected']})

if __name__=='__main__':unittest.main()
