"""Strict intermediate contract for the two bounded original combat branches.

Native data comes from combat groups/predicates/damage events, Rust data from
snapshot strings bound to every ordinary replay checkpoint. No action input is
used as proof that an attack/block/damage actually happened.
"""
import hashlib
import json

METHODS = ('testAttackBattle', 'testAttackBattleBlock')
PROTECTOR = 'testCantAttackBattleYouProtect'
PIN = '688ee53a9a2dc4646bf0588cd900f2ab91ca45e8'
BATTLE = 'Invasion of Belenon@One'
BEAR = 'Grizzly Bears@One'
BLOCKER = 'Grizzly Bears@Two'


def require(ok, message):
    if not ok:
        raise ValueError(message)


def native_roles(row):
    return {o['id']: o['name'] + '@' + o['owner'] for o in row['battlefield']}


def rust_roles(snapshot):
    return {int(k): o['card'] + '@' + o['owner'] for k, o in snapshot['state']['objects'].items()}


def state_native(row):
    return dict(life=row['life'], defense=next(o['defense'] for o in row['battlefield'] if o['name']=='Invasion of Belenon'),
                battlefield=sorted(o['name']+'@'+o['owner'] for o in row['battlefield']),
                tapped=sorted((o['name']+'@'+o['owner'],o['tapped']) for o in row['battlefield']), graves=row['graveyards'])


def state_rust(snapshot):
    objects=list(snapshot['state']['objects'].values())
    return dict(life=snapshot['state']['life'],defense=next(o['counters']['Defense'] for o in objects if o['zone']=='Battlefield' and o['card']=='Invasion of Belenon'),
                battlefield=sorted(o['card']+'@'+o['owner'] for o in objects if o['zone']=='Battlefield'),
                tapped=sorted((o['card']+'@'+o['owner'],o['tapped']) for o in objects if o['zone']=='Battlefield'),
                graves=[sorted(o['card'] for o in objects if o['zone']=='Graveyard' and o['owner']==seat) for seat in ['One','Two']])


def native_combat(row, battle_id):
    roles=native_roles(row)
    battle=next(o for o in row['battlefield'] if o['name']=='Invasion of Belenon')
    require(battle['id']==battle_id and battle['controller']=='One' and battle['protector']=='Two','native destination identity/controller/protector')
    require(all(g['destination']==battle_id for g in row['groups'] if g['attackers']),'native exact destination identity')
    return sorted((roles[a],roles[g['destination']],g['defender'],tuple(sorted(roles[b] for b in g['blockers']))) for g in row['groups'] for a in g['attackers'])


def rust_combat(snapshot, battle_id):
    roles=rust_roles(snapshot)
    require(snapshot['battle_protectors'][str(battle_id)]=='Two','Rust protector')
    require(snapshot['state']['objects'][str(battle_id)]['controller']=='One','Rust battle controller')
    attacks=snapshot['turn']['combat']['attackers']
    for a in attacks.values():
        require(a['destination']=={'Object':battle_id},'Rust exact destination identity')
    return sorted((roles[int(k)],roles[a['destination']['Object']],a['defending_player'],tuple(sorted(roles[b] for b in a['blockers']))) for k,a in attacks.items())


