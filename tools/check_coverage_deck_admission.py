"""Compare fail-closed diagnostic admission before/after reconciliation; no play catalog shipped."""
import json
import subprocess
from compare_damage_scenarios import ROOT, sha
from verify_coverage_reconcile import read


def catalog(matrix):
    # Diagnostic projection only: a bounded review never becomes Validated.
    assert all(r['implementation'] in ('unsupported', 'controlled slice only')
               and r['historical_legality'] == 'unverified' for r in matrix['cards'])
    return {'cards': {name: {'oracle_id': r['oracle_id'], 'legacy_legal': None,
                            'copy_limit': None, 'implementation': ('implemented' if r['implementation'] == 'controlled slice only' else 'unsupported')}
                      for r in matrix['cards'] for name in r['published_names']}}


def check(output):
    output.mkdir(exist_ok=False)
    before = read('artifacts/checkpoint-archives/before-coverage-reconcile/manifest.json')
    matrices = [read(before['data/card-matrix.json']['path']), read('data/card-matrix.json')]
    catalogs = [catalog(m) for m in matrices]
    assert catalogs[0] == catalogs[1]
    runner = ROOT/'artifacts/devour-verified-binaries/mtg-runner'
    assert sha(runner) == read('artifacts/devour-verified-binaries/manifest.json')['mtg-runner']
    results = []
    decks = sorted((ROOT/'docs/GRILL_2026_11_14_rust_mtg/legacy-scope/featured-decks').glob('*.txt'))
    assert len(decks) == 20
    for i, cat in enumerate(catalogs):
        path = output/f'catalog-{i}.json'
        path.write_text(json.dumps(cat, sort_keys=True)+'\n')
        rows = []
        for deck in decks:
            proc = subprocess.run([str(runner), 'validate', str(deck), str(path)], cwd=ROOT, capture_output=True, text=True)
            assert proc.returncode == 1 and 'implementation is not validated' in proc.stderr
            rows.append({'deck': str(deck.relative_to(ROOT)), 'sha256': sha(deck), 'exit_code': proc.returncode,
                         'stdout': proc.stdout, 'stderr': proc.stderr})
        results.append(rows)
    assert results[0] == results[1]
    report = {'scope': __doc__, 'catalog_basis': 'Identical diagnostic unqualified catalogs from archived/current matrix; not production qualification',
              'runner_sha256': sha(runner), 'unchanged': True, 'decks': results[0],
              'whole_card_or_deck_certified': False}
    (output/'verification.json').write_text(json.dumps(report, indent=2)+'\n')
    return report


if __name__ == '__main__':
    import argparse
    from pathlib import Path
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    print(json.dumps(check(args.output), indent=2))
