"""Compare paired Rust, Forge and XMage Karn checkpoints and pin the inputs."""
import argparse
from hashlib import sha256
import json
from pathlib import Path

SEATS = ('One', 'Two')
ENGINES = ('rust', 'forge', 'xmage')


def differences(rust, native, prefix=''):
    if isinstance(rust, dict) and isinstance(native, dict) and rust.keys() == native.keys():
        return {
            key: value
            for field in rust
            for key, value in differences(rust[field], native[field], prefix + field + '.').items()
        }
    return {} if rust == native else {prefix.rstrip('.'): {'rust': rust, 'native': native}}


def compare(fixture, sources):
    windows = json.loads(fixture.read_bytes())
    names = {f"{window['name']}-{seat}.json" for window in windows for seat in SEATS}
    for path in sources.values():
        assert {file.name for file in path.glob('*.json')} == names, path
    cases = {}
    for window in windows:
        for seat in SEATS:
            name = f"{window['name']}-{seat}"
            raw = {engine: (sources[engine] / f'{name}.json').read_bytes() for engine in ENGINES}
            projections = {engine: json.loads(data) for engine, data in raw.items()}
            checkpoints = {'cast', 'resolved', 'under', 'return', 'restored'}
            if window.get('removal'):
                checkpoints.add('death')
            assert set(projections['rust']) == checkpoints, name
            delta = {engine: differences(projections['rust'], projections[engine]) for engine in ENGINES[1:]}
            for engine, mismatch in delta.items():
                assert not mismatch, (name, engine, mismatch)
            if seat == 'One':
                seat_one = projections
            else:
                assert seat_one == projections, f'{name}: mirrored results differ'
            cases[name] = {
                'differences': delta,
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
