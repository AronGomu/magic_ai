"""Shared completed-resolution projection, plus independently observed choices.

Native callbacks finish within resolution; Rust suspends for private/Army choices
and trigger placement. Compare only after those choices finish. Do not claim
whole priority, hidden physical-copy ordering, or native AI equivalence.
"""
from compare_damage_scenarios import normalize


def state(record, index):
    result = normalize(record, 'control', index)
    result.pop('scenario')
    view = record['checkpoints'][index]['observations'][0]
    result['mana'] = view['mana']
    armies = []
    for o in view['state']['public_objects']:
        if o['zone'] != 'Battlefield' or o['card'] != 'Orc Army Token': continue
        assert o['token']
        # This catalogue defines the token as black and printed Orc Army.
        # Runtime additions and counter counts come from the recorded public state.
        types = sorted({'Orc', 'Army', *o.get('added_subtypes', [])})
        armies.append('|'.join((o['card'], o['owner'], o['controller'],
                                str(o.get('counters', {}).get('PlusOnePlusOne', 0)), ','.join(types))))
    result['armies'] = sorted(armies)
    return result


def projection(record):
    result = {'scenario': record['case']['name'], **state(record, len(record['checkpoints']) - 1),
              'casts': [], 'resolutions': [], 'targets': []}
    passes = 0
    resolving = False
    for i, d in enumerate(record['case']['decisions']):
        before, after = record['checkpoints'][i:i+2]
        action, actor = d['action'], d['actor']
        if action == 'Pass':
            passes += 1
            if passes == 2:
                assert before['observations'][0]['stack'], 'No phase advancement in these cases'
                assert not resolving
                resolving = True
                passes = 0
        else:
            passes = 0
        if isinstance(action, dict):
            objects = {o['id']: o for o in before['observations'][0]['state']['public_objects']}
            view = before['observations'][0 if actor == 'One' else 1]
            objects.update((o['id'], o) for o in view['state']['own_hand'])
            def label(target):
                if 'Player' in target: return 'Player:' + target['Player']
                o = objects[target['Object']]
                return o['card'] + '|' + o['owner']
            kind = next((k for k in action if k.startswith('Cast')), None)
            if kind:
                result['casts'].append(state(record, i+1))
            if 'ChooseTriggerTarget' in action:
                choice = action['ChooseTriggerTarget']
                p = before['trigger_target_prompt']
                assert p['ability']['object'] == choice['ability']
                source = p['ability']['kind']['PendingTargetedTrigger']['source_card']
                result['targets'].append({'actor':actor, 'source':source,
                                          'candidates': sorted(label(t) for t in p['targets']),
                                          'selected':label(choice['target'])})
            elif kind and 'target' in action[kind]:
                choice = action[kind]
                p = next(p for p in before['cast_prompts'] if p['spell'] == choice['spell'])
                result['targets'].append({'actor':actor, 'source':objects[choice['spell']]['card'],
                                          'candidates': sorted(label(t) for t in p['targets']),
                                          'selected':label(choice['target'])})
        if resolving and not any(after.get(k) for k in ('resolution_prompt','trigger_prompt','trigger_target_prompt')):
            result['resolutions'].append(state(record, i+1))
            resolving = False
    assert not resolving and passes == 0
    progress = record['checkpoints'][-1]['observations'][0]['progress']
    assert progress == 'Active'
    result['outcome'] = progress
    return result


def choices(record):
    amass, returns = [], []
    for i, d in enumerate(record['case']['decisions']):
        action = d['action']
        if not isinstance(action, dict) or 'Resolve' not in action: continue
        choice = action['Resolve']['choice']
        cp = record['checkpoints'][i]
        if 'Amass' in choice:
            p = cp['resolution_prompt']['Amass']
            objects = {o['id']:o for o in cp['observations'][0]['state']['public_objects']}
            def label(oid): return objects[oid]['card'] + '|' + objects[oid]['owner']
            amass.append({'actor':d['actor'], 'targeting':False,
                          'candidates':sorted(label(oid) for oid in p['armies']),
                          'selected':label(choice['Amass']['army'])})
        elif 'Order' in choice:
            p = cp['resolution_prompt']['HandToTop']
            view = cp['observations'][0 if d['actor']=='One' else 1]
            objects = {o['id']:o for o in view['state']['own_hand']}
            assert p['count'] == len(choice['Order']['cards']) == 2
            returns.append({'actor':d['actor'], 'candidates':sorted(objects[oid]['card'] for oid in p['candidates']),
                            'selected': [objects[oid]['card'] for oid in choice['Order']['cards']]})
        else: raise AssertionError('Unexpected resolution choice')
    return {'amass':amass,'returns':returns}


def check_diagnostics(record, native, engine):
    assert engine in ('xmage', 'forge')
    expected = choices(record)
    calls = native['amass_calls']
    assert all(c['targeting'] is False and c['selected'] in c['candidates'] for c in calls)
    assert [c for c in calls if len(c['candidates']) > 1] == expected['amass']
    # XMage automatically applies amass when there is only one Army. Forge
    # still calls its controller. Preserve both traces without inventing calls.
    if engine == 'xmage': assert len(calls) == len(expected['amass'])
    else:
        increases = 0
        last = 0
        for snapshot in projection(record)['resolutions']:
            now = sum(int(row.split('|')[3]) for row in snapshot['armies'])
            increases += max(0, now-last)
            last = now
        assert len(calls) == increases
    returned = native['brainstorm_returns']
    if not expected['returns']:
        assert returned == []
    else:
        assert len(expected['returns']) == 1 and len(returned) == 2
        request = expected['returns'][0]
        assert returned[0]['candidates'] == request['candidates']
        assert all(r['actor'] == request['actor'] for r in returned)
        assert [r['selected'] for r in returned] == request['selected']
        remaining = list(returned[0]['candidates']);remaining.remove(returned[0]['selected'])
        assert returned[1]['candidates'] == remaining
    return expected
