"""Shared radiation checkpoints: combat/phase triggers, resolutions and Stifle targets.

Player counters, life, zones, library sizes, mana, ownership/control and phase are
compared. Helper-object identities and every priority boundary are outside scope.
"""
from compare_damage_scenarios import normalize

ANCHORS = {'PrecombatMain','BeginningCombat','EndCombat','End','Upkeep','Draw'}


def labels(cp, actor):
    view = cp['observations'][0 if actor == 'One' else 1]
    objects = {o['id']:o for o in view['state']['public_objects'] + view['state']['own_hand']}
    result = {oid:o['card']+'|'+o['owner'] for oid,o in objects.items()}
    for item in view['stack']:
        kind = item['kind']
        ability = isinstance(kind,dict) and any(k in kind for k in ('PlayerTrigger','TriggeredAbility','TargetedTrigger'))
        if ability:
            spec = next(iter(kind.values()))
            card = spec['ability'] if 'PlayerTrigger' in kind else spec['source_card']
        else:
            card = objects[item['object']]['card']
        result[item['object']] = card+'|'+item['controller']+'|'+('trigger' if ability else 'spell')
    return result, objects


def state(record,index):
    cp = record['checkpoints'][index]
    view = cp['observations'][0]
    result = normalize(record,'control',index)
    result.pop('scenario')
    names,_ = labels(cp,'One')
    result['stack'] = [names[t['object']] for t in reversed(view['stack'])]
    result['mana'] = view['mana']
    counters = view['state'].get('player_counters',[{},{}])
    assert counters == cp['observations'][1]['state'].get('player_counters',[{},{}])
    result['rad_counters'] = [c.get('Rad',0) for c in counters]
    result['void_counters'] = sorted(o['card']+'|'+o['owner']+'|'+o['zone']+'|'+str(o['counters']['Void']) for o in view['state']['public_objects'] if o.get('counters',{}).get('Void',0))
    result['turn'] = {k:view['turn'][k] for k in ('number','active','step')}
    return result


def projection(record):
    result = {'scenario':record['case']['name'],**state(record,len(record['checkpoints'])-1),
              'initial':state(record,0),'casts':[],'resolutions':[],'targets':[],'triggers':[],'phase_anchors':[],'outcome':'Active'}
    seen_triggers, anchored = set(),set()
    for i,cp in enumerate(record['checkpoints']):
        if cp.get('trigger_prompt') or cp.get('trigger_target_prompt'):
            continue
        view=cp['observations'][0]
        key=(view['turn']['number'],view['turn']['step'])
        if key[1] in ANCHORS and key not in anchored:
            anchored.add(key);result['phase_anchors'].append(state(record,i))
        current={t['object'] for t in view['stack'] if isinstance(t['kind'],dict) and any(k in t['kind'] for k in ('PlayerTrigger','TriggeredAbility','TargetedTrigger'))}
        if current-seen_triggers:
            result['triggers'].append(state(record,i));seen_triggers |= current
    passes,resolving=0,False
    for i,d in enumerate(record['case']['decisions']):
        before,after=record['checkpoints'][i:i+2]
        action=d['action']
        if action=='Pass':
            passes+=1
            if passes==2:
                assert not resolving
                resolving=bool(before['observations'][0]['stack']);passes=0
        else:
            passes=0
            assert isinstance(action,dict) and len(action)==1
            kind=next(iter(action))
            assert kind in ('DeclareAttackers','DeclareBlockers','AssignCombatDamage','ChooseTriggerTarget','OrderTriggers','TapLand','Cast')
            if kind=='Cast':
                result['casts'].append(state(record,i+1))
                names,objects=labels(before,d['actor']);spec=action[kind]
                prompt=next(p for p in before['cast_prompts'] if p['spell']==spec['spell'])
                result['targets'].append({'actor':d['actor'],'source':objects[spec['spell']]['card'],
                    'candidates':sorted(names[t['Object']] for t in prompt['targets']),'selected':names[spec['target']['Object']]})
        if resolving and not any(after.get(k) for k in ('replacement_prompt','resolution_prompt','trigger_prompt','trigger_target_prompt')):
            result['resolutions'].append(state(record,i+1));resolving=False
    assert not resolving and passes==0
    assert record['checkpoints'][-1]['observations'][0]['progress']=='Active'
    return result


def check_diagnostics(record,native,engine):
    assert set(native)==({'initial_libraries','replacement_calls','deferred_setup_cards'} if engine=='xmage' else {'initial_libraries','replacement_calls'})
    libraries=[[o['card'] for o in record['case']['setup']['objects'] if o['owner']==p and o['zone']=='Library'] for p in ('One','Two')]
    assert native['initial_libraries']==libraries
    calls=[]
    if engine=='forge' and record['case']['name']=='radiationExiled':
        calls=[{'actor':'Two','candidates':['Leyline of the Void|One'],'selected':'Leyline of the Void|One'} for _ in range(4)]
    assert native['replacement_calls']==calls
    if engine=='xmage':
        assert native['deferred_setup_cards']==(['Witch Hunt|One'] if record['case']['name']=='radiationNoGain' else [])
    return native
