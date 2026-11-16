"""Compare five Supplier control-exchange scenarios with both pinned native engines."""
import argparse
import json
import re
import xml.etree.ElementTree as ET
from pathlib import Path
from compare_damage_scenarios import ROOT, sha
from supplier_control_projection import projection, check_diagnostics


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


def verify_native(engine,attempt,inputs,root=ROOT,family="supplier-control"):
    assert family in ("supplier-control", "supplier-control-overlap")
    count = 4 if family == "supplier-control" else 1
    name = "MagicAiSupplierControlAdapterTest" if family == "supplier-control" else "MagicAiSupplierControlOverlapAdapterTest"
    base=root/('artifacts/'+family+'-native')/engine/attempt
    receipt_path=base/'receipt.json';receipt=json.loads(receipt_path.read_text())
    assert receipt['engine']==engine and receipt['exit_code']==0
    assert receipt['revision']==json.loads((root/'data/reference-engines.json').read_text())[engine]['revision']
    assert receipt['inputs']==inputs and set(receipt['results'])==set(inputs)
    assert receipt['junit']==dict(tests=count,failures=0,errors=0,skipped=0)
    adapter=root/'tools/adapters'/engine/(name+'.java')
    assert receipt['adapter_sha256']==sha(adapter)==sha(base/adapter.name)
    assert receipt['log_sha256']==sha(base/'maven.log') and receipt['report_sha256']==sha(base/'junit.xml')
    suite=ET.parse(base/'junit.xml').getroot()
    assert {k:int(suite.attrib[k]) for k in receipt['junit']}==receipt['junit']
    assert len(suite.findall('testcase'))==count
    executed = [re.search(r'/([^/]+\.json)\]', c.attrib['name']).group(1) for c in suite.findall('testcase')]
    assert len(set(executed)) == count and set(executed) == set(inputs)
    assert all(not any(c.find(tag) is not None for tag in ('error','failure','skipped')) for c in suite.findall('testcase'))
    for name,digest in receipt['results'].items(): assert sha(base/'results'/name)==digest
    return base,receipt,sha(receipt_path)


def compare(xmage, forge, output):
    families = ('supplier-control', 'supplier-control-overlap')
    audits = {family: json.loads((ROOT / f'artifacts/{family}-views/verification.json').read_text()) for family in families}
    first = audits['supplier-control']
    baseline = {'engine_source_hash': first['hashes']['engine'], 'content_hash': first['hashes']['turns']}
    inputs = {family: {p.name: sha(p) for p in sorted((ROOT / 'fixtures' / family).glob('*.json'))} for family in families}
    assert [len(inputs[f]) for f in families] == [4, 1]
    natives = {family: {engine: verify_native(engine, attempt, inputs[family], family=family)
                       for engine, attempt in [('xmage', xmage), ('forge', forge)]} for family in families}
    out = ROOT / output
    out.mkdir(parents=True, exist_ok=False)
    rows = []
    for family in families:
        audit = audits[family]
        assert audit['hashes']['engine'] == baseline['engine_source_hash'] and audit['hashes']['turns'] == baseline['content_hash']
        for row in audit['scenarios']:
            path = ROOT / row['recording']
            assert sha(path) == row['recording_sha256']
            record = json.loads(path.read_text())
            assert record['engine_source_hash'] == baseline['engine_source_hash'] and record['content_hash'] == baseline['content_hash']
            assert sha(ROOT / row['input']) == row['input_sha256'] == inputs[family][row['scenario'] + '.json']
            expected = projection(record)
            matches, state_matches, diffs, diagnostics, native_files = {}, {}, {}, {}, {}
            for engine, (base, receipt, receipt_hash) in natives[family].items():
                native_path = base / 'results' / (row['scenario'] + '.json')
                native = json.loads(native_path.read_text())
                diagnostics[engine] = check_diagnostics(record, native['native_diagnostics'], engine)
                state_diff = differences(expected, native['projection'])
                state_matches[engine] = not state_diff
                diffs[engine] = state_diff + diagnostics[engine]['differences']
                matches[engine] = not diffs[engine]
                native_files[engine] = {'path': str(native_path.relative_to(ROOT)), 'sha256': sha(native_path)}
            projected = out / (row['scenario'] + '.projection.json')
            with projected.open('x') as f:
                json.dump(expected, f, indent=2); f.write('\n')
            rows.append({'scenario': row['scenario'], 'family': family, 'rust_recording': row['recording'],
                         'rust_recording_sha256': row['recording_sha256'], 'projection': str(projected.relative_to(ROOT)),
                         'projection_sha256': sha(projected), 'native': native_files,
                         'projection_matches': state_matches, 'matches': matches, 'differences': diffs,
                         'native_diagnostics': diagnostics})
            print(row['scenario'], matches, diffs)
    report = {
        'scope': __doc__.strip() + ' Selected cast/completed-resolution/final states, trigger targets and replacement callbacks. Callback actor discrepancies are retained even when both available effects lead to exile. No full priority or whole-card/deck qualification.',
        **baseline,
        'local_baselines': {family: {'path': f'artifacts/{family}-views/verification.json', 'sha256': sha(ROOT / f'artifacts/{family}-views/verification.json')} for family in families},
        'sources': {str(p.relative_to(ROOT)): sha(p) for p in (Path(__file__).resolve(), ROOT / 'tools/supplier_control_projection.py')},
        'native_receipts': {family: {engine: {'path': str((v[0] / 'receipt.json').relative_to(ROOT)), 'sha256': v[2]} for engine, v in group.items()} for family, group in natives.items()},
        'cases': rows, 'exact_in_both': sum(all(r['matches'].values()) for r in rows),
        'projection_exact_in_both': sum(all(r['projection_matches'].values()) for r in rows),
        'full_goal_complete': False, 'whole_card_or_deck_certified': False,
    }
    with (out / 'comparison.json').open('x') as f:
        json.dump(report, f, indent=2); f.write('\n')
    print('Exact including callbacks:', report['exact_in_both'], 'State/target projections:', report['projection_exact_in_both'])


if __name__ == '__main__':
    p = argparse.ArgumentParser()
    p.add_argument('--xmage', required=True); p.add_argument('--forge', required=True); p.add_argument('--output', required=True)
    a = p.parse_args(); compare(a.xmage, a.forge, a.output)
