"""Dauthi boundary projection with permission-preserving end step and next upkeep."""
from dauthi_projection import projection as base_projection, state, check_diagnostics as base_diagnostics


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
    return result


def check_diagnostics(record, native, engine):
    assert set(native) == {'choice_ranges', 'empty_choice_callbacks'}
    expected = int(record['case']['name'] == 'dauthiBoundaryEmpty')
    assert native['empty_choice_callbacks'] == expected
    result = base_diagnostics(record, {'choice_ranges': native['choice_ranges']}, engine)
    return {**result, 'empty_choice_callbacks': expected}
