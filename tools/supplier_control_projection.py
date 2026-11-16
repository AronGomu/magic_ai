"""Supplier control-exchange casts, completed resolutions and final state, including stack identities.

Compare real entry/death trigger presence, countering, top-card milling results,
replacement callbacks and initial native library order. Physical copy identities
and full priority scheduling are not normalized as equal.
"""
from compare_damage_scenarios import normalize


def state(record, index):
    result = normalize(record, 'control', index)
    result.pop('scenario')
    result['mana'] = record['checkpoints'][index]['observations'][0]['mana']
    names, _ = labels(record['checkpoints'][index], 'One')
    result['stack'] = [names[item['object']] for item in reversed(record['checkpoints'][index]['observations'][0]['stack'])]
    return result


def labels(cp, actor):
    view = cp['observations'][0 if actor == 'One' else 1]
    objects = {o['id']: o for o in view['state']['public_objects'] + view['state']['own_hand']}
    result = {oid: o['card'] + '|' + o['owner'] for oid, o in objects.items()}
    for item in view['stack']:
        kind = item['kind']
        ability = isinstance(kind, dict) and any(k in kind for k in ('TriggeredAbility', 'TargetedTrigger', 'PendingTargetedTrigger', 'TargetedAbility', 'Ability'))
        card = next(iter(kind.values()))['source_card'] if ability else objects[item['object']]['card']
        result[item['object']] = card + '|' + item['controller'] + '|' + ('trigger' if ability else 'spell')
    return result, objects


def projection(record):
    result = {'scenario': record['case']['name'], **state(record, len(record['checkpoints']) - 1),
              'casts': [], 'resolutions': [], 'targets': [], 'outcome': 'Active'}
    passes = 0
    resolving = False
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
        if resolving and not any(after.get(k) for k in ('replacement_prompt', 'resolution_prompt', 'trigger_prompt', 'trigger_target_prompt')):
            result['resolutions'].append(state(record, i+1))
            resolving = False
    assert not resolving and passes == 0
    assert record['checkpoints'][-1]['observations'][0]['progress'] == 'Active'
    return result


def choices(record):
    replacements, discards = [], []
    for cp, d in zip(record['checkpoints'], record['case']['decisions']):
        action = d['action']
        if not isinstance(action, dict):
            continue
        if 'ChooseReplacement' in action:
            prompt = cp['replacement_prompt']
            names, _ = labels(cp, d['actor'])
            selected = action['ChooseReplacement']['effect']
            assert selected in [e['id'] for e in prompt['effects']]
            replacements.append({'actor': d['actor'], 'candidates': sorted(names[e['id']['source']] for e in prompt['effects']), 'selected': names[selected['source']]})
        elif 'Resolve' in action:
            choice = action['Resolve']['choice']
            assert 'Discard' in choice
            prompt = cp['resolution_prompt']['RevealHandDiscardNonland']
            cards = {o['id']: o['card'] for o in prompt['cards']}
            discards.append({'actor': d['actor'], 'candidates': sorted(cards[oid] for oid in prompt['candidates']), 'selected': cards[choice['Discard']['card']]})
    return {'replacement_calls': replacements, 'discard_calls': discards}


def expected_diagnostics(record, engine):
    assert engine in ('xmage', 'forge')
    libraries = [[o['card'] for o in record['case']['setup']['objects']
                  if o['owner'] == actor and o['zone'] == 'Library'] for actor in ('One', 'Two')]
    name = record['case']['name']
    calls = choices(record)['replacement_calls']
    if engine == 'forge' and name != 'supplierNewControllerOverlap':
        source, actors = {
            'supplierNewController': (None, []),
            'supplierNewControllerLeylineOwner': ('Leyline of the Void|Two', ['One'] * 3),
            'supplierNewControllerLeylineController': ('Leyline of the Void|One', ['Two', 'One']),
            'supplierNewControllerRip': ('Rest in Peace|One', ['Two', 'One']),
        }[name]
        # Forge invokes its callback even for a compulsory single replacement.
        # Spell cleanup precedes the creature's lethal-damage SBA; the latter
        # uses its last battlefield controller, not its owner (CR 616.1).
        calls = [{'actor': actor, 'candidates': [source], 'selected': source} for actor in actors]
    return {'initial_libraries': libraries, 'replacement_calls': calls, 'discard_calls': []}


def check_diagnostics(record, native, engine):
    from compare_supplier import differences
    assert set(native) == {'initial_libraries', 'replacement_calls', 'discard_calls'}
    expected = expected_diagnostics(record, engine)
    return {'expected': expected, 'observed': native,
            'differences': differences(expected, native, '$.native_diagnostics')}
