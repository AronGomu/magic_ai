"""Compare the same Rough // Tumble checkpoints in each seat, without qualifying the card."""
import argparse
import json
from pathlib import Path


def load(path):
    return json.loads(path.read_bytes())


def compare(fixture, directories):
    names = [
        f"{window['name']}-{seat}"
        for window in load(fixture)
        for seat in ('One', 'Two')
    ]
    if len(names) != len(set(names)):
        raise ValueError('duplicate Rough // Tumble window')
    for engine, path in directories.items():
        found = {file.stem for file in path.glob('*.json')}
        if found != set(names):
            raise ValueError(
                f'{engine}: missing {sorted(set(names) - found)}, unexpected {sorted(found - set(names))}'
            )

    rows = {}
    for name in names:
        projections = {
            engine: load(directory / f'{name}.json') for engine, directory in directories.items()
        }
        rust = projections['rust']
        if not isinstance(rust, dict) or not rust:
            raise ValueError(f'{name}: no checkpoints')
        rows[name] = {
            'projections': projections,
            'matches_rust': {
                engine: projection == rust
                for engine, projection in projections.items() if engine != 'rust'
            },
        }
    return {
        'scope': 'Authored paired-seat checkpoints',
        'qualification_granted': False,
        'windows': rows,
        'agreement_count': sum(sum(row['matches_rust'].values()) for row in rows.values()),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('fixture', 'rust', 'forge', 'xmage', 'output'):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    result = compare(args.fixture, {name: getattr(args, name) for name in ('rust', 'forge', 'xmage')})
    args.output.write_text(json.dumps(result, sort_keys=True, indent=2) + '\n')
    if not all(all(window['matches_rust'].values()) for window in result['windows'].values()):
        parser.exit(1, 'One or more native comparisons differed; see the comparison report.\n')
    print(f"{result['agreement_count']} native comparisons agree across {len(result['windows'])} seat windows")


if __name__ == '__main__':
    main()
