"""Devour candidates, committed choices, entry counters and death-trigger traces.

Compare initial/cast/completed-resolution/final public state, including controller
and stack order. Physical identities and every priority boundary are not equated.
"""
from supplier_projection import state as base_state, labels


def state(record, index):
    result = base_state(record, index)
    view = record['checkpoints'][index]['observations'][0]
    assert view['state']['public_objects'] == record['checkpoints'][index]['observations'][1]['state']['public_objects']
    result['plus_one_counters'] = sorted(o['card']+'|'+o['owner']+'|'+str(o['counters']['PlusOnePlusOne'])
        for o in view['state']['public_objects'] if o['zone'] == 'Battlefield' and o.get('counters', {}).get('PlusOnePlusOne', 0))
    result['turn'] = {k:view['turn'][k] for k in ('number','active','step')}
    return result


def projection(record):
    result = {'scenario':record['case']['name'], **state(record,len(record['checkpoints'])-1),
              'initial':state(record,0), 'casts':[], 'resolutions':[], 'choices':[], 'targets':[], 'outcome':'Active'}
    passes = 0
    resolving = False
    for i,decision in enumerate(record['case']['decisions']):
        before,after = record['checkpoints'][i:i+2]
        action,actor = decision['action'],decision['actor']
        if action == 'Pass':
            passes += 1
            if passes == 2:
                assert not resolving
                resolving = bool(before['observations'][0]['stack'])
                passes = 0
        else:
            passes = 0
            assert isinstance(action,dict) and len(action)==1
            kind = next(iter(action))
            assert kind in ('Cast','CastCreature','TapLand','OrderTriggers','Resolve','ChooseReplacement')
            if kind.startswith('Cast'):
                result['casts'].append(state(record,i+1))
                spec = action[kind]
                if 'target' in spec:
                    names,objects = labels(before,actor)
                    def label(t):
                        return 'Player:'+t['Player'] if 'Player' in t else names[t['Object']]
                    prompt = next(p for p in before['cast_prompts'] if p['spell']==spec['spell'])
                    result['targets'].append({'actor':actor,'source':objects[spec['spell']]['card'],
                        'candidates':sorted(label(t) for t in prompt['targets']),'selected':label(spec['target'])})
            elif kind == 'Resolve':
                prompt = before['resolution_prompt']['Devour']
                assert prompt['actor']==actor and resolving
                names,_ = labels(before,actor)
                selected = action[kind]['choice']['Devour']['creatures']
                assert len(selected)==len(set(selected)) and set(selected)<=set(prompt['candidates'])
                result['choices'].append({'actor':actor,'source':prompt['card'],'targeting':False,
                    'candidates':sorted(names[o] for o in prompt['candidates']), 'selected':sorted(names[o] for o in selected)})
        if resolving and not any(after.get(k) for k in ('replacement_prompt','resolution_prompt','trigger_prompt','trigger_target_prompt')):
            result['resolutions'].append(state(record,i+1))
            resolving = False
    assert not resolving and passes==0
    assert record['checkpoints'][-1]['observations'][0]['progress']=='Active'
    return result


def check_diagnostics(record,native,engine):
    assert engine in ('xmage','forge')
    assert set(native)==({'initial_libraries','replacement_calls','entry_replacements'} if engine=='forge' else {'initial_libraries','replacement_calls'})
    assert native['initial_libraries']==[[],[]]
    expected=[]
    for cp,decision in zip(record['checkpoints'],record['case']['decisions']):
        action=decision['action']
        if isinstance(action,dict) and 'ChooseReplacement' in action:
            names,_=labels(cp,decision['actor'])
            expected.append({'actor':decision['actor'],'candidates':sorted(names[e['id']['source']] for e in cp['replacement_prompt']['effects']),
                             'selected':names[action['ChooseReplacement']['effect']['source']]})
    if engine=='forge' and record['case']['name']=='devourExiled':
        expected=[{'actor':'One','candidates':['Leyline of the Void|Two'],'selected':'Leyline of the Void|Two'} for _ in range(2)]
    assert native['replacement_calls']==expected,(record['case']['name'],engine,native['replacement_calls'],expected)
    if engine=='forge':
        actor='Two' if record['case']['name']=='devourFlash' else 'One'
        entry=[] if record['case']['name']=='zulaportDies' else [{'actor':actor,'candidates':['Gluttonous Slime|'+actor],'selected':'Gluttonous Slime|'+actor}]
        assert native['entry_replacements']==entry
    return native
