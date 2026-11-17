"""R02 controlled Mire/Falls evidence. No build is performed by this tool.

record uses an explicitly supplied frozen runner, never a historical target path.
Native runs use prepare_r02_native.py only after the build slot is granted.
"""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
from compare_damage_scenarios import ROOT, sha, normalize

ENGINES = ('xmage', 'forge')
CASES = ('mireFallsKeep', 'mireFallsMill')


def require(ok, message):
    if not ok:
        raise ValueError(message)


def read(path):
    return json.loads(path.read_text())


def save(path, value):
    with path.open('x') as stream:
        json.dump(value, stream, indent=2); stream.write('\n')


def inputs():
    paths = list((ROOT/'fixtures/r02').glob('*.json'))
    paths += list((ROOT/'tools/r02-adapters').rglob('*.java'))
    paths += list((ROOT/'data/r02/originals').rglob('*'))
    paths = [p for p in paths if p.is_file()]
    paths += [ROOT/'tools/r02.py', ROOT/'tools/prepare_r02_native.py', ROOT/'tools/run_r02_originals.py', ROOT/'tools/r02_provenance.py', ROOT/'data/reference-engines.json']
    return {str(p.relative_to(ROOT)): sha(p) for p in sorted(paths)}


def fixture_equal(actual, expected):
    # Rust serializes optional assertion fields as null; only these defaults
    # are omitted in authored input. Preserve every decision and setup byte value.
    actual = json.loads(json.dumps(actual))
    if actual.get('opening') is None and 'opening' not in expected:
        actual.pop('opening', None)
    for assertion in actual['assertions']:
        for key in ('step', 'creatures', 'hand_sizes', 'library_sizes'):
            if assertion.get(key) is None:
                assertion.pop(key, None)
    return actual == expected


def projection(record):
    require(record['case']['name'] in CASES, 'unknown case')
    require(len(record['checkpoints']) == 8, 'incomplete trajectory')
    def state(i):
        # No hidden-library reconstruction from expected totals.
        result = normalize(record, 'damage', i)
        result.pop('scenario', None)
        result['library_sizes'] = record['checkpoints'][i]['observations'][0]['state']['library_sizes']
        return result
    search = record['checkpoints'][3]['resolution_prompt']['SearchLand']
    surveil = record['checkpoints'][6]['resolution_prompt']['Surveil']
    selected = record['case']['decisions'][3]['action']['Resolve']['choice']['SearchLand']['card']
    chosen = record['case']['decisions'][6]['action']['Resolve']['choice']['Surveil']
    names = {c['id']: c['card'] for c in surveil['cards']}
    result = state(7)
    result.update(scenario=record['case']['name'], after_activation=state(1), after_entry=state(4),
                  search_request={'actor': search['actor'], 'cards': sorted(c['card'] for c in search['cards']),
                                  'selected': next(c['card'] for c in search['cards'] if c['id'] == selected)},
                  surveil_request={'actor': surveil['actor'], 'cards': [c['card'] for c in surveil['cards']],
                                   'graveyard': [names[i] for i in chosen['graveyard']], 'top': [names[i] for i in chosen['top']]})
    return result


def record(runner, output):
    output.mkdir(parents=True, exist_ok=False)
    shutil.copy2(runner, output/'mtg-runner')
    receipt = {'inputs': inputs(), 'runner_sha256': sha(output/'mtg-runner'), 'cases': {}}
    try:
        for name in CASES:
            fixture = ROOT/'fixtures/r02'/(name+'.json')
            target = output/(name+'.json')
            commands = [[str(output/'mtg-runner'), 'rules-scenario', str(fixture), str(target)],
                        [str(output/'mtg-runner'), 'rules-verify', str(target)]]
            for i, command in enumerate(commands):
                r = subprocess.run(command, capture_output=True, text=True)
                (output/(name+f'.{i}.log')).write_text(r.stdout+r.stderr)
                require(r.returncode == 0, 'execution/replay failed: '+name)
            value = read(target)
            require(fixture_equal(value['case'], read(fixture)), 'fixture mismatch')
            save(output/(name+'.projection.json'), projection(value))
            receipt['cases'][name] = {'record_sha256': sha(target), 'engine': value['engine_source_hash'],
                                      'content': value['content_hash'], 'commands': commands, 'replayed': True}
        receipt['status'] = 'frozen-runner-replayed; current-source build pending'
    except Exception as error:
        receipt['failure'] = str(error)
        raise
    finally:
        save(output/'receipt.json', receipt)


def validate(rust, native_bases):
    receipt = read(rust/'receipt.json')
    require(receipt['inputs'] == inputs(), 'stale Rust receipt')
    require(receipt['runner_sha256'] == sha(rust/'mtg-runner'), 'runner tampered')
    require(set(receipt['cases']) == set(CASES), 'missing Rust cases')
    projections = {}
    for name in CASES:
        path = rust/(name+'.json'); case = receipt['cases'][name]
        require(case['record_sha256'] == sha(path), 'record tampered')
        require(case['replayed'] is True, 'missing replay')
        value = read(path)
        require(fixture_equal(value['case'], read(ROOT/'fixtures/r02'/(name+'.json'))), 'wrong fixture')
        # Re-run verification; a boolean in a receipt is not replay evidence.
        r = subprocess.run([str(rust/'mtg-runner'), 'rules-verify', str(path)], capture_output=True, text=True)
        require(r.returncode == 0, 'replay rejected')
        projections[name] = projection(value)
    from prepare_r02_native import validate_native
    for engine in ENGINES:
        actual = validate_native(native_bases[engine], engine)
        require(actual == projections, engine+': intermediate/choice/final mismatch')
    return {'acceptance_complete': False, 'shared_comparison_passed': True,
            'reason': 'current-source Rust build and original-case dispositions still required', 'cases': list(CASES)}


if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__); sub = p.add_subparsers(dest='action', required=True)
    a = sub.add_parser('record'); a.add_argument('runner', type=Path); a.add_argument('output', type=Path)
    a = sub.add_parser('validate'); a.add_argument('rust', type=Path); a.add_argument('xmage', type=Path); a.add_argument('forge', type=Path)
    args = p.parse_args()
    if args.action == 'record': record(args.runner.resolve(), args.output.resolve())
    else: print(json.dumps(validate(args.rust.resolve(), {'xmage': args.xmage.resolve(), 'forge': args.forge.resolve()}), indent=2))
