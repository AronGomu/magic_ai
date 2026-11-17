"""Fail-closed three-engine M02 traces bound to inputs, executions and source identities."""
import argparse,json,xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT,sha
from prepare_r01_native import check_snapshot,save
from run_m02_native import CLASS,SPECS
from verify_m01_native import differences,pristine_archive,require,read
INPUTS=ROOT/'fixtures/m02-native/scenarios'
PROBE=ROOT/'crates/mtg-core/src/game/countering_shared_native_tests.rs'


def cases():
    result={p.stem:read(p) for p in INPUTS.glob('*.json')}
    require(len(result)==9,'missing native contract cases')
    return result


def compare_projections(case,projections):
    require(set(projections)=={'rust','forge','xmage'},'all three engines required')
    require(case['contract']==1 and case['name'] in cases() and case==cases()[case['name']],'unknown or modified input contract')
    require(len(case['expected']['checkpoints'])==len(case['operations'])+1,'oracle checkpoint count')
    require([o['key'] for o in case['objects']]==[o['key'] for o in case['expected']['checkpoints'][0]['objects']],'oracle object identity')
    for engine,trace in projections.items():
        delta=differences(case['expected'],trace)
        require(not delta,engine+' differs from independent input oracle: '+str(delta[:12]))
    return dict(name=case['name'],exact=True,checkpoints=len(case['expected']['checkpoints']),
                candidate_sets=len(case['expected']['checkpoints']),original_translation_credit=0)


def junit(path,count,package):
    suite=ET.parse(path).getroot()
    require({k:int(suite.attrib[k]) for k in ('tests','errors','failures','skipped')}==dict(tests=count,errors=0,failures=0,skipped=0),'JUnit counts')
    rows=suite.findall('testcase')
    require(len(rows)==count and len({r.attrib['name'] for r in rows})==count,'JUnit missing/duplicate cases')
    require(all(r.attrib['classname']==package+'.'+CLASS and r.attrib['name'].startswith('runScenario') and not any(r.find(k) is not None for k in ('skipped','error','failure')) for r in rows),'JUnit class/method/outcome')


def native(base,engine,attempt):
    out=base/'runs'/engine/attempt;r=read(out/'receipt.json');prep=read(base/'preparation.json')
    require(r['exit_code']==0 and r['sources_unchanged'] is True,'native execution/source failure')
    require(r['pin']==prep[engine] and r['pin']['revision']==read(ROOT/'data/reference-engines.json')[engine]['revision'],'native pin')
    require(r['log_sha256']==sha(out/'maven.log') and r['junit_sha256']==sha(out/'junit.xml'),'native log/JUnit changed')
    expected={p.name:sha(p) for p in INPUTS.glob('*.json')}
    require(r['inputs']==expected and r['results'].keys()==expected.keys(),'input/result set')
    module,package=SPECS[engine];junit(out/'junit.xml',len(expected),package)
    adapter=ROOT/'tools/m02-adapters'/engine/(CLASS+'.java')
    require(r['adapter_sha256']==sha(adapter)==sha(out/adapter.name),'adapter bytes')
    require(r['source_manifest_sha256']==sha(out/'sources.json'),'source manifest')
    files=read(out/'sources.json');require(check_snapshot(base/engine,files),'native source drift')
    require(files[module+'/src/test/java/'+package.replace('.','/')+'/'+adapter.name]==sha(adapter),'adapter installed source')
    archive=pristine_archive(base,engine,files,r['pin'])
    compiled={str(p.relative_to(base/engine)):sha(p) for p in (base/engine/module/'target/test-classes').rglob(CLASS+'*.class')}
    require(compiled,'native test class missing')
    runtime_names={'CounterEffect.class','CantBeCounteredControlledEffect.class','Spell.class','StackAbility.class','CleanupStep.class','UntapStep.class','PhaseHandler.class','ReplacementHandler.class','EffectEffect.class','SpellAbilityStackInstance.class'}
    for module_name in (('forge-game',) if engine=='forge' else ('Mage',)):
        for path in (base/engine/module_name/'target/classes').rglob('*.class'):
            if path.name in runtime_names:compiled[str(path.relative_to(base/engine))]=sha(path)
    require(len(compiled)>=4,'missing native runtime binary bindings')
    projections={}
    for name,digest in expected.items():
        require(sha(out/'inputs'/name)==digest,'retained input changed')
        require(sha(out/'results'/name)==r['results'][name],'retained output changed')
        projections[Path(name).stem]=read(out/'results'/name)
    return projections,dict(receipt=str(out/'receipt.json'),receipt_sha256=sha(out/'receipt.json'),compiled_classes=compiled,archive=archive)


