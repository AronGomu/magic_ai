"""Check exact Rust, Forge and XMage Massacre projections in both seats."""
import argparse
from hashlib import sha256
import json
from pathlib import Path

SEATS = ('One', 'Two')
ENGINES = ('rust', 'forge', 'xmage')


def compare(fixture, sources):
    windows = json.loads(fixture.read_bytes())
    names = {f"{window['name']}-{seat}.json" for window in windows for seat in SEATS}
    for path in sources.values():
        assert {file.name for file in path.glob('*.json')} == names, path
    cases = {}
    for window in windows:
        seat_one = None
        for seat in SEATS:
            name = f"{window['name']}-{seat}"
            raw = {engine: (sources[engine] / f'{name}.json').read_bytes() for engine in ENGINES}
            projections = {engine: json.loads(data) for engine, data in raw.items()}
            expected = {'initial', 'resolved'}
            if window['payment'] != 'blocked':
                expected.add('cast')
            if window.get('temporal'):
                expected.update(('before_resolution', 'later', 'cleanup'))
            rust = projections['rust']
            assert rust.keys() == expected, name
            for engine in ENGINES[1:]:
                other = projections[engine]
                assert rust == other, (name, engine, {
                    key: (rust.get(key), other.get(key))
                    for key in rust.keys() | other.keys() if rust.get(key) != other.get(key)
                })
            if seat_one is None:
                seat_one = projections
            else:
                assert seat_one == projections, f'{name}: mirrored results differ'
            cases[name] = {
                'checkpoints': sorted(expected),
                'projection_sha256': {engine: sha256(data).hexdigest() for engine, data in raw.items()},
            }
    return {
        'fixture_sha256': sha256(fixture.read_bytes()).hexdigest(),
        'exact_matches': {engine: len(cases) for engine in ENGINES[1:]},
        'cases': cases,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('fixture', *ENGINES, 'output'):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    result = compare(args.fixture, {engine: getattr(args, engine) for engine in ENGINES})
    with args.output.open('x') as stream:
        stream.write(json.dumps(result, indent=2, sort_keys=True) + '\n')
