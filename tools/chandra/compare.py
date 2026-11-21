"""Compare Chandra's paired-seat checkpoints across Rust, Forge and XMage."""
import argparse
import json
from pathlib import Path


def compare(fixture, directories):
    names = [f"{window['name']}-{seat}"
             for window in json.loads(fixture.read_bytes()) for seat in ('One', 'Two')]
    assert len(set(names)) == len(names), 'duplicate comparison window'
    for engine, directory in directories.items():
        found = {file.stem for file in directory.glob('*.json')}
        if found != set(names):
            raise ValueError(f'{engine}: missing {sorted(set(names) - found)}, unexpected {sorted(found - set(names))}')

    windows = {}
    for name in names:
        projections = {
            engine: json.loads((directory / f'{name}.json').read_bytes())
            for engine, directory in directories.items()
        }
        rust = projections['rust']
        assert isinstance(rust, dict) and rust, f'{name}: empty checkpoints'
        matches = {engine: projection == rust for engine, projection in projections.items() if engine != 'rust'}
        windows[name] = {
            'rust': rust,
            'matches_rust': matches,
            'mismatches': {engine: projections[engine] for engine, equal in matches.items() if not equal},
        }
    return {
        'scope': __doc__,
        'windows': windows,
        'agreement_count': sum(sum(window['matches_rust'].values()) for window in windows.values()),
        'comparison_count': len(names) * (len(directories) - 1),
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('fixture', 'rust', 'forge', 'xmage', 'output'):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    result = compare(args.fixture, {name: getattr(args, name) for name in ('rust', 'forge', 'xmage')})
    args.output.write_text(json.dumps(result, sort_keys=True, indent=2) + '\n')
    agree, count = result['agreement_count'], result['comparison_count']
    print(f'{agree} of {count} native comparisons agree across {len(result["windows"])} seat windows')
    raise SystemExit(agree != count)
