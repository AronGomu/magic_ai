"""V2 acceptance entry point: receipts first, actual intermediate traces second.

The legacy final-state comparator is preserved unchanged. No standalone JSON
trace can qualify through this CLI without build/run/JUnit/source/input gates.
"""
import argparse
import hashlib
import json
import tarfile
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from prepare_r01_native import inventory, check_snapshot
from m03c_trace_contract import METHODS, PROTECTOR, PIN, require, compare_intermediate, protector_discrepancy
from run_m03c_trace_native import CLASS, CLASSES, source_unchanged
from run_m03c_trace_rust import COMMAND, TEST, sources
from compare_m03c import compare as final_compare


def load(p):return json.loads(p.read_text())

def bound(path, digest):
    require(path.is_file() and sha(path)==digest,'missing/changed evidence: '+str(path))

def exact_files(directory, expected):
    require({str(p.relative_to(directory)):sha(p) for p in directory.rglob('*') if p.is_file()}==expected,'input inventory changed/incomplete: '+str(directory))


def junit(path):
    root=ET.parse(path).getroot()
    require({k:int(root.attrib[k]) for k in ('tests','failures','errors','skipped')}==dict(tests=3,failures=0,errors=0,skipped=0),'JUnit incomplete/failed/skipped')
    cases=root.findall('testcase')
    require(len(cases)==3 and {c.attrib['name'] for c in cases}=={'recordAttack','recordBlocked','recordProtector'},'wrong JUnit cases')
    require(all(c.attrib['classname']=='org.mage.test.magicai.'+CLASS and not any(c.find(tag) is not None for tag in ('failure','error','skipped')) for c in cases),'JUnit testcase outcome/class')


def native_gate(directory):
    r=load(directory/'receipt.json');t=load(directory/'trace-receipt.json')
    require(t['format']=='m03c-intermediate-v2','wrong native format')
    bound(directory/'receipt.json',t['base_receipt_sha256'])
    bound(ROOT/'tools/run_m03c_trace_native.py',t['runner_sha256']);bound(directory/'trace-runner.py',t['runner_sha256'])
    bound(ROOT/'tools/run_m03c_originals.py',t['base_runner_sha256'])
    require(r['exit_code']==0 and r['sources_unchanged'] is True and all(r['acceptance_checks'].values()),'native execution/source gate')
    require(r['junit']==dict(tests=3,failures=0,errors=0,skipped=0),'native JUnit receipt')
    bound(directory/'junit.xml',r['junit_sha256']);junit(directory/'junit.xml')
    bound(directory/'maven.log',r['log_sha256']);bound(directory/'sources.json',r['source_manifest_sha256'])
    require(r['pin']['revision']==PIN,'wrong native revision')
    pins=load(ROOT/'fixtures/m03c/trace-source-pins.json')
    require(pins['revision']==PIN,'source pin revision')
    manifest=load(directory/'sources.json');source=Path(t['source'])
    require(source==Path(r['cwd']),'native source path differs')
    require(source_unchanged(source,manifest),'native sources changed since execution')
    for path,digest in pins['sources'].items(): require(manifest.get(path)==digest,'pinned engine source mismatch: '+path)
    archive=source.parent/'xmage.tar'
    bound(archive,pins['archive_sha256']);require(r['pin']['archive_sha256']==pins['archive_sha256'],'wrong pristine archive')
    with tarfile.open(archive) as tar:
        originals={m.name:hashlib.sha256(tar.extractfile(m).read()).hexdigest() for m in tar.getmembers() if m.isfile()}
    require(all(manifest.get(p)==h for p,h in originals.items()),'native archive/source manifest differs')
    adapter='Mage.Tests/src/test/java/org/mage/test/magicai/'+CLASS+'.java'
    require(set(manifest)==set(originals)|{adapter},'unexpected native source overlay')
    bound(ROOT/'tools/m03-adapters/xmage'/f'{CLASS}.java',r['adapter_sha256'])
    require(manifest[adapter]==r['adapter_sha256'],'compiled adapter source mismatch')
    bound(directory/f'{CLASS}.java',r['adapter_sha256'])
    require(set(t['classes'])==set(CLASSES),'missing compiled native classes')
    for p,h in t['classes'].items():
        bound(source/p,h);bound(directory/'frozen-classes'/p,h)
    exact_files(directory/'inputs',r['inputs'])
    require(r['inputs']==inventory(ROOT/'fixtures/m03c/originals'),'native input drift')
    require(set(r['results'])=={m+'.json' for m in (*METHODS,PROTECTOR)},'native result inventory')
    exact_files(directory/'results',r['results'])
    require('-Dtest='+CLASS+'#recordAttack+recordBlocked+recordProtector' in r['command'] and '-Djava.awt.headless=true' in r['command'],'native executed command mismatch')
    return r


