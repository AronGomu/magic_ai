"""Shared Surgical cast/resolution projections and separate private-search expectations."""
from compare_damage_scenarios import normalize


def projection(record):
    def state(index):
        checkpoint = record['checkpoints'][index]
        value = normalize(record, 'control', index)
        value.pop('scenario')
        view = checkpoint['observations'][0]
        value['mana'] = view['mana']
        value['named_permanents'] = sorted(
            o['card'] + '|' + o['chosen_name'] + '|' + o['owner'] + '|' + o['controller']
            for o in view['state']['public_objects'] if o['zone'] == 'Battlefield' and o.get('chosen_name'))
        return value

    result = {'scenario': record['case']['name'], **state(len(record['checkpoints']) - 1),
              'casts': [], 'resolutions': [], 'targets': []}
    for index, decision in enumerate(record['case']['decisions']):
        before, after = record['checkpoints'][index:index + 2]
        action = decision['action']
        if len(after['observations'][0]['stack']) < len(before['observations'][0]['stack']):
            result['resolutions'].append(state(index + 1))
        if not isinstance(action, dict):
            continue
        kind = next((k for k in action if k.startswith('Cast')), None)
        if kind is None:
            continue
        result['casts'].append(state(index + 1))
        cast = action[kind]
        if 'target' not in cast:
            continue
        actor = decision['actor']
        view = before['observations'][0 if actor == 'One' else 1]
        objects = {o['id']: o for o in view['state']['public_objects'] + view['state']['own_hand']}
        def label(oid):
            return objects[oid]['card'] + '|' + objects[oid]['owner']
        prompt = next(p for p in before['cast_prompts'] if p['spell'] == cast['spell'])
        result['targets'].append({'actor': actor, 'spell': objects[cast['spell']]['card'],
                                 'candidates': sorted(label(t['Object']) for t in prompt['targets']),
                                 'selected': label(cast['target']['Object'])})
    progress = record['checkpoints'][-1]['observations'][0]['progress']
    result['outcome'] = 'Winner:' + progress['Winner'] if isinstance(progress, dict) else progress
    return result


def search_expectations(record):
    """Expected player choices, not fabricated engine events or a shuffle-count projection."""
    result = []
    for index, decision in enumerate(record['case']['decisions']):
        action = decision['action']
        if not isinstance(action, dict):
            continue
        choice = action.get('Resolve', {}).get('choice', {}).get('ExileNamed')
        if choice is None:
            continue
        prompt = record['checkpoints'][index]['resolution_prompt']['SearchNameAndExile']
        objects = {o['id']: o for o in prompt['cards']}
        def labels(ids):
            return sorted(objects[i]['card'] + '|' + objects[i]['owner'] for i in ids)
        zones = {}
        for zone in ('Graveyard', 'Hand', 'Library'):
            in_zone = {i for i, o in objects.items() if o['zone'] == zone}
            zones[zone] = {'visible': labels(in_zone),
                           'candidates': labels(in_zone.intersection(prompt['candidates'])),
                           'selected': labels(in_zone.intersection(choice['cards']))}
        result.append({'actor': prompt['actor'], 'owner': prompt['player'], 'name': prompt['name'], 'zones': zones})
    return result
