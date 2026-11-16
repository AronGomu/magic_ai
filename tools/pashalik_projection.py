"""Pashalik cast, activation and resolution projections with distinct stack ability kinds."""
from compare_damage_scenarios import normalize


def state(record, index):
    result = normalize(record, 'control', index)
    result.pop('scenario')
    result['mana'] = record['checkpoints'][index]['observations'][0]['mana']
    names, _ = labels(record['checkpoints'][index], 'One')
    result['stack'] = [names[item['object']] for item in reversed(record['checkpoints'][index]['observations'][0]['stack'])]
    result['tokens'] = sorted(o['card'] + '|' + o['owner'] for o in record['checkpoints'][index]['observations'][0]['state']['public_objects'] if o['zone'] == 'Battlefield' and o.get('token', False))
    return result


def labels(cp, actor):
    view = cp['observations'][0 if actor == 'One' else 1]
    objects = {o['id']: o for o in view['state']['public_objects'] + view['state']['own_hand']}
    result = {oid: o['card'] + '|' + o['owner'] for oid, o in objects.items()}
    for item in view['stack']:
        kind = item['kind']
        ability = isinstance(kind, dict) and any(k in kind for k in ('TriggeredAbility', 'TargetedTrigger', 'PendingTargetedTrigger', 'TargetedAbility', 'Ability'))
        card = next(iter(kind.values()))['source_card'] if ability else objects[item['object']]['card']
        result[item['object']] = card + '|' + item['controller'] + '|' + ('ability' if isinstance(kind, dict) and any(k in kind for k in ('TargetedAbility', 'Ability')) else 'trigger' if ability else 'spell')
    return result, objects


def projection(record):
    result = {'scenario': record['case']['name'], **state(record, len(record['checkpoints']) - 1),
              'casts': [], 'activations': [], 'resolutions': [], 'targets': [], 'sacrifices': [], 'name_choices': [], 'outcome': 'Active'}
    passes = 0
    resolving = False
    activating = False
    for i, d in enumerate(record['case']['decisions']):
        before, after = record['checkpoints'][i:i+2]
        action, actor = d['action'], d['actor']
        if action == 'Pass':
            passes += 1
            if passes == 2:
                assert not resolving and before['observations'][0]['stack']
                resolving, passes = True, 0
        else:
            passes = 0
        if isinstance(action, dict):
            kind = next((k for k in action if k.startswith('Cast')), None)
            if kind:
                result['casts'].append(state(record, i+1))
                spec = action[kind]
                if 'target' in spec:
                    names, objects = labels(before, actor)
                    def label(t):
                        return 'Player:' + t['Player'] if 'Player' in t else names[t['Object']]
                    prompt = next(p for p in before['cast_prompts'] if p['spell'] == spec['spell'])
                    result['targets'].append({'actor': actor, 'source': objects[spec['spell']]['card'],
                                              'candidates': sorted(label(t) for t in prompt['targets']),
                                              'selected': label(spec['target'])})
        if isinstance(action, dict) and 'ActivateSacrifice' in action:
            assert not activating and not resolving
            activating = True
            spec = action['ActivateSacrifice']
            prompt = next(p for p in before['sacrifice_activation_prompts'] if p['source'] == spec['source'])
            names, objects = labels(before, actor)
            result['sacrifices'].append({'actor': actor, 'source': objects[spec['source']]['card'], 'targeting': False,
                                        'candidates': sorted(names[o] for o in prompt['candidates']), 'selected': names[spec['sacrifice']]})
        if isinstance(action, dict) and 'Resolve' in action:
            choice = action['Resolve']['choice']
            assert 'NameCard' in choice
            result['name_choices'].append({'actor': actor, 'selected': choice['NameCard']['name'], 'admitted': True})
        if isinstance(action, dict) and 'ChooseTriggerTarget' in action:
            prompt = before['trigger_target_prompt']
            names, _ = labels(before, actor)
            def label_target(t):
                return 'Player:' + t['Player'] if 'Player' in t else names[t['Object']]
            kind = next(iter(prompt['ability']['kind'].values()))
            selected = action['ChooseTriggerTarget']['target']
            result['targets'].append({'actor': actor, 'source': kind['source_card'],
                                      'minimum': prompt['minimum'],
                                      'candidates': sorted(label_target(t) for t in prompt['targets']),
                                      'selected': None if selected is None else label_target(selected)})
        if activating and not any(after.get(k) for k in ('replacement_prompt', 'resolution_prompt', 'trigger_prompt', 'trigger_target_prompt')):
            result['activations'].append(state(record, i+1))
            activating = False
        if resolving and not any(after.get(k) for k in ('replacement_prompt', 'resolution_prompt', 'trigger_prompt', 'trigger_target_prompt')):
            result['resolutions'].append(state(record, i+1))
            resolving = False
    assert not resolving and not activating and passes == 0
    assert record['checkpoints'][-1]['observations'][0]['progress'] == 'Active'
    return result



def check_diagnostics(record, native, engine):
    assert engine in ('xmage', 'forge')
    assert set(native) == {'initial_libraries', 'replacement_calls', 'discard_calls'}
    assert native['initial_libraries'] == [[], []] and native['discard_calls'] == []
    name = record['case']['name']
    expected = []
    if name == 'pashalikOverlap':
        for cp, decision in zip(record['checkpoints'], record['case']['decisions']):
            action = decision['action']
            if isinstance(action, dict) and 'ChooseReplacement' in action:
                names, _ = labels(cp, decision['actor'])
                expected.append({'actor': decision['actor'],
                                 'candidates': sorted(names[e['id']['source']] for e in cp['replacement_prompt']['effects']),
                                 'selected': names[action['ChooseReplacement']['effect']['source']]})
        assert len(expected) == 1
    elif engine == 'forge' and name in ('pashalikSelfRip', 'pashalikTokenRip', 'pashalikSelfLeyline'):
        source = 'Leyline of the Void|Two' if name == 'pashalikSelfLeyline' else 'Rest in Peace|One'
        expected = [{'actor': 'One', 'candidates': [source], 'selected': source}]
    if engine == 'forge' and name == 'pashalikNamedActivationDisabled':
        expected = [{'actor': 'One', 'candidates': ['Disruptor Flute|One'], 'selected': 'Disruptor Flute|One'}]
    assert native['replacement_calls'] == expected, (name, engine, native['replacement_calls'], expected)
    return {'initial_libraries': [[], []], 'replacement_calls': expected, 'discard_calls': []}
