"""Compare complete paired shock land windows and retain exact native rule divergences."""
import argparse
import copy
import json
from pathlib import Path


def compare(fixture, directories):
    source = json.loads(fixture.read_bytes())
    rows = source['windows']
    cases = {f"{row['name']}-{seat}": row for row in rows for seat in ('One', 'Two')}
    assert len(cases) == 2 * len(rows)
    for engine, directory in directories.items():
        names = {file.stem for file in directory.glob('*.json')}
        if names != set(cases):
            raise ValueError(f'{engine}: missing {sorted(set(cases) - names)}, unexpected {sorted(names - set(cases))}')

    matches = {engine: 0 for engine in directories if engine != 'rust'}
    differences = {}
    windows = {}
    for name, case in cases.items():
        traces = {engine: json.loads((path / f'{name}.json').read_bytes())
                  for engine, path in directories.items()}
        windows[name] = traces
        rust = traces['rust']
        for engine in matches:
            if traces[engine] == rust:
                matches[engine] += 1
                continue
            disposition = 'unexpected'
            if engine == 'xmage' and case.get('blood_moon'):
                old_entry_rule = copy.deepcopy(rust)
                old_entry_rule['choice'] = {'amount': 2, 'life_before': case['life']}
                old_entry_rule['entered'].update(tapped=True, mana_choices=[])
                old_entry_rule['mana_made'] = None
                if traces[engine] == old_entry_rule:
                    disposition = 'pinned_xmage_applies_the_printed_entry_replacement_under_blood_moon'
            differences.setdefault(name, {})[engine] = disposition
    return {
        'scope': f"Compare complete paired {source.get('land', 'Steam Vents')} windows and retain exact native rule divergences.",
        'agreements': matches,
        'comparisons_per_engine': len(cases),
        'differences': differences,
        'windows': windows,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ('fixture', 'rust', 'forge', 'xmage', 'output'):
        parser.add_argument(key, type=Path)
    args = parser.parse_args()
    result = compare(args.fixture, {key: getattr(args, key) for key in ('rust', 'forge', 'xmage')})
    with args.output.open('x') as stream:
        stream.write(json.dumps(result, indent=2, sort_keys=True) + '\n')
    print(f"Exact matches out of {result['comparisons_per_engine']}: {result['agreements']}")
    print(f"Windows with retained differences: {len(result['differences'])}")
    raise SystemExit(any(disposition == 'unexpected'
                         for row in result['differences'].values() for disposition in row.values()))
