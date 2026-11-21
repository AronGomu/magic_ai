"""Diff the paired Rust, Forge and XMage Ethereal Forager observations."""
import argparse
import json
from pathlib import Path


def compare(fixture, directories):
    names = {f"{row['name']}-{seat}" for row in json.loads(fixture.read_bytes())
             for seat in ('One', 'Two')}
    for engine, directory in directories.items():
        found = {file.stem for file in directory.glob('*.json')}
        if found != names:
            raise ValueError(f'{engine}: missing {sorted(names - found)}, unexpected {sorted(found - names)}')

    agreements = {engine: 0 for engine in directories if engine != 'rust'}
    differences = {}
    windows = {}
    for name in sorted(names):
        traces = {engine: json.loads((directory / f'{name}.json').read_bytes())
                  for engine, directory in directories.items()}
        windows[name] = traces
        rust = traces['rust']
        for engine in agreements:
            observed = traces[engine]
            fields = {key: {'rust': rust.get(key), engine: observed.get(key)}
                      for key in sorted(rust.keys() | observed.keys())
                      if key not in rust or key not in observed or rust[key] != observed[key]}
            if fields:
                differences.setdefault(name, {})[engine] = fields
            else:
                agreements[engine] += 1
    return {
        'scope': __doc__, 'agreements': agreements, 'comparisons_per_engine': len(names),
        'differences': differences, 'windows': windows, 'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('fixture', 'rust', 'forge', 'xmage', 'output'):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    result = compare(args.fixture, {name: getattr(args, name) for name in ('rust', 'forge', 'xmage')})
    with args.output.open('x') as stream:
        stream.write(json.dumps(result, indent=2, sort_keys=True) + '\n')
    print(f"Exact matches out of {result['comparisons_per_engine']}: {result['agreements']}")
    print(f"Windows with retained differences: {len(result['differences'])}")
    raise SystemExit(bool(result['differences']))
