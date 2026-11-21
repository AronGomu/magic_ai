"""Compare paired Bilbo checkpoints and retain the pinned XMage Adventure divergence."""
import argparse
import json
from pathlib import Path


def compare(fixture, directories):
    seats = ('One', 'Two')
    cases = {f"{row['name']}-{seat}": row for row in json.loads(fixture.read_bytes()) for seat in seats}
    for engine, directory in directories.items():
        found = {file.stem for file in directory.glob('*.json')}
        if found != set(cases):
            raise ValueError(f'{engine}: missing {sorted(set(cases) - found)}, unexpected {sorted(found - set(cases))}')

    agreements = {engine: 0 for engine in directories if engine != 'rust'}
    differences = {}
    windows = {}
    for name, case in cases.items():
        traces = {engine: json.loads((directory / f'{name}.json').read_bytes())
                  for engine, directory in directories.items()}
        windows[name] = traces
        rust = traces['rust']
        for engine, trace in traces.items():
            if engine == 'rust':
                continue
            if trace == rust:
                agreements[engine] += 1
                continue
            # The pin filters the card's graveyard types before selecting an
            # ability to cast. A creature Adventure remains in the graveyard.
            prefiltered = (
                engine == 'xmage'
                and case['card'] == 'Brazen Borrower'
                and trace == {'declared': rust['declared'], 'final': dict(rust['declared'], stack=0)}
                and rust['final']['card_zone'] == 'Exile'
            )
            differences.setdefault(name, {})[engine] = (
                'pinned_xmage_prefilters_the_creature_face' if prefiltered else 'unexpected'
            )
    return {
        'scope': __doc__, 'agreements': agreements, 'comparisons_per_engine': len(cases),
        'differences': differences, 'windows': windows, 'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('fixture', 'rust', 'forge', 'xmage', 'output'):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    result = compare(args.fixture, {name: getattr(args, name) for name in ('rust', 'forge', 'xmage')})
    with args.output.open('x') as stream:
        stream.write(json.dumps(result, sort_keys=True, indent=2) + '\n')
    print(f"Exact matches by engine out of {result['comparisons_per_engine']}: {result['agreements']}")
    print(f"Retained differences: {len(result['differences'])}")
    raise SystemExit(any(disposition == 'unexpected'
                         for row in result['differences'].values() for disposition in row.values()))
