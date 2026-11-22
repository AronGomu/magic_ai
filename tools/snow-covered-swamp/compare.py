"""Compare both seats across Rust and the pinned Snow-Covered Swamp adapters."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
from xml.etree import ElementTree

NATIVE = ('forge', 'xmage')
SEATS = ('One', 'Two')
LAND_WINDOWS = ('play', 'bloodstained-mire', 'polluted-delta', 'marsh-flats',
                'verdant-catacombs', 'scalding-tarn')


def compare(fixture, run):
    spell_windows = json.loads(fixture.read_bytes())
    windows = [*LAND_WINDOWS, *(row['name'] for cases in spell_windows.values() for row in cases)]
    names = {f'{window}-{seat}.json' for window in windows for seat in SEATS}
    assert len(names) == 2 * len(windows)
    rust = run / 'rust'
    prefix = 'projection-swamp-'
    assert {p.name.removeprefix(prefix) for p in rust.glob(prefix + '*.json')} == names
    matches = dict.fromkeys(NATIVE, 0)
    originals = {}
    for engine in NATIVE:
        directory = run / engine
        assert (directory / 'exit').read_text().strip() == '0', engine
        assert {p.name for p in (directory / 'projection').glob('*.json')} == names, engine
        cases = [case for report in (directory / 'reports').glob('TEST-*.xml')
                 for case in ElementTree.parse(report).iter('testcase')]
        assert all(case.find(tag) is None for case in cases for tag in ('failure', 'error', 'skipped'))
        assert sum(case.get('classname').split('.')[-1].startswith('MagicAi') for case in cases) == len(names)
        originals[engine] = sorted(f"{case.get('classname')}.{case.get('name')}" for case in cases
                                   if not case.get('classname').split('.')[-1].startswith('MagicAi'))
    assert len(originals['forge']) == 1 and len(originals['xmage']) == 7

    projections = {}
    differences = {}
    for filename in sorted(names):
        files = {'rust': rust / (prefix + filename),
                 **{engine: run / engine / 'projection' / filename for engine in NATIVE}}
        raw = {engine: path.read_bytes() for engine, path in files.items()}
        parsed = {engine: json.loads(data) for engine, data in raw.items()}
        observed = parsed['rust']
        projections[filename.removesuffix('.json')] = {
            'rust': observed,
            'projection_sha256': {engine: sha256(data).hexdigest() for engine, data in raw.items()},
        }
        for engine in NATIVE:
            if parsed[engine] == observed:
                matches[engine] += 1
            else:
                differences.setdefault(filename, {})[engine] = parsed[engine]
    for window in windows:
        assert projections[window + '-One']['rust'] == projections[window + '-Two']['rust'], window
    return {
        'fixture_sha256': sha256(fixture.read_bytes()).hexdigest(),
        'comparisons_per_engine': len(names),
        'exact_matches': matches,
        'differences': differences,
        'originals_executed': originals,
        'windows': projections,
        'qualification_granted': False,
    }


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('fixture', 'run', 'output'):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    result = compare(args.fixture, args.run)
    with args.output.open('x') as stream:
        stream.write(json.dumps(result, indent=2, sort_keys=True) + '\n')
    print(f"Exact matches out of {result['comparisons_per_engine']}: {result['exact_matches']}")
    raise SystemExit(bool(result['differences']))
