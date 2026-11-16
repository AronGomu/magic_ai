"""Witch Hunt phase-entry, trigger-placement, cast and completed-resolution states.

Compare native phase boundaries rather than assuming identical priority loops.
The two-player fixture has only one opponent, so no multiplayer randomness is
qualified. Native random-target flags and legal candidates are checked separately.
"""
from pashalik_projection import state as public_state, labels


def state(record, index):
    result = public_state(record, index)
    cp = record['checkpoints'][index]
    view = cp['observations'][0]
    result['turn'] = {key: view['turn'][key] for key in ('number', 'active', 'step')}
    names, _ = labels(cp, 'One')
    targets = []
    for item in reversed(view['stack']):
        kind = item['kind']
        target = next(iter(kind.values())).get('target') if isinstance(kind, dict) else None
        selected = [] if target is None else ['Player:' + target['Player'] if 'Player' in target else names[target['Object']]]
        targets.append({'object': names[item['object']], 'targets': selected})
    result['stack_targets'] = targets
    return result


def projection(record):
    result = {'scenario': record['case']['name'], **state(record, len(record['checkpoints']) - 1),
              'phase_anchors': [], 'phase_triggers': [], 'casts': [], 'resolutions': [],
              'targets': [], 'activations': [], 'sacrifices': [], 'name_choices': [], 'outcome': 'Active'}
    anchored, seen = set(), set()
    for i, cp in enumerate(record['checkpoints']):
        view = cp['observations'][0]
        turn = view['turn']
        key = (turn['number'], turn['step'])
        if key[1] in ('PrecombatMain', 'Upkeep', 'Draw', 'End') and key not in anchored:
            anchored.add(key)
            result['phase_anchors'].append(state(record, i))
        for item in view['stack']:
            kind = item['kind']
            if not isinstance(kind, dict) or not set(kind) & {'TriggeredAbility', 'TargetedTrigger'}:
                continue
            if item['object'] in seen:
                continue
            seen.add(item['object'])
            spec = next(iter(kind.values()))
            assert spec['source_card'] == 'Witch Hunt'
            if 'TargetedTrigger' in kind:
                assert spec['effect'] == 'GainControlOfSource' and turn['step'] == 'End'
                assert spec['target'] == {'Player': 'Two' if item['controller'] == 'One' else 'One'}
            else:
                assert turn['step'] == 'Upkeep'
                assert spec['instructions'] == [{'Damage': {'target': {'Player': item['controller']}, 'amount': 4}}]
            assert item['controller'] == turn['active']
            result['phase_triggers'].append(state(record, i))
    passes = 0
    for i, decision in enumerate(record['case']['decisions']):
        action, actor = decision['action'], decision['actor']
        before = record['checkpoints'][i]
        if action == 'Pass':
            passes += 1
            if passes == 2:
                if before['observations'][0]['stack']:
                    result['resolutions'].append(state(record, i + 1))
                passes = 0
            continue
        passes = 0
        assert isinstance(action, dict) and len(action) == 1
        kind = next(iter(action))
        assert kind in ('Cast', 'CastSpell', 'TapLand', 'DeclareAttackers')
        if kind == 'DeclareAttackers':
            assert action[kind]['attackers'] == []
        if kind.startswith('Cast'):
            result['casts'].append(state(record, i + 1))
            choice = action[kind]
            if 'target' in choice:
                names, objects = labels(before, actor)
                def label(target):
                    return 'Player:' + target['Player'] if 'Player' in target else names[target['Object']]
                prompt = next(p for p in before['cast_prompts'] if p['spell'] == choice['spell'])
                result['targets'].append({'actor': actor, 'source': objects[choice['spell']]['card'],
                                          'candidates': sorted(label(t) for t in prompt['targets']),
                                          'selected': label(choice['target'])})
    assert passes == 0 and record['checkpoints'][-1]['observations'][0]['progress'] == 'Active'
    return result


def check_diagnostics(record, native, engine):
    assert engine in ('xmage', 'forge')
    assert set(native) == {'initial_libraries', 'replacement_calls', 'discard_calls', 'trigger_targets'}
    libraries = [[o['card'] for o in record['case']['setup']['objects'] if o['zone'] == 'Library' and o['owner'] == seat]
                 for seat in ('One', 'Two')]
    assert native['initial_libraries'] == libraries
    assert native['replacement_calls'] == native['discard_calls'] == []
    expected = []
    for snapshot in projection(record)['phase_triggers']:
        assert snapshot['stack_size'] == 1
        target = snapshot['stack_targets'][0]
        source, controller, kind = target['object'].split('|')
        assert source == 'Witch Hunt' and kind == 'trigger'
        expected.append({'controller': controller, 'turn': snapshot['turn'],
                         'random': bool(target['targets']), 'candidates': target['targets'], 'selected': target['targets']})
    assert native['trigger_targets'] == expected, (engine, native['trigger_targets'], expected)
    return {'initial_libraries': libraries, 'replacement_calls': [], 'discard_calls': [], 'trigger_targets': expected}
