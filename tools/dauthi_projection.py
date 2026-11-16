"""Bounded Dauthi cast/activation/completed-resolution and final public states.

Permissions and counters are compared explicitly, along with owners/controllers,
printed card identities, mana and ordinary target/choice candidate sets.
"""
from pashalik_projection import state as base_state, labels


def state(record, index):
    result = base_state(record, index)
    view = record['checkpoints'][index]['observations'][0]
    objects = {o['id']: o for o in view['state']['public_objects']}
    result['void_counters'] = sorted(o['card'] + '|' + o['owner'] + '|' + o['zone'] + '|' + str(o['counters']['Void'])
                                     for o in objects.values() if o.get('counters', {}).get('Void', 0))
    result['permissions'] = sorted(objects[p['card']]['card'] + '|' + objects[p['card']]['owner'] + '|' + p['player']
                                    for p in view.get('exile_play_permissions', []))
    for p in view.get('exile_play_permissions', []):
        assert objects[p['card']]['zone'] == 'Exile' and p['turn'] == view['turn']['number']
    result['spell_owners'] = sorted(objects[s['object']]['card'] + '|' + objects[s['object']]['owner'] + '|' + s['controller']
                                    for s in view['stack'] if s['object'] in objects and objects[s['object']]['zone'] == 'Stack')
    result['turn'] = {key: view['turn'][key] for key in ('number', 'active', 'step')}
    return result


def projection(record):
    result = {'scenario': record['case']['name'], **state(record, len(record['checkpoints']) - 1),
              'initial': state(record, 0), 'casts': [], 'activations': [], 'resolutions': [],
              'targets': [], 'choices': [], 'outcome': 'Active'}
    passes = 0
    resolving = False
    for i, decision in enumerate(record['case']['decisions']):
        before, after = record['checkpoints'][i:i + 2]
        action, actor = decision['action'], decision['actor']
        if action == 'Pass':
            passes += 1
            if passes == 2:
                resolving = bool(before['observations'][0]['stack'])
                passes = 0
        else:
            passes = 0
            assert isinstance(action, dict) and len(action) == 1
            kind = next(iter(action))
            assert kind in ('Cast', 'CastCreature', 'TapLand', 'ActivateSacrifice', 'Resolve', 'DeclareAttackers')
            if kind.startswith('Cast'):
                result['casts'].append(state(record, i + 1))
                spec = action[kind]
                if 'target' in spec:
                    names, objects = labels(before, actor)
                    def label(t):
                        return 'Player:' + t['Player'] if 'Player' in t else names[t['Object']]
                    prompt = next(p for p in before['cast_prompts'] if p['spell'] == spec['spell'])
                    result['targets'].append({'actor': actor, 'source': objects[spec['spell']]['card'],
                                              'candidates': sorted(label(t) for t in prompt['targets']),
                                              'selected': label(spec['target'])})
            elif kind == 'ActivateSacrifice':
                assert action[kind]['source'] == action[kind]['sacrifice']
                prompt = next(p for p in before['sacrifice_activation_prompts'] if p['source'] == action[kind]['source'])
                assert prompt['candidates'] == [action[kind]['source']]
                result['activations'].append(state(record, i + 1))
            elif kind == 'Resolve':
                prompt = before['resolution_prompt']['ExilePlayPermission']
                assert prompt['actor'] == actor and resolving
                choice = action[kind]['choice']['ExilePlayPermission']['card']
                names = {o['id']: o['card'] + '|' + o['owner'] for o in prompt['cards']}
                assert choice in names
                result['choices'].append({'actor': actor, 'candidates': sorted(names.values()), 'selected': names[choice]})
        if resolving and after.get('resolution_prompt') is None:
            result['resolutions'].append(state(record, i + 1))
            resolving = False
    assert not resolving and passes == 0
    assert record['checkpoints'][-1]['observations'][0]['progress'] == 'Active'
    return result


def check_diagnostics(record, native, engine):
    assert engine in ('xmage', 'forge') and set(native) == {'choice_ranges'}
    count = len(projection(record)['choices'])
    expected = ([{'minimum': 0, 'maximum': 1}] if engine == 'xmage'
                else [{'minimum': 1, 'maximum': 1, 'optional': False}]) * count
    # Preserve the native range difference rather than normalizing it away.
    assert native['choice_ranges'] == expected
    return {'choice_ranges': expected, 'range_difference_preserved': count > 0}
