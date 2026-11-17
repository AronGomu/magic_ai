"""Projection-only comparison preparation, never an execution/qualification receipt.
Use verify_veil_native.py for full executed provenance; this helper alone never qualifies.
"""
import argparse, json
from pathlib import Path
from verify_m01_native import differences
ROOT=Path(__file__).resolve().parents[1]

EXPECTED_CASES={'veilNoDraw','veilBlueCounter'} | {name+seat for name in ['veilHistoryAfterCounter','veilNoDrawFixedObjects','veilCounterAfterExpiry','veilBlackResponse','veilOwnBlackNoDraw'] for seat in ['', 'SeatTwo']}
def cases():
    result={p.stem:json.loads(p.read_text()) for p in (ROOT/'fixtures/veil-native/scenarios').glob('*.json')}
    if set(result)!=EXPECTED_CASES:raise ValueError('incomplete Veil scenario set')
    return result

def compare_expected(case, traces):
    if set(traces) != {'rust','forge','xmage'}:
        raise ValueError('all three executed engines required')
    frozen=cases().get(case['name'])
    if case != frozen: raise ValueError('unknown or modified input')
    for engine, trace in traces.items():
        if differences(case['expected'],trace): raise ValueError(engine+' differs from declared input oracle')
    # This helper compares projections only; it never establishes execution/provenance.
    return {'exact_projections':True,'execution_verified':False,'original_translation_credit':0,'whole_card_qualified':False}


if __name__ == '__main__':
    p=argparse.ArgumentParser()
    p.add_argument('rust', type=Path)
    p.add_argument('forge', type=Path)
    p.add_argument('xmage', type=Path)
    p.add_argument('output', type=Path)
    a=p.parse_args()
    a.output.mkdir(parents=True, exist_ok=False)
    rows=[]
    for name, case in cases().items():
        traces={engine:json.loads((getattr(a,engine)/(name+'.json')).read_text()) for engine in ['rust','forge','xmage']}
        rows.append(dict(name=name,**compare_expected(case,traces)))
    (a.output/'projection-comparison.json').write_text(json.dumps(rows,indent=2)+'\n')
