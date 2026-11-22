"""Compare both-seat Blood Moon projections and enforce the exact pinned R01 differences."""
import argparse
from hashlib import sha256
import json
from pathlib import Path


def differences(rust, native, prefix=''):
    if isinstance(rust, dict) and isinstance(native, dict):
        assert rust.keys() == native.keys(), prefix
        return {
            key: value for field in rust
            for key, value in differences(rust[field], native[field], prefix + field + '.').items()
        }
    return {} if rust == native else {prefix.rstrip('.'): {'rust': rust, 'native': native}}


def expected_xmage(window):
    expected = {}
    if window['name'] == 'sanctuary-three-islands':
        return expected
    if 'entry_life' in window:
        expected['entry.life_payment'] = {'rust': None, 'native': window['entry_life']}
    expected['entry.tapped'] = {'rust': False, 'native': True}
    expected['entry.mana_choices'] = {'rust': ['Red'], 'native': []}
    return expected


def compare(fixture, sources):
    windows = json.loads(fixture.read_bytes())
    names = {f"{window['name']}-{seat}.json" for window in windows for seat in ('One', 'Two')}
    for path in sources.values():
        assert {file.name for file in path.glob('*.json')} == names, path
    results = {}
    matches = {engine: 0 for engine in ('forge', 'xmage')}
    for window in windows:
        for seat in ('One', 'Two'):
            name = f"{window['name']}-{seat}"
            raw = {engine: (directory / f'{name}.json').read_bytes()
                   for engine, directory in sources.items()}
            rust, forge, xmage = (json.loads(raw[engine]) for engine in ('rust', 'forge', 'xmage'))
            assert set(rust) == {'cast', 'entry', 'next_entry', 'resolved', 'restored'}, name
            delta = {'forge': differences(rust, forge), 'xmage': differences(rust, xmage)}
            assert delta['forge'] == {}, (name, delta['forge'])
            assert delta['xmage'] == expected_xmage(window), (name, delta['xmage'])
            for engine in matches:
                matches[engine] += not delta[engine]
            results[name] = {
                'differences': delta,
                'projection_sha256': {engine: sha256(data).hexdigest() for engine, data in raw.items()},
            }
            if seat == 'One':
                seat_one = [rust, forge, xmage]
            else:
                assert seat_one == [rust, forge, xmage], f'{name}: mirrored results differ'
    return {
        'windows': len(results), 'exact_matches': matches,
        'fixture_sha256': sha256(fixture.read_bytes()).hexdigest(), 'cases': results,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('fixture', 'rust', 'forge', 'xmage', 'output'):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    result = compare(args.fixture, {name: getattr(args, name) for name in ('rust', 'forge', 'xmage')})
    with args.output.open('x') as stream:
        stream.write(json.dumps(result, indent=2, sort_keys=True) + '\n')