def verify(base,rust,forge_attempt,xmage_attempt,output):
    output.mkdir(parents=True,exist_ok=False)
    r=read(rust/'receipt.json');expected={p.name:sha(p) for p in INPUTS.glob('*.json')}
    require(r['exit_code']==0 and r['input_sha256']==expected and r['results'].keys()==expected.keys(),'Rust execution/input/output set')
    require(r['binary_sha256']==sha(rust/'core-tests') and r['log_sha256']==sha(rust/'tests.log'),'Rust binary/log identity')
    # A zero-test filter is not an execution pass.
    log=(rust/'tests.log').read_text();require('1 passed; 0 failed' in log and 'm02_shared_native_mechanic_traces ... ok' in log,'Rust probe did not execute')
    natives={};bindings={}
    for engine,attempt in [('forge',forge_attempt),('xmage',xmage_attempt)]:natives[engine],bindings[engine]=native(base,engine,attempt)
    core={str(p.relative_to(ROOT)):sha(p) for p in (ROOT/'crates/mtg-core/src').rglob('*.rs') if p.name!='tests.rs' and not p.name.endswith('_tests.rs')}
    rows=[]
    for name,case in cases().items():
        require(sha(rust/'inputs'/(name+'.json'))==expected[name+'.json'],'retained Rust input changed')
        path=rust/'results'/(name+'.json');require(sha(path)==r['results'][path.name],'Rust output bytes')
        trace=read(path);require(trace['input_sha256']==expected[path.name],'Rust compiled input identity')
        require(trace['compiled_probe_sha256']==sha(PROBE) and trace['compiled_core_sources']==core,'Rust compiled source identity')
        require(len(trace['snapshot_hashes'])==len(case['expected']['checkpoints']) and all(len(h)==64 for h in trace['snapshot_hashes']),'Rust checkpoint hashes')
        rows.append(compare_projections(case,{'rust':trace['projection'],'forge':natives['forge'][name],'xmage':natives['xmage'][name]}))
    report=dict(status='executed authored mechanics exact against input oracle and all engines',rules_schema=42,cases=rows,native_bindings=bindings,rust_receipt_sha256=sha(rust/'receipt.json'),compiled_core_sources=core,original_translation_credit=0,whole_card_or_deck_qualified=False,limitations=['Giant Growth is an authored rule-effect source, not a Veil cast.','Cancel/Trickbind and Giant Growth are predicate/source fixtures; their other text is not implemented in Rust.','Cleanup includes the following Two-player untap boundary; native XMage invokes those native step components directly.','Conditional cases decline payment with no available mana; paid conditional choices and copies/control changes remain core-test coverage, not shared native coverage.','Test-only checkpoint projections are not production rules recordings.'])
    save(output/'comparison.json',report);return report

if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('base',type=Path);p.add_argument('rust',type=Path);p.add_argument('output',type=Path);p.add_argument('--forge-attempt',required=True);p.add_argument('--xmage-attempt',required=True);a=p.parse_args()
    print(json.dumps(verify(a.base.resolve(),a.rust.resolve(),a.forge_attempt,a.xmage_attempt,a.output.resolve())['cases'],indent=2))
