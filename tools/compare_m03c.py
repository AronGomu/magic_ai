"""Compare executed M03C original traces with ordinary replay public checkpoints.

No compilation or source-presence qualification. Caller must verify the replay
with mtg-replay and supply fresh source-bound native execution receipts.
"""
import argparse
import json
from pathlib import Path


def project_rust(record):
    views = record['checkpoints'][-1]['observations']
    projections = []
    for view in views:
        objects = view['state']['public_objects']
        battlefield = [o for o in objects if o['zone'] == 'Battlefield']
        battle = next(o for o in battlefield if o['card'] == 'Invasion of Belenon')
        knight = next(o for o in battlefield if o['card'] == 'Knight Token')
        stats = next(c for c in view['creatures'] if c['object'] == knight['id'])
        projections.append(dict(
            life=view['state']['life'], defense=battle['counters']['Defense'],
            controller=battle['controller'], protector=view['battles'][0]['protector'],
            knight=[knight['controller'], stats['power'], stats['toughness']],
            bears=sorted([o['controller'], o['tapped']] for o in battlefield if o['card'] == 'Grizzly Bears'),
            graves=[sorted(o['card'] for o in objects if o['zone'] == 'Graveyard' and o['owner'] == seat) for seat in ['One','Two']],
        ))
    if projections[0] != projections[1]:
        raise ValueError('public perspectives disagree')
    return projections[0]


def project_native(trace):
    if trace['original_assertions_passed'] is not True:
        raise ValueError('original assertions did not pass')
    row = trace['checkpoints'][-1]
    battle = next(o for o in row['battlefield'] if o['name'] == 'Invasion of Belenon')
    knight = next(o for o in row['battlefield'] if o['name'] == 'Knight Token')
    return dict(life=row['life'], defense=battle['defense'], controller=battle['controller'],
                protector=battle['protector'], knight=[knight['controller'], knight['power'], knight['toughness']],
                bears=sorted([o['controller'], o['tapped']] for o in row['battlefield'] if o['name'] == 'Grizzly Bears'),
                graves=row['graveyards'])


def compare(record, trace):
    method = record['case']['source']['method']
    if method not in ('testAttackBattle', 'testAttackBattleBlock') or trace['original_method'] != method:
        raise ValueError('wrong original method')
    expected = dict(life=[20,20],defense=5 if method.endswith('Block') else 3,
                    controller='One',protector='Two',knight=['One',2,2],
                    bears=[] if method.endswith('Block') else [['One',True]],
                    graves=[['Grizzly Bears'],['Grizzly Bears']] if method.endswith('Block') else [[],[]])
    rust, native = project_rust(record), project_native(trace)
    if rust != expected or native != expected:
        raise ValueError(f'combat mismatch: expected={expected}, rust={rust}, native={native}')
    return dict(method=method, projection=expected, qualified_cards=0)


if __name__ == '__main__':
    p=argparse.ArgumentParser();p.add_argument('rust',type=Path);p.add_argument('native',type=Path);p.add_argument('output',type=Path)
    a=p.parse_args()
    result=compare(json.loads(a.rust.read_text()),json.loads(a.native.read_text()))
    with a.output.open('x') as f: json.dump(result,f,indent=2)
