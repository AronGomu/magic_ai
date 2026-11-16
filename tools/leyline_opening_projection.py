"""Compare opening choices and final public/own-hand state, not shuffle entropy.

Seven-card fixtures preserve hand composition across native shuffles. Physical
copy order and hidden library identities are excluded; their sizes are compared.
Mulligan callbacks are compared per player because native scheduling differs.
Opening placement order remains significant. Native raw traces are retained.
"""
import copy

PLAYERS = ('One', 'Two')


def projection(record):
    final = record['checkpoints'][-1]['observations'][0]
    assert final['opening'] is None and final['progress'] == 'Active'
    result = {'scenario': record['case']['name'],
              'starting_player': final['turn']['active'],
              'stack_size': len(final['stack']), 'players': [],
              'opening_choices': [], 'bottom_choices': [],
              'mulligan_choices': {p: [] for p in PLAYERS}}
    for seat, actor in enumerate(PLAYERS):
        view = record['checkpoints'][-1]['observations'][seat]
        objects = [o for o in view['state']['public_objects'] if o['owner'] == actor]
        result['players'].append({
            'life': view['state']['life'][seat],
            'hand': sorted(o['card'] for o in view['state']['own_hand']),
            'library_size': view['state']['library_sizes'][seat],
            'graveyard': sorted(o['card'] for o in objects if o['zone'] == 'Graveyard'),
            'exile': sorted(o['card'] for o in objects if o['zone'] == 'Exile'),
            'battlefield': sorted(o['card'] + '|' + str(o['tapped']).lower() for o in objects if o['zone'] == 'Battlefield'),
            'mana': view['mana'][seat],
        })
    opening = {}
    for cp, decision in zip(record['checkpoints'], record['case']['decisions']):
        actor, action = decision['actor'], decision['action']
        kind, detail = next(iter(cp['opening_prompt'].items()))
        assert detail['actor'] == actor and list(action) == [kind]
        view = cp['observations'][PLAYERS.index(actor)]
        cards = {o['id']: o['card'] for o in view['state']['own_hand']}
        if kind == 'Mulligan':
            result['mulligan_choices'][actor].append({'take': action[kind]['take'], 'hand': sorted(cards.values())})
        elif kind == 'Bottom':
            selected = action[kind]['cards']
            assert len(set(selected)) == len(selected) == detail['count']
            result['bottom_choices'].append({'actor': actor, 'candidates': sorted(cards.values()),
                                             'selected': sorted(cards[oid] for oid in selected)})
        else:
            assert kind == 'BeginOnBattlefield' and all(view['opening']['kept'])
            candidates = detail['candidates']
            if actor not in opening:
                opening[actor] = {'actor': actor, 'candidates': sorted(cards[oid] for oid in candidates), 'selected': []}
                result['opening_choices'].append(opening[actor])
            selected = action[kind]['card']
            if selected is not None:
                assert selected in candidates
                opening[actor]['selected'].append(cards[selected])
    for row in result['opening_choices']:
        row['selected'].sort()
    return result


def native_projection(native):
    """Exclude hidden library identities explicitly, retaining the original file."""
    result = copy.deepcopy(native['projection'])
    for player in result['players']:
        player['library_size'] = len(player.pop('library'))
    return result


def check_diagnostics(record, native, engine):
    assert engine in ('xmage', 'forge')
    choices = projection(record)['opening_choices']
    key = 'opening_asks' if engine == 'xmage' else 'opening_menus'
    count = sum(len(c['candidates']) for c in choices) if engine == 'xmage' else len(choices)
    assert native == {'native_start_completed': True, key: count}
    return native
