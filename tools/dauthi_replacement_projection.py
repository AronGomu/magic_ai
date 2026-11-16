"""Dauthi competing replacements and source lifetime; bounded state and callback comparisons."""
from dauthi_projection import state
from pashalik_projection import labels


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
            assert kind in ('Cast', 'CastCreature', 'TapLand', 'ActivateSacrifice', 'Resolve', 'DeclareAttackers', 'DeclareBlockers', 'AssignCombatDamage', 'ChooseReplacement')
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
        if resolving and not any(after.get(k) for k in ('resolution_prompt', 'replacement_prompt')):
            result['resolutions'].append(state(record, i + 1))
            resolving = False
    assert not resolving and passes == 0
    assert record['checkpoints'][-1]['observations'][0]['progress'] == 'Active'
    result['phase_anchors'] = []
    anchored = set()
    for i, cp in enumerate(record['checkpoints']):
        turn = cp['observations'][0]['turn']
        key = (turn['number'], turn['step'])
        if key[1] in ('PrecombatMain', 'PostcombatMain') and key not in anchored:
            anchored.add(key)
            result['phase_anchors'].append(state(record, i))
    return result


def check_diagnostics(record, native, engine):
    assert engine in ('xmage', 'forge')
    assert set(native) == {'choice_ranges', 'replacement_calls'}
    count = len(projection(record)['choices'])
    ranges = ([{'minimum': 0, 'maximum': 1}] if engine == 'xmage' else
              [{'minimum': 1, 'maximum': 1, 'optional': False}]) * count
    assert native['choice_ranges'] == ranges
    choices = []
    for cp, decision in zip(record['checkpoints'], record['case']['decisions']):
        action = decision['action']
        if isinstance(action, dict) and 'ChooseReplacement' in action:
            names, _ = labels(cp, decision['actor'])
            prompt = cp['replacement_prompt']
            choices.append({'actor': decision['actor'], 'candidates': sorted(names[e['id']['source']] for e in prompt['effects']),
                            'selected': names[action['ChooseReplacement']['effect']['source']]})
    expected = choices
    def compulsory(actor, source):
        return {'actor': actor, 'candidates': [source], 'selected': source}
    if engine == 'forge':
        name = record['case']['name']
        if name.startswith('dauthiReplaceRip'):
            expected = [compulsory('One', 'Rest in Peace|One')] + choices
        elif name == 'dauthiReplaceSourceExiled':
            expected = [compulsory('One','Dauthi Voidwalker|Two'),compulsory('Two','Dauthi Voidwalker|One'),compulsory('One','Dauthi Voidwalker|Two')]
        elif name == 'dauthiReplaceCombat':
            expected = [compulsory('One','Dauthi Voidwalker|Two'),compulsory('Two','Dauthi Voidwalker|One')]
    assert native['replacement_calls'] == expected, (record['case']['name'], engine, native['replacement_calls'], expected)
    return {'choice_ranges': ranges, 'replacement_calls': expected, 'range_difference_preserved': count > 0}
