"""Dauthi readiness at actual priority decisions and turn boundaries."""
from dauthi_replacement_projection import projection as base_projection
from dauthi_projection import state


def projection(record):
    result = base_projection(record)
    result['phase_anchors'] = []
    anchored = set()
    for index, checkpoint in enumerate(record['checkpoints']):
        turn = checkpoint['observations'][0]['turn']
        key = (turn['number'], turn['step'])
        if key[1] in ('PrecombatMain', 'PostcombatMain', 'End', 'Upkeep') and key not in anchored:
            anchored.add(key)
            result['phase_anchors'].append(state(record, index))
    result['readiness'] = []
    checked = set()
    for cp in record['checkpoints']:
        view = cp['observations'][0]
        if cp.get('priority_prompt') is None or view['stack']:
            continue
        turn = view['turn']
        if turn['step'] not in ('PrecombatMain', 'PostcombatMain', 'Upkeep'):
            continue
        actor = view['state']['priority']
        for card in view['state']['public_objects']:
            if card['card'] != 'Dauthi Voidwalker' or card['zone'] != 'Battlefield' or card['controller'] != actor:
                continue
            key = (turn['number'], turn['step'], actor)
            if key in checked:
                continue
            checked.add(key)
            available = any(p['source'] == card['id'] and p['actor'] == actor for p in cp.get('sacrifice_activation_prompts', []))
            result['readiness'].append({'turn': {k: turn[k] for k in ('number','active','step')},
                                        'actor': actor, 'source': card['card']+'|'+card['owner'],
                                        'tapped': card['tapped'], 'available': available})
    return result


def check_diagnostics(record, native, engine):
    assert engine in ('xmage', 'forge')
    assert set(native) == {'choice_ranges', 'empty_choice_callbacks'}
    assert native['choice_ranges'] == []
    expected = int(record['case']['name'] != 'dauthiReadyTapped')
    assert native['empty_choice_callbacks'] == expected
    return {'choice_ranges': [], 'empty_choice_callbacks': expected}
