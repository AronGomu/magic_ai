"""Compare the paired Preordain Session windows to the pinned native projections."""
import argparse
import json
from pathlib import Path


def load(path):
    return json.loads(path.read_bytes())


def confirmed_terminal_cleanup(rust, xmage, checkpoint):
    if rust['scry'] is not None or not rust['final']['opponent_won']:
        return False
    graveyards = rust['final']['graveyards']
    expected_checkpoint = {
        'empty_draw': True,
        'graveyard_before_loss': graveyards[0],
        'stack_size_before_loss': rust['final']['stack_size'],
        'caster_left': True,
    }
    expected_after = {**rust, 'final': {**rust['final'], 'graveyards': [[], graveyards[1]]}}
    return checkpoint == expected_checkpoint and xmage == expected_after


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
    terminal_cleanup_count = 0
    unresolved = []
    for name in names:
        projections = {engine: load(path / f'{name}.json') for engine, path in directories.items()}
        rust = projections.pop('rust')
        checkpoint = projections['xmage'].pop('terminal_cleanup', None)
        differences = {engine: native for engine, native in projections.items() if native != rust}
        cleanup = 'xmage' in differences and confirmed_terminal_cleanup(rust, projections['xmage'], checkpoint)
        agreement_count += len(projections) - len(differences)
        terminal_cleanup_count += cleanup
        unresolved.extend(f'{name}/{engine}' for engine in differences if not (engine == 'xmage' and cleanup))
        windows[name] = {
            'rust': rust,
            'matches_rust': {engine: engine not in differences for engine in projections},
            'differences': differences,
        }
        if checkpoint is not None:
            windows[name]['xmage_terminal_cleanup'] = {'confirmed': cleanup, 'checkpoint': checkpoint}
            if not cleanup:
                unresolved.append(f'{name}/xmage terminal checkpoint')
    result = {
        'windows': windows, 'agreement_count': agreement_count,
        'confirmed_terminal_cleanups': terminal_cleanup_count, 'unresolved': unresolved,
        'qualification_granted': False,
    }
    args.output.write_text(json.dumps(result, indent=2, sort_keys=True) + '\n')
    print(f'{agreement_count} exact matches and {terminal_cleanup_count} confirmed XMage cleanup differences')
    if unresolved:
        parser.exit(1, 'Native projections differ. See the comparison report.\n')


if __name__ == '__main__':
    main()
