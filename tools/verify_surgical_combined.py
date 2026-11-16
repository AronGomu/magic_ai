"""Bind all 198 current schema-30 scenarios to their preserved native receipts.

Reuses independently reexecuted records from the bounded upgrade/local audits;
it does not convert old recordings, rerun Java, or normalize discrepancies away.
"""
import json
from pathlib import Path

from compare_damage_scenarios import ROOT, compare, normalize, reference_results, sha
from compare_surgical_scenarios import SIGNATURES, check_diagnostics, check_differences
from run_featured_self_play import source_hashes
from surgical_projection import projection


def main():
    output = ROOT / 'artifacts/surgical-combined-native.json'
    if output.exists():
        raise ValueError('Refusing to overwrite completed aggregate')
    audit_path = ROOT / 'artifacts/surgical-upgrade-regression/verification.json'
    surgical_path = ROOT / 'artifacts/differential/surgical-comparison.json'
    audit = json.loads(audit_path.read_text())
    surgical = json.loads(surgical_path.read_text())
    sources = source_hashes()
    assert sources == audit['sources'] == surgical['runtime_sources']
    scripts = {str(p.relative_to(ROOT)): sha(p) for p in [Path(__file__), ROOT / 'tools/compare_damage_scenarios.py',
        ROOT / 'tools/compare_surgical_scenarios.py', ROOT / 'tools/surgical_projection.py', SIGNATURES]}
    bound = {str(p.relative_to(ROOT)): sha(p) for p in [audit_path, surgical_path]}
    cache, receipts, rows = {}, {}, []

    def native(family):
        if family not in cache:
            inputs = {p.name: sha(p) for p in (ROOT / 'fixtures' / ('rules' if family == 'damage' else family)).glob('*.json')}
            cache[family], receipts[family] = {}, {}
            for engine in ('xmage', 'forge'):
                values, digest = reference_results(ROOT, engine, inputs, family,
                    'authoritative-zones' if family == 'replicate' else None)
                cache[family][engine] = values
                receipts[family][engine] = digest
        return cache[family]

    for row in audit['scenarios']:
        path = ROOT / row['path']
        previous = ROOT / row['previous']
        assert sha(path) == row['sha256'] and sha(previous) == row['previous_sha256']
        record, old = json.loads(path.read_text()), json.loads(previous.read_text())
        family, name = path.parent.name, record['case']['name']
        assert record['schema'] == 30 and record['engine_source_hash'] == audit['engine_source_hash']
        refs = {e: r[name + '.json'] for e, r in native(family).items()}
        current = compare(normalize(record, family), refs)
        assert current == compare(normalize(old, family), refs)
        rows.append({'family': family, 'scenario': name, 'path': row['path'], 'sha256': row['sha256'],
                     **{k: current[k] for k in ('equal', 'matches', 'differences')}})
    assert len(rows) == 189 and sum(r['equal'] for r in rows) == 183
    signatures = json.loads(SIGNATURES.read_text())
    for row in surgical['cases']:
        name = row['scenario']
        path = ROOT / row['rust_recording']
        assert sha(path) == row['rust_recording_sha256']
        record = json.loads(path.read_text())
        assert record['schema'] == 30 and record['engine_source_hash'] == audit['engine_source_hash']
        actual = projection(record)
        refs = {}
        for engine, results in native('surgical').items():
            raw = results[name + '.json']
            refs[engine] = raw['projection']
            check_diagnostics(record, engine, raw['native_diagnostics'])
            check_differences(name, engine, actual, raw['projection'], signatures)
        current = compare(actual, refs)
        assert all(current[k] == row[k] for k in current)
        rows.append({'family': 'surgical', 'scenario': name, 'path': row['rust_recording'],
                     'sha256': row['rust_recording_sha256'],
                     **{k: current[k] for k in ('equal', 'matches', 'differences')}})
    assert len(rows) == 198 and sum(r['equal'] for r in rows) == 186
    assert sources == source_hashes()
    assert all(sha(ROOT / p) == h for p, h in {**scripts, **bound}.items())
    for family in cache:
        inputs = {p.name: sha(p) for p in (ROOT / 'fixtures' / ('rules' if family == 'damage' else family)).glob('*.json')}
        for engine in ('xmage', 'forge'):
            _, digest = reference_results(ROOT, engine, inputs, family,
                'authoritative-zones' if family == 'replicate' else None)
            assert digest == receipts[family][engine]
    result = {'scope': __doc__.strip(), 'schema': 30, 'engine_source_hash': audit['engine_source_hash'],
              'runtime_sources': sources, 'scripts': scripts, 'baseline_audits': bound,
              'reference_receipts': receipts, 'scenarios': rows, 'total': 198,
              'exact_in_both': 186, 'explicit_discrepancy_scenarios': 12,
              'full_goal_complete': False, 'whole_card_or_deck_certified': False}
    output.write_text(json.dumps(result, indent=2) + '\n')
    print('Verified all 198 current scenario projections: 186 exact in both natives, 12 explicit discrepancy cases')


if __name__ == '__main__':
    main()