def compare_intermediate(record, trace, native):
    method=record['case']['source']['method']
    require(method in METHODS and native['original_method']==method,'original method')
    require(record['schema']==42 and record['case']['source']['revision']==PIN,'replay schema/pin')
    require(trace['replay_verified'] is True and trace['engine_source_hash']==record['engine_source_hash'] and trace['content_hash']==record['content_hash'],'replay verification/source/content binding')
    require(native['original_assertions_passed'] is True and not native.get('strict_failure'),'original did not pass')
    raw=trace['snapshots']; checkpoints=record['checkpoints']
    require(len(raw)==len(checkpoints)==len(record['case']['decisions'])+1,'complete executed checkpoint trace')
    for s,c in zip(raw,checkpoints):
        require(hashlib.sha256(s.encode()).hexdigest()==c['state_hash'],'snapshot/replay hash mismatch')
        # Each public view must independently describe the same public combat/state.
        snapshots=json.loads(s)
        for view in c['observations']:
            require(view['turn']['combat']==snapshots['turn']['combat'],'public combat observation mismatch')
            require(view['state']['life']==snapshots['state']['life'],'public life mismatch')
            for battle in view.get('battles',[]):
                require(battle['protector']==snapshots['battle_protectors'][str(battle['object'])],'public protector mismatch')
            objects=snapshots['state']['objects']
            public=[o for o in objects.values() if o['zone'] not in ('Hand','Library')]
            fields=('id','card','owner','controller','zone','tapped')
            projection=lambda o: (tuple(o[k] for k in fields),o.get('counters',{}))
            require([projection(o) for o in view['state']['public_objects']]==[projection(o) for o in public],'public object/counter observation mismatch')
            for creature in view['creatures']:
                require(creature['damage']==snapshots.get('damage',{}).get(str(creature['object']),0),'public marked damage mismatch')
    snapshots=list(map(json.loads,raw))
    def rust_phase(step,pending,has_attack):
        return next((i,s) for i,s in enumerate(snapshots) if s['turn']['step']==step and s['turn']['pending']==pending and bool(s['turn']['combat']['attackers'])==has_attack)
    rph={
        'pre_attack':rust_phase('DeclareAttackers','Attackers',False),
        'post_attack':rust_phase('DeclareAttackers',None,True),
        'pre_block':rust_phase('DeclareBlockers','Blockers',True),
        'post_block':rust_phase('DeclareBlockers',None,True),
        'pre_damage':rust_phase('CombatDamage',{'Damage':'One'},True),
        'assigned_active':rust_phase('CombatDamage',{'Damage':'Two'},True),
        'post_sba':next((i,s) for i,s in enumerate(snapshots) if s['turn']['step']=='CombatDamage' and s['turn']['pending'] is None),
    }
    rows=native['checkpoints']
    def phase(name):return next((i,row) for i,row in enumerate(rows) if row['phase']==name and row['turn']==1)
    nph={p:phase(p) for p in ['pre_attack','post_attack','pre_block','post_block','pre_damage','pre_sba']}
    nph['post_sba']=next((i,row) for i,row in enumerate(rows) if i>nph['pre_sba'][0] and row['phase']=='priority' and row['turn']==1 and row['step']=='Combat Damage')
    for p in ('pre_attack','post_attack','pre_block','post_block','pre_damage','pre_sba','post_sba'):
        expected_step='Declare Attackers' if 'attack' in p else 'Declare Blockers' if 'block' in p else 'Combat Damage'
        require(nph[p][1]['step']==expected_step,'native phase/step boundary mismatch')
    require(rows[-1]['turn']==1 and rows[-1]['step']=='End Turn','native original did not reach its stopping boundary')
    require([v[0] for v in nph.values()]==sorted(v[0] for v in nph.values()),'native phase order')
    require([v[0] for v in rph.values()]==sorted(v[0] for v in rph.values()),'Rust phase order')
    nid=next(o['id'] for o in nph['pre_attack'][1]['battlefield'] if o['name']=='Invasion of Belenon')
    rid=next(int(k) for k,o in rph['pre_attack'][1]['state']['objects'].items() if o['card']=='Invasion of Belenon' and o['zone']=='Battlefield')
    blocked=method.endswith('Block')
    for p in ['pre_attack','post_attack','pre_block','post_block','pre_damage']:
        expected=[] if p=='pre_attack' else [(BEAR,BATTLE,'Two',(BLOCKER,) if blocked and p in ('post_block','pre_damage') else ())]
        require(native_combat(nph[p][1],nid)==rust_combat(rph[p][1],rid)==expected,p+' executed combat differs')
        state=state_native(nph[p][1])
        require(state==state_rust(rph[p][1]),p+' public state differs')
        require(state['life']==[20,20] and state['defense']==5 and state['graves']==[[],[]],p+' independent pre-damage state')
        require(all(o['damage']==0 for o in nph[p][1]['battlefield']),'premature native marked damage')
        require(not any(rph[p][1].get('damage',{}).values()),'premature Rust marked damage')
        if p!='pre_attack':
            require((BEAR,True) in state['tapped'],p+' attacker was not tapped')
    ar=nph['pre_attack'][1]; aroles=native_roles(ar)
    native_attacks=sorted((aroles[p['attacker']],aroles[p['destination']]) for p in ar['attack_legality'] if p['allowed'])
    ai,astate=rph['pre_attack']; ap=checkpoints[ai]['turn_prompt']['Attackers']; aroles=rust_roles(astate)
    rust_attacks=sorted((aroles[a],aroles[d['Object']]) for a in ap['candidates'] for d in ap['destinations'] if 'Object' in d)
    require(ap['actor']=='One' and native_attacks==rust_attacks==[(BEAR,BATTLE)],'permanent attack candidate set differs')
    nr=nph['pre_block'][1]; ns=native_roles(nr)
    native_pairs=sorted((ns[p['blocker']],ns[p['attacker']]) for p in nr['legal_blocks'])
    ri,rs=rph['pre_block']; roles=rust_roles(rs)
    prompt=checkpoints[ri]['turn_prompt']['Blockers']
    rust_pairs=sorted((roles[p['blocker']],roles[p['attacker']]) for p in prompt['legal_pairs'])
    require(prompt['actor']=='Two' and native_pairs==rust_pairs==([(BLOCKER,BEAR)] if blocked else []),'protector legal blocker set differs')
    # Real accepted active assignment comes from pending combat state, not decisions.
    assigned=rph['assigned_active'][1]['turn']['combat']['pending_damage']
    roles=rust_roles(rph['assigned_active'][1])
    actual=[(roles[a['source']],roles[d['recipient']['Object']],d['amount']) for a in assigned for d in a['damage']]
    expected=[(BEAR,BLOCKER if blocked else BATTLE,2)]
    require(actual==expected,'accepted active damage differs')
    bi,_=rph['assigned_active']; bp=checkpoints[bi]['turn_prompt']['CombatDamage']
    defending=[(roles[a['source']],roles[a['recipients'][0]['Object']],a['power']) for a in bp['sources']]
    require(all(len(a['recipients'])==1 for a in bp['sources']),'unbounded defending damage choice')
    expected_def=[(BLOCKER,BEAR,2)] if blocked else []
    require(bp['actor']=='Two' and defending==expected_def,'defending damage prompt differs')
    events=[]
    for row in rows[nph['pre_damage'][0]:nph['pre_sba'][0]+1]:
        if row['phase']=='damage_event':
            roles=native_roles(row);d=row['damage'];events.append((roles[d['source']],roles[d['recipient']],d['amount']))
    require(sorted(events)==sorted(expected+expected_def),'actual native damage events differ')
    pre=nph['pre_sba'][1]
    require(pre['life']==[20,20],'pre-SBA player damage/redirection')
    if blocked:
        bears=[o for o in pre['battlefield'] if o['name']=='Grizzly Bears']
        require(len(bears)==2 and all(o['damage']==2 for o in bears),'native simultaneous marked damage before SBA')
    after=state_native(nph['post_sba'][1])
    require(after==state_rust(rph['post_sba'][1]),'post-damage/SBA state differs')
    require(state_native(rows[-1])==after,'native final state changed after combat/SBA')
    require(after['life']==[20,20] and after['defense']==(5 if blocked else 3),'post-SBA life/defense expectation')
    require(after['graves']==([['Grizzly Bears'],['Grizzly Bears']] if blocked else [[],[]]),'post-SBA graveyard expectation')
    require(not blocked or not any(role.startswith('Grizzly Bears@') for role in after['battlefield']),'lethal creatures survived SBA')
    require(state_native(pre)['defense']==(5 if blocked else 3),'native pre-SBA defense')
    return {'method':method,'compared_phases':list(rph),'actual_damage_events':events,'qualified_cards':0}


