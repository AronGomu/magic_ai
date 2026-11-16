"""Mill casts, complete resolutions, final states and explicit optional returns.

The projection retains multiplicities, stack/controller order, library sizes,
public void counters and native initial library order. Physical identifiers and
all priority scheduling are outside this shared projection.
"""
from supplier_projection import state as base_state, labels


def state(record, index):
    result = base_state(record, index)
    view = record['checkpoints'][index]['observations'][0]
    result['void_counters'] = sorted(o['card']+'|'+o['owner']+'|'+o['zone']+'|'+str(o['counters']['Void'])
                                     for o in view['state']['public_objects'] if o.get('counters', {}).get('Void', 0))
    result['turn'] = {k: view['turn'][k] for k in ('number', 'active', 'step')}
    return result


def projection(record):
    result = {'scenario': record['case']['name'], **state(record, len(record['checkpoints'])-1),
              'initial': state(record, 0), 'casts': [], 'resolutions': [], 'choices': [], 'outcome': 'Active'}
    passes = 0
    resolving = False
    for i, decision in enumerate(record['case']['decisions']):
        before, after = record['checkpoints'][i:i+2]
        action, actor = decision['action'], decision['actor']
        if action == 'Pass':
            passes += 1
            if passes == 2:
                assert not resolving
                resolving = bool(before['observations'][0]['stack'])
                passes = 0
        else:
            passes = 0
            assert isinstance(action, dict) and len(action) == 1
            kind = next(iter(action))
            assert kind in ('CastCreature', 'TapLand', 'OrderTriggers', 'Resolve', 'DeclareAttackers')
            if kind == 'CastCreature':
                result['casts'].append(state(record, i+1))
            elif kind == 'Resolve':
                prompt = before['resolution_prompt']['ReturnSourceToHand']
                assert prompt['actor'] == actor and resolving
                names, objects = labels(before, actor)
                source = prompt['source']
                assert source in objects and objects[source]['zone'] == 'Graveyard'
                selected = action[kind]['choice']['ReturnSourceToHand']['return_card']
                assert type(selected) is bool
                result['choices'].append({'actor': actor, 'source': names[source],
                                          'source_zone': 'Graveyard', 'return_card': selected})
        if resolving and not any(after.get(k) for k in ('replacement_prompt', 'resolution_prompt', 'trigger_prompt', 'trigger_target_prompt')):
            result['resolutions'].append(state(record, i+1))
            resolving = False
    assert not resolving and passes == 0
    assert record['checkpoints'][-1]['observations'][0]['progress'] == 'Active'
    return result


def check_diagnostics(record, native, engine):
    assert engine in ('xmage', 'forge')
    assert set(native) == ({'initial_libraries', 'replacement_calls', 'deferred_setup_cards'} if engine == 'xmage' else {'initial_libraries', 'replacement_calls'})
    if engine == 'xmage':
        assert native['deferred_setup_cards'] == (['Witch Hunt|One'] if record['case']['name'] == 'glowingMillNoGain' else [])
    libraries = [[o['card'] for o in record['case']['setup']['objects'] if o['owner'] == actor and o['zone'] == 'Library'] for actor in ('One', 'Two')]
    assert native['initial_libraries'] == libraries
    expected = []
    name = record['case']['name']
    if engine == 'forge' and name in ('glowingMillVoid', 'radroachMillExiled'):
        source = 'Dauthi Voidwalker|One' if name == 'glowingMillVoid' else 'Leyline of the Void|One'
        expected = [{'actor': 'Two', 'candidates': [source], 'selected': source} for _ in range(3)]
    assert native['replacement_calls'] == expected, (name, engine, native['replacement_calls'], expected)
    return {'initial_libraries': libraries, 'replacement_calls': expected, 'deferred_setup_cards': native.get('deferred_setup_cards', [])}
