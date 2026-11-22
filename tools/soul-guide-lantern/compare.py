"""Compare Soul-Guide Lantern across its cast, entry trigger and sacrifice abilities."""
import argparse
from hashlib import sha256
import json
from pathlib import Path


def compare(fixture, directories):
    names = {f"{row['name']}-{seat}" for row in json.loads(fixture.read_bytes())
             for seat in ('One', 'Two')}
    for engine, directory in directories.items():
        present = {file.stem for file in directory.glob('*.json')}
        if present != names:
            raise ValueError(f'{engine}: missing {sorted(names - present)}, unexpected {sorted(present - names)}')
    agreements = {'forge': 0, 'xmage': 0}
    windows = {}
    for name in sorted(names):
        data = {engine: (directory / f'{name}.json').read_bytes() for engine, directory in directories.items()}
        traces = {engine: json.loads(raw) for engine, raw in data.items()}
        rust = traces['rust']
        if rust.keys() != {'cast', 'entry', 'entry_final', 'activation', 'before_resolution', 'final'}:
            raise ValueError(f'{name}: missing or unexpected Rust checkpoints')
        differences = {}
        for engine in agreements:
            observed = traces[engine]
            stages = {key: {'rust': rust.get(key), engine: observed.get(key)}
                      for key in sorted(rust.keys() | observed.keys())
                      if key not in rust or key not in observed or rust[key] != observed[key]}
            if stages:
                differences[engine] = stages
            else:
                agreements[engine] += 1
        windows[name] = {
            'trace_sha256': {engine: sha256(raw).hexdigest() for engine, raw in data.items()},
            'differences': differences,
        }
    mirrored = {engine: all(json.loads((directory / f"{row['name']}-One.json").read_bytes())
                            == json.loads((directory / f"{row['name']}-Two.json").read_bytes())
                            for row in json.loads(fixture.read_bytes()))
                for engine, directory in directories.items()}
    return {'scope': __doc__, 'seat_parity': mirrored, 'agreements': agreements, 'comparisons_per_engine': len(names),
            'windows': windows, 'qualification_granted': False}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('fixture', 'rust', 'forge', 'xmage', 'output'):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    result = compare(args.fixture, {engine: getattr(args, engine) for engine in ('rust', 'forge', 'xmage')})
    with args.output.open('x') as stream:
        stream.write(json.dumps(result, indent=2, sort_keys=True) + '\n')
    print(f"Exact matches out of {result['comparisons_per_engine']}: {result['agreements']}")
    raise SystemExit(not all(result['seat_parity'].values())
                     or any(row['differences'] for row in result['windows'].values()))
