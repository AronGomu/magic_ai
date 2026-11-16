"""Compare Surgical projections while retaining exact known reference discrepancies.

Private search callbacks and native shuffle counts are independently checked.
Full priority equivalence, library order, policy strategy and complete card support
are outside this nine-case comparison.
"""
import json
import subprocess
from pathlib import Path

from compare_damage_scenarios import ROOT, compare, differences, reference_results, sha
from run_featured_self_play import source_hashes
from surgical_projection import projection, search_expectations

SIGNATURES = ROOT / 'data/references/surgical-known-discrepancies.json'


def check_differences(name, engine, actual, expected, signatures):
    if name not in signatures['cases'] or engine not in ('xmage', 'forge'):
        raise ValueError('Unknown Surgical scenario or reference')
    observed = differences(actual, expected)
    if observed != signatures['cases'][name][engine]:
        raise ValueError(f'Unexpected or changed discrepancy: {engine}/{name}')
    return observed


def check_diagnostics(record, engine, diagnostics):
    if engine not in ('xmage', 'forge'):
        raise ValueError('Unknown reference engine')
    searches = search_expectations(record)
    shuffles = [0, 0]
    for search in searches:
        shuffles[0 if search['owner'] == 'One' else 1] += 1
    expected = {'shuffles': shuffles, 'search_calls': []}
    calls = expected['search_calls']
    for search in searches:
        if engine == 'xmage':
            for zone, values in search['zones'].items():
                if zone == 'Graveyard' and not values['candidates']:
                    continue
                calls.append({'actor': search['actor'], 'zone': zone.upper(), 'minimum': 0,
                              'maximum': len(values['candidates']), **values})
        elif engine == 'forge':
            # The native definition has no graveyard selection callback. Do not
            # invent one: its compulsory movement is preserved in the projection.
            for zone in ('Hand', 'Library'):
                values = search['zones'][zone]
                if not values['candidates']:
                    continue
                if len(values['candidates']) != 1 or len(values['selected']) > 1:
                    raise ValueError('Unsupported new hidden-search fixture shape')
                visible = [] if zone == 'Hand' and search['actor'] == search['owner'] else values['visible']
                selected = values['selected'][0] if values['selected'] else None
                calls.append({'actor': search['actor'], 'origins': [zone], 'optional': True,
                              'visible': visible, 'candidates': values['candidates'], 'selected': selected})
                # ChangeNum is the native zone size. After selecting its only
                # matching card, a larger zone offers one final cancellation.
                if selected is not None and len(values['visible']) > 1:
                    calls.append({'actor': search['actor'], 'origins': [zone], 'optional': True,
                                  'visible': [], 'candidates': [], 'selected': None})
        else:
            raise ValueError('Unknown reference engine')
    if engine == 'forge':
        expected['payments'] = []
        for index, decision in enumerate(record['case']['decisions']):
            action = decision['action']
            if not isinstance(action, dict):
                continue
            kind = next((k for k in action if k.startswith('Cast')), None)
            if kind is None:
                continue
            spec = action[kind]
            spell = record['case']['setup']['objects'][spec['spell'] - 1]['card']
            if spell == 'Disruptor Flute':
                adjusted, life = '{2}', 0
            elif spell == 'Surgical Extraction':
                prompt = next(p for p in record['checkpoints'][index]['cast_prompts'] if p['spell'] == spec['spell'])
                generic = prompt['cost']['generic']
                adjusted = (f'{{{generic}}}' if generic else '') + '{B/P}'
                life = 2 * sum(spec['payment']['Phyrexian']['life_symbols']) if kind == 'CastPaid' else 0
            else:
                raise ValueError('Unsupported payment fixture')
            expected['payments'].append({'actor': decision['actor'], 'spell': spell,
                                         'adjusted_cost': adjusted, 'life_paid': life})
    if diagnostics != expected:
        raise ValueError(f'Native search, visibility, choice, shuffle or payment changed: {engine}/{record["case"]["name"]}: '
                         + json.dumps(differences(expected, diagnostics)))
    return {'searches': len(searches), 'native_search_calls': len(calls), 'owner_shuffles': shuffles}


