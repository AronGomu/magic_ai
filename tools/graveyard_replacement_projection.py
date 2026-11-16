"""Public cast/resolution/final states and independently observed native choices.

Native replacements finish synchronously. Rust exposes continuations, so compare
only after all replacement/resolution choices finish. This is not full priority,
hidden-copy order, opening-hand, death-watcher or native-AI qualification.
"""
from compare_damage_scenarios import normalize


def state(record, index):
    result = normalize(record, 'control', index)
    result.pop('scenario')
    result['mana'] = record['checkpoints'][index]['observations'][0]['mana']
    return result


def labels(cp, actor):
    view = cp['observations'][0 if actor == 'One' else 1]
    objects = {o['id']: o for o in view['state']['public_objects'] + view['state']['own_hand']}
    result = {oid: o['card'] + '|' + o['owner'] for oid, o in objects.items()}
    for item in view['stack']:
        kind = item['kind']
        ability = isinstance(kind, dict) and any(k in kind for k in ('TriggeredAbility', 'TargetedTrigger', 'TargetedAbility', 'Ability'))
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


def check_diagnostics(record, native, engine):
    assert engine in ('xmage', 'forge')
    expected = choices(record)
    calls = native['replacement_calls']
    assert all(c['candidates'] and c['selected'] in c['candidates'] for c in calls)
    name = record['case']['name']
    sources = ['Rest in Peace|One', 'Rest in Peace|Two'] if name in ('replaceRipDiscard', 'replaceRipMana') else [
        ('Leyline of the Void|' + ('Two' if name == 'replaceLeylineManaOpponent' else 'One'))
        if 'Leyline' in name else 'Rest in Peace|One'
    ]
    assert all(c['candidates'] == sources for c in calls)
    assert [c for c in calls if len(c['candidates']) > 1] == expected['replacement_calls']
    assert native['discard_calls'] == expected['discard_calls']
    if engine == 'xmage':
        assert calls == expected['replacement_calls']
    else:
        # Forge asks its controller even for one applicable replacement. Keep
        # that trace and verify the independently specified affected-player count.
        actors = {
            'replaceRipDeaths': ['One', 'One', 'One', 'Two'],
            'replaceLeylineDeaths': ['Two'],
            'replaceRipEntry': [], 'replaceRipEntryCounter': ['Two'],
            'replaceRipLeaves': [], 'replaceRipDiscard': ['One', 'Two'],
            'replaceRipMana': ['One'], 'replaceLeylineManaOpponent': ['One'],
            'replaceLeylineManaOwn': [], 'replaceRipCounteredSpell': ['One', 'Two'],
        }
        assert sorted(c['actor'] for c in calls) == sorted(actors[record['case']['name']])
    return expected
