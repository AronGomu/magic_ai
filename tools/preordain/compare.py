"""Compare the paired Preordain Session windows to the pinned native projections."""
import argparse
import json
from pathlib import Path


def load(path):
    return json.loads(path.read_bytes())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('fixture', 'rust', 'forge', 'xmage', 'output'):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    names = [f"{row['name']}-{seat}" for row in load(args.fixture) for seat in ('One', 'Two')]
    expected = set(names)
    if len(expected) != len(names):
        parser.exit(1, 'Duplicate fixture name\n')
    directories = {engine: getattr(args, engine) for engine in ('rust', 'forge', 'xmage')}
    for engine, path in directories.items():
        actual = {f.stem for f in path.glob('*.json')}
        if actual != expected:
            parser.exit(1, f'{engine} missing {sorted(expected - actual)}, unexpected {sorted(actual - expected)}\n')

    windows = {}
    agreement_count = 0
    for name in names:
        projections = {engine: load(path / f'{name}.json') for engine, path in directories.items()}
        rust = projections.pop('rust')
        differences = {engine: native for engine, native in projections.items() if native != rust}
        agreement_count += len(projections) - len(differences)
        windows[name] = {
            'rust': rust,
            'matches_rust': {engine: engine not in differences for engine in projections},
            'differences': differences,
        }
    result = {'windows': windows, 'agreement_count': agreement_count, 'qualification_granted': False}
    args.output.write_text(json.dumps(result, indent=2, sort_keys=True) + '\n')
    print(f'{agreement_count} matching comparisons across {len(names)} paired-seat windows')
    if agreement_count != len(names) * 2:
        parser.exit(1, 'Native projections differ. See the comparison report.\n')


if __name__ == '__main__':
    main()
