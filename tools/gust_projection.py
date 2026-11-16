"""Gust's main-phase traces; Witch phase scheduling is a separate native task."""
from pashalik_projection import projection as common_projection, labels


def projection(record):
    assert record['case']['name'].startswith('gust')
    return common_projection(record)


def check_diagnostics(record, native, engine):
    assert engine in ('xmage', 'forge')
    assert set(native) == {'initial_libraries', 'replacement_calls', 'discard_calls'}
    assert native['initial_libraries'] == [[], []] and native['discard_calls'] == []
    selected = {}
    choices = []
    for cp, decision in zip(record['checkpoints'], record['case']['decisions']):
        action = decision['action']
        if isinstance(action, dict) and 'ChooseReplacement' in action:
            names, _ = labels(cp, decision['actor'])
            prompt = cp['replacement_prompt']
            chosen = names[action['ChooseReplacement']['effect']['source']]
            selected[prompt['object']] = chosen
            choices.append({'actor': decision['actor'], 'candidates': sorted(names[e['id']['source']] for e in prompt['effects']), 'selected': chosen})
    expected = choices
    if engine == 'forge':
        # Forge asks its affected player even for a single compulsory replacer.
        # The setup sources remain applicable to every member of the Gust batch.
        initial = record['checkpoints'][0]['observations'][0]['state']['public_objects']
        sources = [o for o in initial if o['zone'] == 'Battlefield' and o['card'] in ('Rest in Peace', 'Leyline of the Void')]
        final = record['checkpoints'][-1]['observations'][0]['state']['public_objects']
        exiled = [(o['card'], o['owner']) for o in final if o['zone'] == 'Exile']
        moved = [o for o in initial if o['zone'] == 'Battlefield' and (o['card'], o['owner']) in exiled]
        moved.sort(key=lambda o: (o['controller'] != record['case']['setup']['active'], o['id']))
        expected = []
        for obj in moved:
            candidates = sorted(s['card'] + '|' + s['owner'] for s in sources
                                if s['card'] == 'Rest in Peace' or obj['owner'] != s['controller'])
            if not candidates:
                continue
            chosen = selected.get(obj['id'], candidates[0])
            assert len(candidates) == 1 or obj['id'] in selected
            expected.append({'actor': obj['controller'], 'candidates': candidates, 'selected': chosen})
    assert native['replacement_calls'] == expected, (record['case']['name'], engine, native['replacement_calls'], expected)
    return {'initial_libraries': [[], []], 'replacement_calls': expected, 'discard_calls': []}