def main():
    output = ROOT / 'artifacts/differential/surgical-comparison.json'
    if output.exists():
        raise ValueError('Refusing to overwrite completed comparison')
    inputs = {p.name: sha(p) for p in sorted((ROOT / 'fixtures/surgical').glob('*.json'))}
    signatures = json.loads(SIGNATURES.read_text())
    assert set(inputs) == {name + '.json' for name in signatures['cases']} and len(inputs) == 9
    local_path = ROOT / 'artifacts/surgical-local-replay/verification.json'
    local_hash = sha(local_path)
    local = json.loads(local_path.read_text())
    current_sources = source_hashes()
    assert current_sources == local['sources']
    runner = ROOT / 'artifacts/checkpoint-archives/surgical-local/binaries/mtg-runner'
    assert sha(runner) == local['binaries']['target/debug/mtg-runner']
    scripts = {str(p.relative_to(ROOT)): sha(p) for p in [Path(__file__), ROOT / 'tools/surgical_projection.py',
               ROOT / 'tools/compare_damage_scenarios.py', SIGNATURES]}
    references, receipts = {}, {}
    for engine in ('xmage', 'forge'):
        references[engine], receipts[engine] = reference_results(ROOT, engine, inputs, 'surgical')
    result = []
    for row in local['scenarios']:
        name = Path(row['fixture']).stem
        assert sha(ROOT / row['fixture']) == row['fixture_sha256'] == inputs[name + '.json']
        recording = ROOT / row['recording']
        assert sha(recording) == row['sha256']
        subprocess.run([str(runner), 'rules-verify', str(recording)], cwd=ROOT,
                       stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True, timeout=120)
        record = json.loads(recording.read_text())
        actual = projection(record)
        native, diagnostics, checks = {}, {}, {}
        for engine in ('xmage', 'forge'):
            envelope = references[engine][name + '.json']
            if set(envelope) != {'projection', 'native_diagnostics'}:
                raise ValueError('Invalid native output envelope')
            native[engine] = envelope['projection']
            diagnostics[engine] = envelope['native_diagnostics']
            check_differences(name, engine, actual, native[engine], signatures)
            checks[engine] = check_diagnostics(record, engine, diagnostics[engine])
        result.append({'scenario': name, **compare(actual, native), 'native_diagnostics': diagnostics,
                       'diagnostic_checks': checks, 'scenario_sha256': inputs[name + '.json'],
                       'rust_recording': row['recording'], 'rust_recording_sha256': row['sha256']})
    for engine in ('xmage', 'forge'):
        _, current = reference_results(ROOT, engine, inputs, 'surgical')
        assert current == receipts[engine]
    assert scripts == {p: sha(ROOT / p) for p in scripts}
    assert current_sources == source_hashes() and sha(local_path) == local_hash
    assert sum(row['equal'] for row in result) == 3
    report = {'schema': 1, 'scope': __doc__.strip(), 'rules_recording_schema': 30,
              'reference_receipts': receipts, 'cases': result,
              'exact_in_both': 3, 'known_discrepancy_scenarios': 6,
              'exact_per_engine': {e: sum(r['matches'][e] for r in result) for e in ('xmage', 'forge')},
              'normalizations': [], 'runtime_sources': current_sources, 'comparison_sources': scripts,
              'local_replay_receipt': {'path': str(local_path.relative_to(ROOT)), 'sha256': local_hash},
              'whole_card_or_deck_certified': False, 'full_goal_complete': False}
    output.write_text(json.dumps(report, indent=2) + '\n')
    print('Verified nine native comparisons: 3 exact in both, 6 explicit discrepancy cases; all search/payment/shuffle diagnostics match')


if __name__ == '__main__':
    main()
