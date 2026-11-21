"""Compare Rust, Forge, and XMage at the same Delver upkeep checkpoints."""
import argparse
import hashlib
import json
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('fixture', 'rust', 'forge', 'xmage', 'output'):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    fixture = args.fixture.read_bytes()
    names = [f"{row['name']}-{seat}" for row in json.loads(fixture) for seat in ('One', 'Two')]
    if len(set(names)) != len(names):
        parser.exit(1, 'Duplicate scenario names\n')
    engines = {engine: getattr(args, engine) for engine in ('rust', 'forge', 'xmage')}
    for engine, path in engines.items():
        actual = {file.stem for file in path.glob('*.json')}
        if actual != set(names):
            parser.exit(1, f'{engine} projection membership differs: {sorted(actual ^ set(names))}\n')

    windows, differences = {}, []
    for name in names:
        files = {engine: (path / f'{name}.json').read_bytes() for engine, path in engines.items()}
        parsed = {engine: json.loads(payload) for engine, payload in files.items()}
        rust = parsed.pop('rust')
        differing = {engine: projection for engine, projection in parsed.items() if projection != rust}
        differences.extend(f'{name}/{engine}' for engine in differing)
        windows[name] = {
            'rust': rust,
            'matches_rust': {engine: engine not in differing for engine in parsed},
            'differences': differing,
            'inputs_sha256': {engine: hashlib.sha256(payload).hexdigest() for engine, payload in files.items()},
        }
    report = {
        'fixture_sha256': hashlib.sha256(fixture).hexdigest(),
        'windows': windows,
        'agreement_count': 2 * len(names) - len(differences),
        'unresolved': differences,
        'qualification_granted': False,
    }
    args.output.write_text(json.dumps(report, indent=2, sort_keys=True) + '\n')
    print(f"{report['agreement_count']} of {2 * len(names)} native comparisons matched Rust")
    if differences:
        parser.exit(1, f'Differences: {", ".join(differences)}\n')


if __name__ == '__main__':
    main()
