"""Compare nine simultaneous death scenarios with both pinned native engines."""
import argparse
import json
import re
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from simultaneous_deaths_projection import projection, check_diagnostics, normalize_native_projection


def differences(a,b,path='$'):
    if type(a) is not type(b): return [dict(path=path,rust=a,native=b)]
    if isinstance(a,dict):
        result=[]
        for k in sorted(set(a)|set(b)):
            if k not in a or k not in b: result.append(dict(path=path+'.'+k,rust=a.get(k),native=b.get(k)))
            else: result += differences(a[k],b[k],path+'.'+k)
        return result
    if isinstance(a,list):
        if len(a)!=len(b): return [dict(path=path+'.length',rust=len(a),native=len(b))]
        return [d for i,(x,y) in enumerate(zip(a,b)) for d in differences(x,y,f'{path}[{i}]')]
    return [] if a==b else [dict(path=path,rust=a,native=b)]


def verify_native(engine,attempt,inputs,root=ROOT):
    base=root/'artifacts/simultaneous-deaths-native'/engine/attempt
    receipt_path=base/'receipt.json';receipt=json.loads(receipt_path.read_text())
    assert receipt['engine']==engine and receipt['exit_code']==0
    assert receipt['revision']==json.loads((root/'data/reference-engines.json').read_text())[engine]['revision']
    assert receipt['inputs']==inputs and set(receipt['results'])==set(inputs)
    assert receipt['junit']==dict(tests=9,failures=0,errors=0,skipped=0)
    adapter=root/'tools/adapters'/engine/'MagicAiSimultaneousDeathsAdapterTest.java'
    assert receipt['adapter_sha256']==sha(adapter)==sha(base/adapter.name)
    assert receipt['log_sha256']==sha(base/'maven.log') and receipt['report_sha256']==sha(base/'junit.xml')
    suite=ET.parse(base/'junit.xml').getroot()
    assert {k:int(suite.attrib[k]) for k in receipt['junit']}==receipt['junit']
    assert len(suite.findall('testcase'))==9
    executed = [re.search(r'/([^/]+\.json)\]', c.attrib['name']).group(1) for c in suite.findall('testcase')]
    assert len(set(executed)) == 9 and set(executed) == set(inputs)
    assert all(not any(c.find(tag) is not None for tag in ('error','failure','skipped')) for c in suite.findall('testcase'))
    for name,digest in receipt['results'].items(): assert sha(base/'results'/name)==digest
    return base,receipt,sha(receipt_path)


def compare(xmage,forge,output):
    baseline_path=ROOT/'artifacts/simultaneous-deaths-views/verification.json';audit=json.loads(baseline_path.read_text())
    baseline={'engine_source_hash':audit['hashes']['engine'],'content_hash':audit['hashes']['turns']}
    inputs={p.name:sha(p) for p in sorted((ROOT/'fixtures/simultaneous-deaths').glob('*.json'))}
    assert len(inputs)==9
    natives={e:verify_native(e,a,inputs) for e,a in [('xmage',xmage),('forge',forge)]}
    out=ROOT/output;out.mkdir(parents=True,exist_ok=False)
    rows=[]
    for row in audit['scenarios']:
        path=ROOT/row['recording'];assert sha(path)==row['recording_sha256']
        record=json.loads(path.read_text());assert record['engine_source_hash']==baseline['engine_source_hash'] and record['content_hash']==baseline['content_hash']
        assert sha(ROOT/row['input'])==row['input_sha256']==inputs[row['scenario']+'.json']
        expected=projection(record);matches={};diffs={};diagnostics={};native_files={}
        for engine,(base,receipt,receipt_hash) in natives.items():
            native_path=base/'results'/(row['scenario']+'.json');native=json.loads(native_path.read_text())
            diagnostics[engine]=check_diagnostics(record,native['native_diagnostics'],engine)
            diffs[engine]=differences(expected,normalize_native_projection(native['projection']));matches[engine]=not diffs[engine]
            native_files[engine]={'path':str(native_path.relative_to(ROOT)),'sha256':sha(native_path)}
        projected=out/(row['scenario']+'.projection.json')
        with projected.open('x') as f:json.dump(expected,f,indent=2);f.write('\n')
        rows.append({'scenario':row['scenario'],'rust_recording':row['recording'],'rust_recording_sha256':row['recording_sha256'],
                     'projection':str(projected.relative_to(ROOT)),'projection_sha256':sha(projected),
                     'native':native_files,'matches':matches,'differences':diffs,'choices_verified':diagnostics})
        print(row['scenario'],matches)
        for engine,ds in diffs.items():
            if ds:print(engine, json.dumps(ds[:5]))
    report={'scope':__doc__.strip()+' Cast/activation/completed-resolution/final zones, life, mana, creatures, tokens, permanent owners, distinct top-first spell/trigger/activated stack labels, sacrifice choices, card naming, target sets and replacement callbacks. Native initial library order is independently checked. Native divided-target maximum is reduced to the number of available distinct candidates; raw native cap remains in the results. Direct Rust prompt queries supply legal candidates and limits. No whole-priority, physical-copy identity, departing replacement-source, opening-hand or native-AI qualification.',
            'local_baseline':str(baseline_path.relative_to(ROOT)),'local_baseline_sha256':sha(baseline_path),
            'engine_source_hash':baseline['engine_source_hash'],'content_hash':baseline['content_hash'],
            'sources':{str(p.relative_to(ROOT)):sha(p) for p in (Path(__file__).resolve(),ROOT/'tools/simultaneous_deaths_projection.py',ROOT/'tools/pashalik_projection.py',ROOT/'artifacts/simultaneous-deaths-local/prompt-queries.json',ROOT/'crates/mtg-runner/examples/simultaneous_deaths_prompts.rs')},
            'native_receipts':{e:{'path':str((v[0]/'receipt.json').relative_to(ROOT)),'sha256':v[2]} for e,v in natives.items()},
            'cases':rows,'exact_in_both':sum(all(r['matches'].values()) for r in rows),'full_goal_complete':False,'whole_card_or_deck_certified':False}
    with (out/'comparison.json').open('x') as f:json.dump(report,f,indent=2);f.write('\n')
    print('Exact in both:',report['exact_in_both'])

if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('--xmage',required=True);p.add_argument('--forge',required=True);p.add_argument('--output',required=True)
    a=p.parse_args();compare(a.xmage,a.forge,a.output)
