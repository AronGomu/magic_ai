"""Fail-closed execution/source/binary/JUnit checks for printed-Veil traces.
Authored comparison credit only, never original translation or whole-card admission.
"""
import argparse,hashlib,json,re,tarfile,xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT,sha
from prepare_r01_native import check_snapshot,save
from verify_m01_native import require,pristine_archive
from verify_veil_projections import cases,compare_expected
from veil_evidence import CLASS,CLASSES,TOOLS,compiled,tooling
from run_m02_native import SPECS,HISTORY
from run_veil_rust import TEST,INPUTS,PROBE,sources
from build_veil_probe import COMMAND,artifact

def unique(pairs):
    out={}
    for k,v in pairs:
        require(k not in out,'duplicate JSON field '+k);out[k]=v
    return out

def read(p):return json.loads(p.read_text(),object_pairs_hook=unique)
def inputs():return {p.name:sha(p) for p in INPUTS.glob('*.json')}
def canonical(value):return json.dumps(value,sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()
def digest(value):return hashlib.sha256(canonical(value)).hexdigest()
def exact_files(directory,expected):require({p.name for p in directory.iterdir()}==set(expected),'missing/extra files in '+str(directory))
def hex64(s):return isinstance(s,str) and re.fullmatch('[0-9a-f]{64}',s) is not None

def rust_build(base):
    r=read(base/'receipt.json');context=read(base/'context.json')
    require(r['exit_code']==0 and r['sources_unchanged'] is True,'failed/interrupted Rust build')
    require(r['command']==COMMAND and context['command']==COMMAND and context['cwd']==str(ROOT),'wrong Cargo invocation')
    require(r['source_sha256']==sources()==context['sources'] and r['probe_sha256']==sha(PROBE)==context['probe_sha256'],'Rust build source/probe mismatch')
    require(r['log_sha256']==sha(base/'cargo.jsonl') and r['stderr_sha256']==sha(base/'cargo.stderr'),'Cargo log changed')
    require(r['artifact']==artifact((base/'cargo.jsonl').read_text()),'Cargo artifact mismatch')
    a=r['artifact'];require(a['target']['name']=='veil_native' and a['target']['kind']==['test'] and a['profile']['test'] is True and 'qualification' in a['features'] and 'mtg-cards' in a['package_id'],'wrong binary/features/test target')
    require(r['binary_sha256']==sha(base/'veil-tests'),'Cargo frozen binary changed')
    require((base/'veil-tests').read_bytes()[:4]==b'\x7fELF','not a native Rust test binary')
    require(r['build_tool_sha256']==sha(ROOT/'tools/build_veil_probe.py')==sha(base/'build_veil_probe.py'),'build tool changed')
    return r

def junit(path,count,package):
    suite=ET.parse(path).getroot();require(suite.tag=='testsuite','expected one complete JUnit testsuite')
    counts={k:int(suite.attrib[k]) for k in ('tests','failures','errors','skipped')}
    require(counts==dict(tests=count,failures=0,errors=0,skipped=0),'JUnit count/failure/skip')
    rows=suite.findall('testcase');require(len(rows)==count and len({r.attrib['name'] for r in rows})==count,'JUnit missing/duplicate method')
    require(all(r.attrib['classname']==package+'.'+CLASS and r.attrib['name'].startswith('runScenario') and not any(r.find(tag) is not None for tag in ('failure','error','skipped')) for r in rows),'JUnit wrong class/method/result')
    return counts

def native(base,engine,attempt):
    require(attempt not in ('','..','.') and Path(attempt).name==attempt,'invalid attempt')
    out=base/'runs'/engine/attempt;r=read(out/'receipt.json');b=read(out/'veil-bindings.json');ctx=read(out/'context.json');execution=read(out/'execution.json')
    expected=inputs();prep=read(base/'preparation.json');pins=read(ROOT/'data/reference-engines.json')
    require(r['exit_code']==execution['exit_code']==0 and r['sources_unchanged'] is True,'native execution/source failure')
    require(all(r[k]==v for k,v in ctx.items()),'native context changed')
    require(r['pin']==prep[engine] and r['pin']['revision']==pins[engine]['revision'],'native revision/archive mismatch')
    module,package=SPECS[engine]
    command=[str(HISTORY/'.tmp/toolchains/apache-maven-3.9.11/bin/mvn'),'-B','-ntp','-o','-Dmaven.repo.local='+str(base/'m2'),'-pl',module,'-am','-Dtest='+CLASS,'-Dsurefire.failIfNoSpecifiedTests=false','-Djava.awt.headless=true','-Dmagicai.scenarios='+str(out/'inputs'),'-Dmagicai.output='+str(out/'results'),'test']
    require(r['command']==command and r['cwd']==str(base/engine),'wrong native command/output/source')
    require(r['log_sha256']==sha(out/'maven.log') and r['junit_sha256']==sha(out/'junit.xml'),'native log/JUnit identity')
    require(r['junit']==junit(out/'junit.xml',len(expected),package),'JUnit receipt mismatch')
    require(r['inputs']==expected and set(r['results'])==set(expected),'native input/output set')
    exact_files(out/'inputs',expected);exact_files(out/'results',expected)
    require(b['shared_receipt_sha256']==sha(out/'receipt.json') and b['execution_sha256']==sha(out/'execution.json'),'native companion receipt changed')
    require(b['tooling_sha256']==tooling() and b['tooling_unchanged'] is True,'native tooling source changed')
    for name,value in b['tooling_sha256'].items():require(sha(out/'tooling'/name)==value,'retained native tooling changed')
    adapter=ROOT/'tools/veil-adapters'/engine/(CLASS+'.java')
    require(r['adapter_sha256']==sha(adapter)==sha(out/adapter.name),'adapter source changed')
    files=read(out/'sources.json');require(r['source_manifest_sha256']==sha(out/'sources.json') and check_snapshot(base/engine,files),'native source drift')
    installed=module+'/src/test/java/'+package.replace('.','/')+'/'+adapter.name
    require(files[installed]==sha(adapter),'installed adapter identity')
    archive=pristine_archive(base,engine,files,r['pin'])
    with tarfile.open(base/(engine+'.tar')) as t:archived={m.name for m in t if m.isfile() and 'target' not in Path(m.name).parts}
    require(set(files)==archived|{installed},'unexpected native source addition/removal')
    classes=compiled(base,engine);require(b['compiled_classes']==classes and b['loaded_classes_verified'] is True,'native compiled/loaded classes changed')
    projections={};loaded={k:v['sha256'] for k,v in classes.items()}
    for name,value in expected.items():
        require(sha(out/'inputs'/name)==value and r['results'][name]==sha(out/'results'/name),'native retained input/result changed')
        trace=read(out/'results'/name)
        require(set(trace)=={'projection','input_sha256','loaded_classes'} and trace['input_sha256']==value,'native trace schema/input')
        require(trace['loaded_classes']==loaded,'native trace did not load bound classes')
        projections[Path(name).stem]=trace['projection']
    return projections,dict(receipt_sha256=sha(out/'receipt.json'),binding_sha256=sha(out/'veil-bindings.json'),pristine=archive,compiled_classes=classes)

def snapshot_bindings(case,trace):
    rows=trace['projection']['checkpoints'];snapshots=trace['snapshots'];ids=trace['identities'];hashes=trace['snapshot_hashes']
    require(len(rows)==len(snapshots)==len(ids)==len(hashes)==len(case['operations'])+1,'Rust snapshot coverage')
    require(hashes==[digest(s) for s in snapshots],'Rust snapshot bytes/hash mismatch')
    keys={o['key'] for o in case['objects']}
    require(ids[0]=={o['key']:i+1 for i,o in enumerate(case['objects'])},'Rust initial identities')
    for row,snapshot,mapping in zip(rows,snapshots,ids):
        require(set(mapping)==keys and len(set(mapping.values()))==len(keys),'Rust missing/aliased identities')
        require(row['life']==snapshot['state']['life'] and row['mana']==snapshot['mana'],'projection/snapshot life/mana')
        require(row['library_sizes']==[len(v) for v in snapshot['turn']['libraries']],'projection/snapshot libraries')
        for o in row['objects']:
            raw=snapshot['state']['objects'][str(mapping[o['key']])]
            require(all(o[k]==raw[k] for k in ['card','owner','controller','zone','tapped']),'projection/object mismatch')
            if case['contract']==2:require(o['original_battlefield_identity']==(raw['zone']=='Battlefield' and mapping[o['key']]==ids[0][o['key']]),'projection/object identity mismatch')
        require([mapping[s['key']] for s in row['stack']]==[s['object'] for s in reversed(snapshot['stack'])],'projection/snapshot stack identities')
    # Raw histories must contain the actual caster's color after every cast and
    # must clear only at the requested cleanup/new-turn boundary.
    histories=[set(),set()]
    colors={o['key']:o['colors'] for o in case['objects']}
    for op,snapshot in zip(case['operations'],snapshots[1:]):
        if op['op']=='cast':histories[['One','Two'].index(op['actor'])].update(colors[op['key']])
        elif op['op']=='cleanup':histories=[set(),set()]
        require([set(v) for v in snapshot['cast_colors_this_turn']]==histories,'cast-time history/caster/reset mismatch')

def rust(out):
    r=read(out/'receipt.json');ctx=read(out/'context.json');expected=inputs();build=rust_build(out/'build')
    require(r['exit_code']==0 and r['source_unchanged'] is True,'Rust execution failed/interrupted/source changed')
    require(all(r[k]==v for k,v in ctx.items()),'Rust context drift')
    require(r['build_receipt_sha256']==sha(out/'build/receipt.json') and r['binary_sha256']==build['binary_sha256']==sha(out/'veil-tests'),'Rust executed binary differs from compiled binary')
    require(r['command']==[str(out/'veil-tests'),TEST,'--exact','--nocapture'] and r['cwd']==str(ROOT),'Rust exact-test command')
    require(r['log_sha256']==sha(out/'tests.log') and r['runner_sha256']==sha(ROOT/'tools/run_veil_rust.py')==sha(out/'run_veil_rust.py'),'Rust log/runner changed')
    log=(out/'tests.log').read_text();require(re.search(r'test '+TEST+r' \.\.\. ok\b',log) is not None and re.search(r'test result: ok\. 1 passed; 0 failed; 0 ignored;',log) is not None,'Rust probe absent/zero-test/ignored')
    require(r['source_sha256']==sources() and r['probe_sha256']==sha(PROBE),'Rust current source/probe mismatch')
    require(r['input_sha256']==expected and set(r['results'])==set(expected),'Rust input/output set')
    exact_files(out/'inputs',expected);exact_files(out/'results',expected)
    projections={};definitions=set()
    for name,value in expected.items():
        require(sha(out/'inputs'/name)==value and r['results'][name]==sha(out/'results'/name),'Rust retained input/output changed')
        trace=read(out/'results'/name);require(trace['compiled_sources']==sources() and trace['compiled_probe_sha256']==sha(PROBE),'Rust compiled source/probe mismatch')
        require(trace['input_sha256']==value and hex64(trace['definitions_sha256']),'Rust input/definitions identity')
        definitions.add(trace['definitions_sha256']);case=cases()[Path(name).stem];snapshot_bindings(case,trace)
        projections[Path(name).stem]=trace['projection']
    require(len(definitions)==1,'Rust definitions differ between cases')
    return projections,dict(receipt_sha256=sha(out/'receipt.json'),build_receipt_sha256=sha(out/'build/receipt.json'),binary_sha256=r['binary_sha256'],source_sha256=sources())

def verify(base,rust_root,forge_attempt,xmage_attempt,out):
    out.mkdir(parents=True,exist_ok=False)
    try:
        traces={};bindings={};traces['rust'],bindings['rust']=rust(rust_root)
        for engine,attempt in [('forge',forge_attempt),('xmage',xmage_attempt)]:traces[engine],bindings[engine]=native(base,engine,attempt)
        rows=[]
        for name,case in cases().items():
            comparison=compare_expected(case,{e:t[name] for e,t in traces.items()});comparison['execution_verified']=True
            rows.append(dict(name=name,**comparison))
        report=dict(status='executed authored printed-Veil traces, exact against input oracle and all engines',cases=rows,bindings=bindings,original_translation_credit=0,whole_card_qualified=False,limitations=['Authored full-card interactions, not original method translations.','Non-targeted fixture control/zone/cleanup operations are components, not companion spell casts or full native turns.','Psionic Blast is a predicate-only companion; self-damage resolution is not translated.','Host/GUI and exact original companion obligations require separate evidence.'])
        save(out/'comparison.json',report);return report
    except Exception as e:
        save(out/'failure.json',dict(error=type(e).__name__,message=str(e),accepted=False));raise
if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('base',type=Path);p.add_argument('rust',type=Path);p.add_argument('output',type=Path);p.add_argument('--forge-attempt',required=True);p.add_argument('--xmage-attempt',required=True);a=p.parse_args()
    print(json.dumps(verify(a.base.resolve(),a.rust.resolve(),a.forge_attempt,a.xmage_attempt,a.output.resolve())['cases'],indent=2))