def rust_gate(directory):
    r=load(directory/'receipt.json')
    require(r['format']=='m03c-intermediate-v2' and r['build_exit_code']==0 and r['exit_code']==0 and r['source_unchanged'] is True,'Rust build/run failed or stale')
    require(r['sources']==sources(),'Rust source/content tree differs from executed build')
    bound(ROOT/'tools/run_m03c_trace_rust.py',r['runner_sha256']);bound(directory/'runner.py',r['runner_sha256'])
    bound(directory/'probe.rs',r['sources']['crates/mtg-replay/tests/m03c.rs'])
    exact_files(directory/'inputs',r['inputs']);require(r['inputs']==inventory(ROOT/'fixtures/m03c'),'Rust input drift')
    require(r['command']==COMMAND,'Rust build command mismatch')
    bound(directory/'cargo.jsonl',r['cargo_sha256']);bound(directory/'cargo.stderr',r['stderr_sha256'])
    messages=[json.loads(line) for line in (directory/'cargo.jsonl').read_text().splitlines() if line.startswith('{')]
    require(messages[-1].get('reason')=='build-finished' and messages[-1].get('success') is True,'Cargo completion missing')
    artifacts=[a for a in messages if a.get('reason')=='compiler-artifact' and a.get('target',{}).get('name')=='m03c' and a.get('executable') and a.get('profile',{}).get('test')]
    require(artifacts==[r['artifact']],'Cargo test artifact identity')
    bound(directory/'test-binary',r['binary_sha256'])
    require(r['run_command']==[str(directory/'test-binary'),TEST,'--exact','--nocapture'],'Rust execution filter mismatch')
    bound(directory/'tests.log',r['log_sha256'])
    log=(directory/'tests.log').read_text()
    require('test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out' in log and 'test '+TEST+' ... ok' in log,'Rust exact test success/verification missing')
    require(set(r['results'])=={m+suffix for m in METHODS for suffix in ('.json','.trace.json')},'Rust missing replay/trace')
    exact_files(directory/'results',r['results'])
    return r


def accept(rust, native):
    rr=rust_gate(rust);nr=native_gate(native)
    comparisons=[]
    for method in METHODS:
        record=load(rust/'results'/f'{method}.json');trace=load(rust/'results'/f'{method}.trace.json');original=load(native/'results'/f'{method}.json')
        final_compare(record,original)
        comparisons.append(compare_intermediate(record,trace,original))
    discrepancy=protector_discrepancy(load(native/'results'/f'{PROTECTOR}.json'))
    return dict(accepted=True,scope='bounded executed combat branches, no M03D/whole-card credit',qualified_cards=0,
                validator_sha256={f:sha(ROOT/'tools'/f) for f in ['compare_m03c_trace.py','m03c_trace_contract.py','compare_m03c.py']},source_pins_sha256=sha(ROOT/'fixtures/m03c/trace-source-pins.json'),
                rust_receipt_sha256=sha(rust/'receipt.json'),native_receipt_sha256=sha(native/'trace-receipt.json'),comparisons=comparisons,protector_disposition=discrepancy)

if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('rust',type=Path);p.add_argument('native',type=Path);p.add_argument('output',type=Path);a=p.parse_args()
    # Reserve output first: never overwrite an earlier result, including failure.
    with a.output.open('x') as stream:
        try: result=accept(a.rust.resolve(),a.native.resolve())
        except Exception as e:
            json.dump(dict(accepted=False,error=type(e).__name__,message=str(e)),stream,indent=2);raise
        json.dump(result,stream,indent=2)
