"""Simultaneous deaths, APNAP stack order and actual incremental divided-damage prompts."""
import copy
import json
from compare_damage_scenarios import ROOT
from pashalik_projection import projection as pashalik_projection, labels


def projection(record, query_report=None):
    if query_report is None:
        query_report = json.loads((ROOT / 'artifacts/simultaneous-deaths-local/prompt-queries.json').read_text())
    assert query_report['engine_source_hash'] == record['engine_source_hash']
    assert query_report['content_hash'] == record['content_hash']
    queries = {q['scenario']: q for q in query_report['queries']}
    assert len(queries) == len(query_report['queries']) == 9
    result = pashalik_projection(record)
    result['divided_targets'] = []
    for index, decision in enumerate(record['case']['decisions']):
        action = decision['action']
        if not isinstance(action, dict) or 'CastDividedDamage' not in action:
            continue
        query = queries[record['case']['name']]
        assert query['decision_index'] == index
        prompt, spec = query['prompt'], action['CastDividedDamage']
        assert prompt['actor'] == decision['actor'] and prompt['spell'] == spec['spell']
        before, after = record['checkpoints'][index:index + 2]
        assert prompt['available'] == before['observations'][0]['mana'][1]
        names, _ = labels(before, decision['actor'])
        stack = next(s for s in after['observations'][0]['stack'] if 'DividedCreatureDamage' in s['kind'])
        assignments = stack['kind']['DividedCreatureDamage']['assignments']
        assert assignments == spec['assignments']
        result['divided_targets'].append({
            'actor': prompt['actor'], 'minimum': prompt['minimum_targets'],
            'maximum': prompt['maximum_targets'], 'total': prompt['total_damage'],
            'candidates': sorted(names[o] for o in prompt['candidates']),
            'allocations': sorted(names[a['target']] + '|' + str(a['amount']) for a in assignments),
        })
    assert len(result['divided_targets']) == 1
    return result


def normalize_native_projection(native):
    """Native prompts report the damage cap; Rust reports the feasible distinct-target cap.

    Keep native files intact. With two legal creatures and four damage, the same
    choice set has maximum two distinct targets. Reject malformed native caps.
    """
    result = copy.deepcopy(native)
    for request in result['divided_targets']:
        assert request['maximum'] == request['total'] == 4
        assert request['minimum'] == 0
        request['maximum'] = min(request['maximum'], len(request['candidates']))
    return result


def check_diagnostics(record, native, engine):
    assert engine in ('xmage', 'forge')
    assert set(native) == {'initial_libraries', 'replacement_calls', 'discard_calls'}
    assert native['initial_libraries'] == [[], []] and native['discard_calls'] == []
    name = record['case']['name']
    expected = []
    if engine == 'forge':
        rip = {'actor': 'Two', 'candidates': ['Rest in Peace|Two'], 'selected': 'Rest in Peace|Two'}
        if name in ('deathBatchRip', 'deathBatchBothPlayersRip', 'deathBatchOverlap'):
            # Spell cleanup occurs before the subsequent lethal-damage SBA batch.
            expected.append(rip)
        if name == 'deathBatchRip':
            expected.extend([{**rip, 'actor': 'One'}, {**rip, 'actor': 'One'}])
        elif name == 'deathBatchBothPlayersRip':
            expected.extend([{**rip, 'actor': 'One'}, rip])
        elif name in ('deathBatchLeyline', 'deathBatchBothPlayersLeyline'):
            expected.append({'actor': 'One', 'candidates': ['Leyline of the Void|Two'], 'selected': 'Leyline of the Void|Two'})
    if name == 'deathBatchOverlap':
        for cp, decision in zip(record['checkpoints'], record['case']['decisions']):
            action = decision['action']
            if isinstance(action, dict) and 'ChooseReplacement' in action:
                names, _ = labels(cp, decision['actor'])
                expected.append({'actor': decision['actor'],
                                 'candidates': sorted(names[e['id']['source']] for e in cp['replacement_prompt']['effects']),
                                 'selected': names[action['ChooseReplacement']['effect']['source']]})
        if engine == 'forge':
            expected.append({'actor': 'One', 'candidates': ['Rest in Peace|Two'], 'selected': 'Rest in Peace|Two'})
    assert native['replacement_calls'] == expected, (name, engine, native['replacement_calls'], expected)
    return {'initial_libraries': [[], []], 'replacement_calls': expected, 'discard_calls': []}