def protector_discrepancy(native):
    require(native['original_method']==PROTECTOR and native['original_assertions_passed'] is True,'protector original did not complete its assertions')
    require(not native.get('strict_failure'),'unexpected strict failure')
    rows=native['checkpoints'];pre=next(r for r in rows if r['phase']=='pre_attack' and r['turn']==2)
    rejected=next(r for r in rows if r['phase']=='post_attack' and r['turn']==2)
    roles=native_roles(pre);bid=next(k for k,v in roles.items() if v==BATTLE)
    aid=next(k for k,v in roles.items() if v==BLOCKER)
    battle=next(o for o in pre['battlefield'] if o['id']==bid)
    require(battle['controller']=='One' and battle['protector']=='Two','protector discrepancy state')
    require(any(p==dict(attacker=aid,destination=bid,allowed=False,attacker_can_attack=True,destination_in_defenders=False) for p in pre['attack_legality']),'missing engine destination rejection predicate')
    require(not rejected['groups'] and next(o for o in rejected['battlefield'] if o['id']==aid)['tapped'] is False,'illegal attack mutated combat/tap state')
    require(state_native(pre)==state_native(rejected) and battle['defense']==5,'illegal attack mutated public state')
    final=rows[-1]
    require(final['turn']==2 and final['step']=='End Turn' and state_native(final)==state_native(pre) and state_native(final)['life']==[20,20] and state_native(final)['defense']==5,'protector original final state')
    return {'method':PROTECTOR,'disposition':'source-backed illegal-script silent-rejection discrepancy; native original assertions passed but rejected declaration was consumed by helper','original_credit':False,'qualified_cards':0}
