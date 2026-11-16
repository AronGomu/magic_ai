#!/usr/bin/env python3
"""Compare supported state projections in Rust, XMage and Forge.
This does not certify intermediate legal choices or complete games.
"""
import hashlib
import json
import subprocess
import tempfile
import xml.etree.ElementTree as ET
from pathlib import Path

from normalize_oracle import atomic_json

ROOT = Path(__file__).resolve().parents[1]
ENGINES = {
    'xmage': 'org.mage.test.magicai.MagicAiDamageAdapterTest',
    'forge': 'forge.ai.simulation.MagicAiDamageAdapterTest',
}
SCOPE = 'Final life, hand, graveyard, battlefield/tapped status, creature power/toughness/damage and stack size only'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def validate_variant(family, variant):
    if variant is not None and (family != 'replicate' or variant != 'authoritative-zones'):
        raise ValueError('The authoritative-zones variant applies only to replicate')


def reference_results(root, engine, inputs, family='damage', variant=None):
    """Validate the complete evidence chain before using any reference output."""
    if family not in ('damage', 'combat', 'counter', 'fetch', 'lands', 'removal', 'daze', 'force', 'surveil', 'channeler', 'heat', 'bauble', 'lessons', 'cutter', 'talent', 'cantrips', 'negation', 'modals', 'control', 'price', 'divided', 'replicate', 'karakas', 'flash', 'entry', 'beanstalk', 'mana', 'thoughtseize', 'flute', 'revolt', 'surgical'):
        raise ValueError('Unknown scenario family')
    validate_variant(family, variant)
    base = root / 'artifacts/differential'
    directory = (base if family == 'damage' else base / family) / engine
    adapter_name = {'damage': 'MagicAiDamageAdapterTest', 'combat': 'MagicAiCombatAdapterTest', 'counter': 'MagicAiCounterAdapterTest', 'fetch': 'MagicAiFetchAdapterTest', 'lands': 'MagicAiLandAdapterTest', 'removal': 'MagicAiRemovalAdapterTest', 'daze': 'MagicAiDazeAdapterTest', 'force': 'MagicAiForceAdapterTest', 'surveil': 'MagicAiSurveilAdapterTest', 'channeler': 'MagicAiChannelerAdapterTest', 'heat': 'MagicAiHeatAdapterTest', 'bauble': 'MagicAiBaubleAdapterTest', 'lessons': 'MagicAiLessonAdapterTest', 'cutter': 'MagicAiCutterAdapterTest', 'talent': 'MagicAiTalentAdapterTest', 'cantrips': 'MagicAiCantripAdapterTest', 'negation': 'MagicAiNegationAdapterTest', 'modals': 'MagicAiModalAdapterTest', 'control': 'MagicAiControlAdapterTest', 'price': 'MagicAiPriceAdapterTest', 'divided': 'MagicAiDividedAdapterTest', 'replicate': 'MagicAiReplicateAdapterTest', 'karakas': 'MagicAiKarakasAdapterTest', 'flash': 'MagicAiFlashAdapterTest', 'entry': 'MagicAiEntryAdapterTest', 'beanstalk': 'MagicAiBeanstalkAdapterTest', 'mana': 'MagicAiManaAdapterTest', 'thoughtseize': 'MagicAiThoughtseizeAdapterTest', 'flute': 'MagicAiFluteAdapterTest', 'revolt': 'MagicAiRevoltAdapterTest', 'surgical': 'MagicAiSurgicalAdapterTest'}[family]
    if variant and engine == 'xmage':
        directory = base / family / variant / engine
        adapter_name = 'MagicAiReplicateZonesAdapterTest'
    receipt_path = directory / 'receipt.json'
    receipt = json.loads(receipt_path.read_text())
    pin = json.loads((root / 'data/reference-engines.json').read_text())[engine]['revision']
    expected_junit = {'tests': len(inputs), 'failures': 0, 'errors': 0, 'skipped': 0}
    if not inputs or receipt['exit_code'] != 0:
        raise ValueError(f'{engine}: incomplete or failed adapter execution')
    if receipt['revision'] != pin:
        raise ValueError(f'{engine}: stale reference revision')
    if receipt['adapter_sha256'] != sha(root / 'tools/adapters' / engine / (adapter_name + '.java')):
        raise ValueError(f'{engine}: stale adapter evidence')
    if receipt['inputs'] != inputs:
        raise ValueError(f'{engine}: stale scenario input evidence')
    if receipt.get('junit') != expected_junit:
        raise ValueError(f'{engine}: incomplete or failed adapter execution')
    if set(receipt['results']) != set(inputs):
        raise ValueError(f'{engine}: incomplete output evidence')
    suffix = '' if family == 'damage' else '-' + family
    if variant and engine == 'xmage':
        suffix += '-' + variant
    log = root / 'artifacts/reference-tests' / f'{engine}{suffix}-adapter.log'
    suite_name = ENGINES[engine].replace('MagicAiDamageAdapterTest', adapter_name)
    report = root / 'artifacts/reference-tests' / f'TEST-{suite_name}.xml'
    if receipt['log_sha256'] != sha(log) or receipt['report_sha256'] != sha(report):
        raise ValueError(f'{engine}: corrupt execution evidence')
    suite = ET.fromstring(report.read_bytes())
    if {key: int(suite.attrib[key]) for key in expected_junit} != expected_junit:
        raise ValueError(f'{engine}: inconsistent test report')
    results = {}
    for name in inputs:
        path = directory / name
        if receipt['results'][name] != sha(path):
            raise ValueError(f'{engine}: corrupt output evidence: {name}')
        results[name] = json.loads(path.read_text())
    return results, sha(receipt_path)


def normalize_karakas(record, checkpoint_index):
    def projection(index):
        checkpoint = record['checkpoints'][index]
        result = normalize(record, 'control', index)
        result.pop('scenario')
        result['mana'] = checkpoint['observations'][0]['mana']
        return result
    def label(checkpoint, object_id):
        obj = next(o for o in checkpoint['observations'][0]['state']['public_objects'] if o['id'] == object_id)
        return obj['card'] + '|' + obj['owner'] + '|' + obj['controller']
    if checkpoint_index != -1:
        return {'scenario': record['case']['name'], **projection(checkpoint_index)}
    result = {'scenario': record['case']['name'], **projection(len(record['checkpoints']) - 1),
              'after_activation': None, 'activation_requests': [], 'legend_requests': []}
    for i, decision in enumerate(record['case']['decisions']):
        action = decision['action']
        if not isinstance(action, dict):
            continue
        checkpoint = record['checkpoints'][i]
        if 'ActivateLand' in action:
            activation = action['ActivateLand']
            source = next(o['card'] for o in checkpoint['observations'][0]['state']['public_objects'] if o['id'] == activation['source'])
            prompt = next(p for p in checkpoint['activation_prompts'] if p['source'] == activation['source'])
            result['activation_requests'].append({'actor': prompt['actor'], 'source': source,
                'candidates': sorted(label(checkpoint, target['Object']) for target in prompt['targets']),
                'selected': label(checkpoint, activation['target']['Object'])})
            if source == 'Karakas':
                assert result['after_activation'] is None
                result['after_activation'] = projection(i + 1)
        if 'KeepLegend' in action:
            prompt = checkpoint['legend_prompt']
            ids = sorted(prompt['candidates'])
            assert len(ids) == 2 and not prompt['previous_keeps']
            objects = {o['id']: o for o in checkpoint['observations'][0]['state']['public_objects']}
            labels = [label(checkpoint, oid) + '|' + str(objects[oid]['tapped']).lower() + '|' + ('older' if j == 0 else 'newer')
                      for j, oid in enumerate(ids)]
            result['legend_requests'].append({'actor': prompt['actor'], 'name': prompt['name'], 'candidates': labels,
                'selected': labels[ids.index(action['KeepLegend']['object'])], 'before': projection(i)})
    return result


def normalize_replicate(record, checkpoint_index):
    """Use recorded engine cast/copy prompts; never recreate targeting rules here."""
    labels = {}
    for checkpoint in record['checkpoints']:
        view = checkpoint['observations'][0]
        objects = {o['id']: o for o in view['state']['public_objects']}
        for spell in view['stack']:
            kind = spell['kind']
            ability = isinstance(kind, dict) and any(k in kind for k in (
                'TriggeredAbility', 'TargetedTrigger', 'TargetedAbility', 'Ability'))
            if ability:
                name = next(iter(kind.values()))['source_card']
            else:
                name = objects[spell['object']]['card']
            labels[spell['object']] = name + '|' + spell['controller'] + '|' + ('trigger' if ability else 'spell')
    def projection(index):
        # Shared public fields; passing an explicit index avoids family extras.
        result = normalize(record, 'divided', index)
        result.pop('scenario')
        return result
    if checkpoint_index != -1:
        return {'scenario': record['case']['name'], **projection(checkpoint_index)}
    result = {'scenario': record['case']['name'], **projection(len(record['checkpoints']) - 1)}
    index, decision = next((i, d) for i, d in enumerate(record['case']['decisions'])
                           if isinstance(d['action'], dict) and 'CastReplicate' in d['action'])
    cast = decision['action']['CastReplicate']
    prompt = next(p for p in record['checkpoints'][index]['cast_prompts'] if p['spell'] == cast['spell'])
    result['cast_targets'] = {'actor': prompt['actor'],
        'candidates': sorted(labels[t['Object']] for t in prompt['targets']),
        'selected': labels[cast['target']['Object']]}
    result['after_cast'] = projection(index + 1)
    committed = next(s for s in record['checkpoints'][index + 1]['observations'][0]['stack']
                     if isinstance(s['kind'], dict) and 'ReplicatedTargeted' in s['kind'])
    result['replicate_paid'] = committed['kind']['ReplicatedTargeted']['replicate_count']
    result['copy_requests'] = []
    copy_indices = []
    for i, checkpoint in enumerate(record['checkpoints']):
        prompt = (checkpoint.get('resolution_prompt') or {}).get('CopyTarget')
        if prompt:
            selected = record['case']['decisions'][i]['action']['Resolve']['choice']['CopyTarget']['target']
            original = prompt['original']['kind']['ReplicatedTargeted']['target']
            result['copy_requests'].append({'actor': prompt['actor'],
                'targets': sorted(labels[t['Object']] for t in prompt['targets']),
                'original_target': labels[original['Object']],
                'selected': labels[selected['Object']] if selected else None})
            copy_indices.append(i)
    result['after_copies'] = None
    if copy_indices:
        index = copy_indices[-1] + 1
        result['after_copies'] = projection(index)
        view = record['checkpoints'][index]['observations'][0]
        objects = {o['id']: o for o in view['state']['public_objects']}
        result['after_copies']['copies'] = [
            {'controller': s['controller'], 'target': labels[s['kind']['ReplicatedTargeted']['target']['Object']]}
            for s in view['stack'] if objects.get(s['object'], {}).get('spell_copy')]
    return result


def normalize_flute(record, checkpoint_index):
    def projection(index):
        checkpoint = record['checkpoints'][index]
        result = normalize(record, 'control', index)
        result.pop('scenario')
        view = checkpoint['observations'][0]
        result['mana'] = view['mana']
        result['named_permanents'] = sorted(
            o['card'] + '|' + o['chosen_name'] + '|' + o['owner'] + '|' + o['controller']
            for o in view['state']['public_objects']
            if o['zone'] == 'Battlefield' and o.get('chosen_name') is not None)
        # Named sources are public; a changed opponent view is a real discrepancy.
        for other in checkpoint['observations'][1:]:
            if other.get('named_card_restrictions', []) != view.get('named_card_restrictions', []):
                raise ValueError('Named restrictions differ between player observations')
            public_names = sorted((o['id'], o.get('chosen_name')) for o in other['state']['public_objects'])
            if public_names != sorted((o['id'], o.get('chosen_name')) for o in view['state']['public_objects']):
                raise ValueError('Chosen names differ between player observations')
        return result
    if checkpoint_index != -1:
        return {'scenario': record['case']['name'], **projection(checkpoint_index)}
    result = {'scenario': record['case']['name'], **projection(len(record['checkpoints']) - 1),
              'casts': [], 'entries': [], 'name_choices': [],
              'activation_before': None, 'activation_after': None}
    catalogue = set(json.loads((ROOT / 'data/oracle/nameable-card-names.json').read_text())['names'])
    for i, decision in enumerate(record['case']['decisions']):
        action = decision['action']
        if not isinstance(action, dict):
            continue
        if any(key.startswith('Cast') for key in action):
            result['casts'].append(projection(i + 1))
        if 'NameCard' in action.get('Resolve', {}).get('choice', {}):
            checkpoint = record['checkpoints'][i]
            prompt = checkpoint['resolution_prompt']['NameCard']
            selected = action['Resolve']['choice']['NameCard']['name']
            source = next(o for o in checkpoint['observations'][0]['state']['public_objects'] if o['id'] == prompt['source'])
            result['name_choices'].append({'actor': prompt['actor'], 'selected': selected,
                'admitted': selected in catalogue, 'source_on_battlefield': source['zone'] == 'Battlefield'})
            result['entries'].append(projection(i + 1))
    if record['case']['name'] == 'fluteStopsWasteland':
        for label, checkpoint in [('activation_before', record['checkpoints'][0]), ('activation_after', record['checkpoints'][-1])]:
            source = next(o['id'] for o in checkpoint['observations'][0]['state']['public_objects'] if o['card'] == 'Wasteland')
            result[label] = source in checkpoint['priority_prompt']['targeted_ability_sources']
    progress = record['checkpoints'][-1]['observations'][0]['progress']
    result['outcome'] = 'Winner:' + progress['Winner'] if isinstance(progress, dict) else progress
    return result


def normalize_revolt(record, checkpoint_index):
    """Native battlefield target candidates, casts and resolutions; no full priority equivalence."""
    def projection(index):
        result = normalize(record, 'control', index)
        result.pop('scenario')
        views = record['checkpoints'][index]['observations']
        result['mana'] = views[0]['mana']
        result['revolt'] = views[0]['permanent_left_battlefield_this_turn']
        if any(v['permanent_left_battlefield_this_turn'] != result['revolt'] for v in views):
            raise ValueError('Revolt history differs between public observations')
        return result
    if checkpoint_index != -1:
        return {'scenario': record['case']['name'], **projection(checkpoint_index)}
    result = {'scenario': record['case']['name'], **projection(len(record['checkpoints']) - 1),
              'casts': [], 'resolutions': [], 'targets': []}
    for i, decision in enumerate(record['case']['decisions']):
        before, after = record['checkpoints'][i:i + 2]
        action = decision['action']
        if action == 'Pass' and len(after['observations'][0]['stack']) < len(before['observations'][0]['stack']):
            result['resolutions'].append(projection(i + 1))
        if not isinstance(action, dict) or 'Cast' not in action:
            continue
        cast = action['Cast']
        view = before['observations'][0 if decision['actor'] == 'One' else 1]
        objects = {o['id']: o for o in view['state']['public_objects'] + view['state']['own_hand']}
        def label(oid):
            obj = objects[oid]
            return obj['card'] + '|' + obj['owner'] + '|' + obj['controller']
        prompt = next(p for p in before['cast_prompts'] if p['spell'] == cast['spell'])
        result['targets'].append({'spell': objects[cast['spell']]['card'], 'actor': decision['actor'],
            'candidates': sorted(label(t['Object']) for t in prompt['targets'] if 'Object' in t and objects[t['Object']]['zone'] == 'Battlefield'),
            'selected': label(cast['target']['Object'])})
        result['casts'].append(projection(i + 1))
    return result


def normalize(record, family="damage", checkpoint_index=-1):
    if family == "revolt":
        return normalize_revolt(record, checkpoint_index)
    if family == "flute":
        return normalize_flute(record, checkpoint_index)
    if family == "thoughtseize":
        result = normalize(record, "control", checkpoint_index)
        if checkpoint_index != -1:
            return result
        result.pop('after_entry')
        result.pop('nonempty_target_request')
        cast = normalize(record, "control", 2)
        cast.pop('scenario')
        result['after_cast'] = cast
        result['reveal_request'] = result['discard_request'] = None
        requests = [(i, c, c['resolution_prompt']['RevealHandDiscardNonland'])
                    for i, c in enumerate(record['checkpoints'])
                    if c.get('resolution_prompt') and 'RevealHandDiscardNonland' in c['resolution_prompt']]
        if len(requests) > 1:
            raise ValueError('Thoughtseize fixture must contain at most one discard choice')
        for i, checkpoint, prompt in requests:
            names = {c['id']: c['card'] for c in prompt['cards']}
            if any(v.get('revealed_hand') != prompt['cards'] for v in checkpoint['observations']):
                raise ValueError('Revealed hand differs between players')
            result['reveal_request'] = {'player': prompt['player'], 'cards': sorted(names.values())}
            selected = record['case']['decisions'][i]['action']['Resolve']['choice']['Discard']['card']
            if prompt['candidates']:
                result['discard_request'] = {'actor': prompt['actor'], 'player': prompt['player'],
                    'minimum': 1, 'maximum': 1,
                    'life_before': checkpoint['observations'][0]['state']['life'][0 if prompt['actor'] == 'One' else 1],
                    'candidates': sorted(names[c] for c in prompt['candidates']), 'selected': names[selected]}
            elif selected is not None:
                raise ValueError('Discard selected from an empty candidate set')
        return result
    if family == "mana":
        result = normalize(record, "entry", checkpoint_index)
        result['mana'] = record['checkpoints'][checkpoint_index]['observations'][0]['mana']
        if checkpoint_index == -1:
            result.pop('after_entry')
            result.pop('nonempty_target_request', None)
            event = normalize(record, "mana", record['case']['assertions'][0]['checkpoint'])
            event.pop('scenario')
            result['after_activation'] = event
        return result
    if family == "beanstalk":
        result = normalize(record, "entry", checkpoint_index)
        if checkpoint_index == -1:
            result['after_event'] = result.pop('after_entry')
            result.pop('nonempty_target_request', None)
        return result
    if family == "entry":
        result = normalize(record, "control", checkpoint_index)
        result['stack_controllers'] = [s['controller'] for s in record['checkpoints'][checkpoint_index]['observations'][0]['stack']]
        if checkpoint_index == -1:
            entry = normalize(record, "entry", record['case']['assertions'][0]['checkpoint'])
            entry.pop('scenario')
            result['after_entry'] = entry
        return result
    if family == "flash":
        return normalize(record, "control", checkpoint_index)
    if family == "karakas":
        return normalize_karakas(record, checkpoint_index)
    if family == "replicate":
        return normalize_replicate(record, checkpoint_index)
    checkpoint = record['checkpoints'][checkpoint_index]
    players = []
    for index, actor in enumerate(('One', 'Two')):
        view = checkpoint['observations'][index]
        state = view['state']
        objects = {o['id']: o for o in state['public_objects']}
        players.append({
            'life': state['life'][index],
            'creatures': sorted(objects[c['object']]['card'] + '|' + str(c['power']) + '|' + str(c['toughness']) + '|' + str(c['damage'])
                                for c in view['creatures'] if objects[c['object']]['controller'] == actor),
            'hand': sorted(o['card'] for o in state['own_hand']),
            'graveyard': sorted(o['card'] for o in state['public_objects'] if o['owner'] == actor and o['zone'] == 'Graveyard'),
            'battlefield': sorted(o['card'] + '|' + str(o['tapped']).lower() for o in state['public_objects']
                                  if o['controller'] == actor and o['zone'] == 'Battlefield'),
        })
    if family in ('removal', 'force', 'negation', 'modals', 'control', 'divided'):
        for player, actor in zip(players, ('One', 'Two')):
            player['exile'] = sorted(o['card'] for o in checkpoint['observations'][0]['state']['public_objects'] if o['owner'] == actor and o['zone'] == 'Exile')
    result = {'scenario': record['case']['name'], 'players': players,
              'stack_size': len(checkpoint['observations'][0]['stack'])}
    if family in ('fetch', 'lands', 'removal', 'daze', 'force', 'surveil', 'negation', 'modals', 'control', 'price', 'divided', 'replicate', 'karakas', 'flash', 'entry', 'beanstalk', 'mana', 'thoughtseize', 'flute', 'revolt'):
        result['library_sizes'] = checkpoint['observations'][0]['state']['library_sizes']
        if checkpoint_index == -1:
            if family == 'control':
                entry_index = record['case']['assertions'][0]['checkpoint']
                label = 'after_entry'
            elif family == 'divided':
                entry_index = next(i + 1 for i,d in enumerate(record['case']['decisions']) if isinstance(d['action'],dict) and 'CastDividedDamage' in d['action'])
                label = 'after_cast'
            elif family == 'price':
                entry_index = next(i + 1 for i,d in enumerate(record['case']['decisions']) if isinstance(d['action'],dict) and 'CastSpell' in d['action'])
                label = 'after_cast'
            elif family == 'modals':
                entry_index = next(i + 1 for i,d in enumerate(record['case']['decisions']) if isinstance(d['action'],dict) and 'CastMode' in d['action'])
                label = 'after_cast'
            elif family == 'negation':
                spell_id = next(i + 1 for i,o in enumerate(record['case']['setup']['objects']) if o['card'] == 'Force of Negation')
                entry_index = next(i + 1 for i,d in enumerate(record['case']['decisions']) if isinstance(d['action'],dict) and any(d['action'].get(k,{}).get('spell') == spell_id for k in ('Cast','CastAlternative')))
                label = 'after_cast'
            elif family == 'surveil':
                entry_index = 4 if record['case']['name'] == 'fetchThenSurveil' else 1
                label = 'after_entry'
            else:
                entry_index = 4 if family in ('daze', 'force') else 2 if family == 'removal' else 1
                label = 'after_cast' if family in ('removal', 'daze', 'force') else 'after_activation'
            entry = normalize(record, family, entry_index)
            entry.pop('scenario')
            result[label] = entry
    if family == 'surveil' and checkpoint_index == -1:
        prompts = [c['resolution_prompt']['Surveil'] for c in record['checkpoints']
                   if c.get('resolution_prompt') and 'Surveil' in c['resolution_prompt']]
        if len(prompts) > 1:
            raise ValueError('Surveil fixture must have at most one resolution choice')
        result['surveil_request'] = ({'actor': prompts[0]['actor'],
            'cards': [c['card'] for c in prompts[0]['cards']]} if prompts else None)
    if family in ('channeler', 'heat'):
        result['library_sizes'] = checkpoint['observations'][0]['state']['library_sizes']
        if checkpoint_index == -1:
            if record['case']['name'] == 'channelerMustAttack':
                attack = record['checkpoints'][4]['turn_prompt']['Attackers']
                block = record['checkpoints'][7]['turn_prompt']['Blockers']
                names = {o['id']: o['card'] for o in checkpoint['observations'][0]['state']['public_objects']}
                result['combat'] = {
                    'candidates': sorted(names[i] for i in attack['candidates']),
                    'required': sorted(names[i] for i in attack['required']),
                    'legal_pairs': sorted(({'blocker': names[p['blocker']], 'attacker': names[p['attacker']]}
                        for p in block['legal_pairs']), key=lambda p: (p['blocker'], p['attacker'])),
                }
            else:
                checkpoints = [('after_cast', 2)]
                if record['case']['name'] != 'heatNoDelirium':
                    checkpoints.append(('after_trigger',
                        7 if record['case']['name'] in ('channelerStifled', 'heatStifled') else 5))
                for label, index in checkpoints:
                    state = normalize(record, family, index)
                    state.pop('scenario')
                    result[label] = state
                prompts = [c['resolution_prompt']['Surveil'] for c in record['checkpoints']
                           if c.get('resolution_prompt') and 'Surveil' in c['resolution_prompt']]
                if len(prompts) > 1:
                    raise ValueError('Channeler fixture must have at most one surveil choice')
                result['surveil_request'] = ({'actor': prompts[0]['actor'],
                    'cards': [c['card'] for c in prompts[0]['cards']]} if prompts else None)
    if family == 'bauble':
        view = checkpoint['observations'][0]
        result['library_sizes'] = view['state']['library_sizes']
        result['turn'] = {k: view['turn'][k] for k in ('number', 'active', 'step')}
        result['stack_controllers'] = [s['controller'] for s in view['stack']]
        if checkpoint_index == -1:
            name = record['case']['name']
            indices = {'after_activation': 1, 'after_resolution':
                6 if name == 'baubleStifleActivation' else 3 if name == 'baubleEmptyTarget' else 4}
            indices['upkeep_pending'] = next(i for i, c in enumerate(record['checkpoints'])
                if c['observations'][0]['turn']['number'] == 2 and c['observations'][0]['turn']['step'] == 'Upkeep')
            for label, index in indices.items():
                state = normalize(record, family, index)
                state.pop('scenario')
                result[label] = state
            prompts = [c['resolution_prompt']['LookAtLibrary'] for c in record['checkpoints']
                       if c.get('resolution_prompt') and 'LookAtLibrary' in c['resolution_prompt']]
            if len(prompts) > 1:
                raise ValueError('Bauble fixture must have at most one private look')
            result['look_request'] = ({'actor': prompts[0]['actor'], 'player': prompts[0]['player'],
                'cards': [c['card'] for c in prompts[0]['cards']]} if prompts else None)
    if family == 'lessons':
        result['library_sizes'] = checkpoint['observations'][0]['state']['library_sizes']
        if checkpoint_index == -1:
            name = record['case']['name']
            indices = {'after_cast': 3 if name.startswith('flow') else 2}
            if name == 'flowSurveil':
                indices['after_trigger'] = 6
            if name == 'bounceGone':
                indices['after_response'] = 7
            for label, index in indices.items():
                state = normalize(record, family, index)
                state.pop('scenario')
                result[label] = state
            for prompt, label in [('Keep', 'selection_request'), ('Surveil', 'surveil_request')]:
                prompts = [c['resolution_prompt'][prompt] for c in record['checkpoints']
                           if c.get('resolution_prompt') and prompt in c['resolution_prompt']]
                if len(prompts) > 1:
                    raise ValueError('Lesson fixture must have at most one ' + prompt + ' choice')
                result[label] = ({'actor': prompts[0]['actor'],
                    'cards': [c['card'] for c in prompts[0]['cards']]} if prompts else None)
                if prompts and prompt == 'Keep':
                    result[label]['count'] = prompts[0]['count']
    if family == 'cantrips':
        result['library_sizes'] = checkpoint['observations'][0]['state']['library_sizes']
        if checkpoint_index == -1:
            cast = normalize(record, family, 2)
            cast.pop('scenario')
            result['after_cast'] = cast
            before_loss = normalize(record, family, len(record['checkpoints']) - 1)
            before_loss.pop('scenario')
            result['before_loss'] = before_loss if record['case']['name'] in ('ponderEmpty', 'brainstormShort', 'brainstormOne') else None
            progress = checkpoint['observations'][0]['progress']
            result['outcome'] = 'Winner:' + progress['Winner'] if isinstance(progress, dict) else progress
            for kind, label in [('OrderTop', 'order_request'), ('HandToTop', 'return_request'), ('Shuffle', 'shuffle_request')]:
                requests = [(i, c, c['resolution_prompt'][kind]) for i, c in enumerate(record['checkpoints'])
                            if c.get('resolution_prompt') and kind in c['resolution_prompt']]
                if len(requests) > 1:
                    raise ValueError('Cantrip fixture must have at most one ' + kind + ' choice')
                result[label] = None
                if not requests:
                    continue
                i, state, prompt = requests[0]
                choice = record['case']['decisions'][i]['action']['Resolve']['choice']
                request = {'actor': prompt['actor']}
                if kind == 'Shuffle':
                    request['shuffle'] = choice['Shuffle']['shuffle']
                else:
                    cards = (prompt['cards'] if kind == 'OrderTop'
                             else state['observations'][0]['state']['own_hand'])
                    names = {c['id']: c['card'] for c in cards}
                    request['cards'] = ([c['card'] for c in cards] if kind == 'OrderTop'
                                        else sorted(names[c] for c in prompt['candidates']))
                    request['selected'] = [names[c] for c in choice['Order']['cards']]
                result[label] = request
    if family == 'talent':
        result['library_sizes'] = checkpoint['observations'][0]['state']['library_sizes']
        for player, actor in zip(players, ('One', 'Two')):
            battlefield = [o for o in checkpoint['observations'][0]['state']['public_objects'] if o['zone'] == 'Battlefield' and o['controller'] == actor]
            player['tokens'] = sorted(o['card'] for o in battlefield if o['token'])
            player['levels'] = sorted(o['card'] + '|' + str(o['class_level']) for o in battlefield if o['card'] == "Stormchaser's Talent")
        if checkpoint_index == -1:
            name = record['case']['name']
            states = {'after_entry': 4} if name.startswith('talentEntry') else {'after_activation': 5}
            if name in ('talentReturn', 'talentReturnStifled'):
                states['after_level_two'] = 8
            elif name == 'talentLevelThree':
                states['after_level_two'] = 7
            for label, index in states.items():
                state = normalize(record, family, index)
                state.pop('scenario')
                result[label] = state
            result['target_request'] = None
            for index, cp in enumerate(record['checkpoints']):
                if cp.get('trigger_target_prompt'):
                    prompt = cp['trigger_target_prompt']
                    objects = {o['id']: o for o in cp['observations'][0]['state']['public_objects']}
                    choice = record['case']['decisions'][index]['action']['ChooseTriggerTarget']
                    result['target_request'] = {'actor': prompt['actor'], 'candidates': sorted(objects[t['Object']]['card'] for t in prompt['targets']), 'selected': objects[choice['target']['Object']]['card']}
                    break
    if family == 'cutter':
        view = checkpoint['observations'][0]
        objects = {o['id']: o for o in view['state']['public_objects']}
        result['library_sizes'] = view['state']['library_sizes']
        result['cast_counts'] = view['turn']['spells_cast']
        for player, actor in zip(players, ('One', 'Two')):
            controlled = [o for o in objects.values() if o['zone'] == 'Battlefield' and o['controller'] == actor]
            player['tokens'] = sorted(o['card'] for o in controlled if o['token'])
            player['attachments'] = sorted(o['card'] + '|' + objects[o['attached_to']]['card']
                                           for o in controlled if o['attached_to'] is not None)
        if checkpoint_index == -1:
            name = record['case']['name']
            indices = {'after_second_cast': 6, 'after_flurry': 11 if name == 'cutterStifled' else 9}
            if name in ('cutterProwess', 'cutterBounceToken'):
                indices.update(after_third_cast=13, after_prowess=15)
            for label, index in indices.items():
                state = normalize(record, family, index)
                state.pop('scenario')
                result[label] = state
            prompts = [(c, c['resolution_prompt']['Attach']) for c in record['checkpoints']
                       if c.get('resolution_prompt') and 'Attach' in c['resolution_prompt']]
            if len(prompts) > 1:
                raise ValueError('Cutter fixture must have at most one optional attachment')
            result['attach_request'] = None
            if prompts:
                state, prompt = prompts[0]
                names = {o['id']: o['card'] for o in state['observations'][0]['state']['public_objects']}
                result['attach_request'] = {'actor': prompt['actor'], 'equipment': names[prompt['equipment']],
                                            'creature': names[prompt['creature']]}
    if family == 'control':
        objects = checkpoint['observations'][0]['state']['public_objects']
        result['permanent_owners'] = sorted(o['card'] + '|' + o['owner'] + '|' + o['controller'] for o in objects if o['zone'] == 'Battlefield')
        if checkpoint_index == -1:
            result['nonempty_target_request'] = None
            for i, c in enumerate(record['checkpoints']):
                prompt = c.get('trigger_target_prompt')
                if prompt and prompt['targets']:
                    names = {o['id']: o['card'] for o in c['observations'][0]['state']['public_objects']}
                    target = record['case']['decisions'][i]['action']['ChooseTriggerTarget']['target']
                    result['nonempty_target_request'] = {'actor': prompt['actor'], 'minimum': prompt['minimum'], 'candidates': sorted(names[t['Object']] for t in prompt['targets']), 'selected': names[target['Object']] if target else None}
    if family == 'modals' and checkpoint_index == -1:
        decision = next(d for d in record['case']['decisions'] if isinstance(d['action'], dict) and 'CastMode' in d['action'])
        result['mode_choice'] = {'actor': decision['actor'], 'mode': decision['action']['CastMode']['mode']}
    if family in ('force','negation', 'modals', 'control', 'price') and checkpoint_index == -1:
        progress = checkpoint['observations'][0]['progress']
        result['outcome'] = 'Winner:' + progress['Winner'] if isinstance(progress, dict) else progress
    if family == 'price' and checkpoint_index == -1:
        result['before_loss'] = None
        if checkpoint['observations'][0]['progress'] != 'Active':
            before_loss = normalize(record, family, len(record['checkpoints']) - 1)
            before_loss.pop('scenario')
            result['before_loss'] = before_loss
    if family == 'divided' and checkpoint_index == -1:
        index, decision = next((i, d) for i, d in enumerate(record['case']['decisions']) if isinstance(d['action'], dict) and 'CastDividedDamage' in d['action'])
        view = record['checkpoints'][index + 1]['observations'][0]
        objects = {o['id']: o for o in view['state']['public_objects']}
        spell = next(s for s in view['stack'] if 'DividedCreatureDamage' in s['kind'])
        result['allocations'] = sorted(objects[a['target']]['card'] + '|' + objects[a['target']]['controller'] + '|' + str(a['amount']) for a in spell['kind']['DividedCreatureDamage']['assignments'])
        candidates = sorted(objects[c['object']]['card'] + '|' + objects[c['object']]['controller'] for c in view['creatures'])
        result['target_request'] = {'actor': decision['actor'], 'minimum': 0, 'maximum': 4, 'total': 4, 'candidates': candidates} if candidates else None
    if family == 'daze' and checkpoint_index == -1:
        prompt = record['checkpoints'][6]['resolution_prompt']['PayMana']
        result['payment_request'] = {'actor': prompt['actor'], 'generic': prompt['cost']['generic']}
    return result


def differences(actual, expected, path=''):
    """Report exact JSON-pointer differences without normalizing them away."""
    if isinstance(actual, dict) and isinstance(expected, dict):
        result = []
        for key in sorted(actual.keys() | expected.keys()):
            child = path + '/' + key.replace('~', '~0').replace('/', '~1')
            if key not in actual or key not in expected:
                result.append({'path': child, 'actual_present': key in actual,
                               'expected_present': key in expected})
            else:
                result.extend(differences(actual[key], expected[key], child))
        return result
    if isinstance(actual, list) and isinstance(expected, list) and len(actual) == len(expected):
        return [difference for index, (left, right) in enumerate(zip(actual, expected))
                for difference in differences(left, right, path + '/' + str(index))]
    return [] if actual == expected else [{'path': path, 'actual': actual, 'expected': expected}]


def compare(actual, references):
    matches = {engine: actual == expected for engine, expected in references.items()}
    return {'equal': all(matches.values()), 'matches': matches, 'actual': actual, 'references': references,
            'differences': {engine: differences(actual, expected) for engine, expected in references.items()}}


def main(family='damage', variant=None):
    validate_variant(family, variant)
    if family not in ('damage', 'combat', 'counter', 'fetch', 'lands', 'removal', 'daze', 'force', 'surveil', 'channeler', 'heat', 'bauble', 'lessons', 'cutter', 'talent', 'cantrips', 'negation', 'modals', 'control', 'price', 'divided', 'replicate', 'karakas', 'flash', 'entry', 'beanstalk', 'mana', 'thoughtseize', 'flute', 'revolt'):
        raise ValueError('Unknown scenario family')
    fixture_dir = ROOT / 'fixtures' / ('rules' if family == 'damage' else family)
    paths = sorted(fixture_dir.glob('*.json'))
    inputs = {p.name: sha(p) for p in paths}
    references, receipts = {}, {}
    for engine in ENGINES:
        references[engine], receipts[engine] = reference_results(ROOT, engine, inputs, family, variant)
    subprocess.run(['cargo', 'build', '-q', '-p', 'mtg-runner'], cwd=ROOT, check=True)
    runner = ROOT / 'target/debug/mtg-runner'
    result = []
    destination = ROOT / 'artifacts/differential/rust'
    destination.mkdir(parents=True, exist_ok=True)
    for path in paths:
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary) / 'record.json'
            subprocess.run([str(runner), 'rules-scenario', str(path), str(output)], cwd=ROOT, check=True)
            subprocess.run([str(runner), 'rules-verify', str(output)], cwd=ROOT, check=True)
            raw = output.read_bytes()
            record = json.loads(raw)
            digest = hashlib.sha256(raw).hexdigest()
            archived = destination / (path.stem + '-' + digest + '.json')
            archived.write_bytes(raw)
        result.append({
            'scenario': path.stem,
            **compare(normalize(record, family), {engine: values[path.name] for engine, values in references.items()}),
            'scenario_sha256': inputs[path.name],
            'rust_recording': str(archived.relative_to(ROOT)),
            'rust_recording_sha256': digest,
        })
    # Inputs or receipts changing while Rust runs must not produce a successful report.
    if inputs != {p.name: sha(p) for p in fixture_dir.glob('*.json')}:
        raise ValueError('Scenario inputs changed during comparison')
    for engine in ENGINES:
        _, current = reference_results(ROOT, engine, inputs, family, variant)
        if current != receipts[engine]:
            raise ValueError(f'{engine}: reference evidence changed during comparison')
    atomic_json(ROOT / 'artifacts/differential' / (family + ('-' + variant if variant else '') + '-comparison.json'), {
        'schema': 2, 'projection_variant': variant, 'scope': SCOPE + ('; native battlefield target candidates and selected targets, cast/resolution/final projections, mana and revolt history; player target candidates excluded, no complete priority equivalence' if family == 'revolt' else '') + ('; Flute native naming callbacks, named battlefield state, every scripted cast and entry prefix, six-slot mana pools and Wasteland legality; complete priority timing, whole naming-catalogue equivalence and full card/deck qualification remain open' if family == 'flute' else '') + ('; Thoughtseize public reveal contents, caster and target player, native mandatory nonland candidate/selected callbacks, life before choice and cast/final states; no complete prompt-timing, replacement/trigger or policy qualification' if family == 'thoughtseize' else '') + ('; Immediate Petal/Tomb mana activation prefixes and spending, explicit six-color mana pools, costs and damage; no general mana-replacement or during-cast mana-window qualification' if family == 'mana' else '') + ('; Beanstalk entry and mana-value cast triggers, alternate/normal costs, multiple sources, opponent and below-threshold exclusions; selected event/final projections, not complete priority equivalence' if family == 'beanstalk' else '') + ('; Essence Warden other-permanent entry watchers, two-token simultaneous event, APNAP stack-controller order, death before/after detection, and entry suppression; one-or-more/intervening-if/replacement effects not covered' if family == 'entry' else '') + ('; Thrull flash responses, suppressed and already-created Drake triggers, source removal and unaffected enchantment entry; original-engine cast legality asserted; general entry watchers, granted flash and continuous layers unqualified' if family == 'flash' else '') + ('; XMage exile uses its authoritative zone map; raw container entries retained in EXILE_ZONE execution diagnostics; original raw-container report unchanged' if variant else '') + ('; Karakas actual activation target sets, legend-rule candidates and older/newer selected identities, mana and pre-choice/activation/final states; continuous supertype changes and broader interactions unqualified' if family == 'karakas' else '') + ('; Consign original cast/copy target candidates, paid replicate count, retained/changed targets, cast/copy/final public states; card-copy casting, granted/multiple replicate and general color changes remain unqualified' if family == 'replicate' else '') + ('; Pyrokinesis original allocation/candidate callbacks, alternate or normal payment, cast/final state and partial/all target loss; protection, replacement, damage triggers and copies remain unqualified' if family == 'divided' else '') + ('; Price of Progress cast/final state, response-time land counts and terminal outcomes; prevention, replacement and damage-trigger interactions not covered' if family == 'price' else '') + ('; Gilded Drake/Torpor Orb after-entry and final projections, owners/controllers and original nonempty target requests including optional decline; empty-candidate prompt timing, copies, layers and general entry watchers not compared' if family == 'control' else '') + ('; Abrade/Pyroblast/Hydroblast original selected-mode callbacks, cast and final states, wrong-color legal targets, missing targets; mode candidate sets and continuous color changes not compared' if family == 'modals' else '') + ('; Force of Negation alternate/normal payment, cast and final states, exile by owner, artifact targets and countered/missing-target interactions; illegal creature/ability targets and cost atomicity separately covered in Rust tests' if family == 'negation' else '') + ('; Ponder/Brainstorm cast and final states, original private candidates and top-first choices, shuffle decision and game outcome; exact remaining library order separately asserted in both adapters and Rust integration tests; controlled bounded shuffle outcomes, not a shared seed' if family == 'cantrips' else '') + ('; Talent entry and Class-level activation/resolution checkpoints, public levels and token markers, original graveyard-target request and selected card; full interaction coverage pending' if family == 'talent' else '') + ('; Cutter second/third cast and flurry/prowess checkpoints, per-player cast counts, tokens, attachments and actual optional attachment callback' if family == 'cutter' else '') + ('; Boomerang/Flow after-cast and interaction checkpoints, library sizes, actual private selection actor/cards/count and surveil callback; bottom order asserted in reference adapters and Rust card tests, not compared as a hidden-state projection' if family == 'lessons' else '') + ('; Bauble activation/resolution/upkeep checkpoints, phase/turn and pending controller, actual nonempty private look callback; normal draw step not reached' if family == 'bauble' else '') + ('; Unholy Heat creature-target damage, after-cast and after-trigger states and private surveil request; planeswalkers unsupported' if family == 'heat' else '') + ('; Channeler after-cast and after-trigger checkpoints, private surveil request, required attackers and legal blocker pairs' if family == 'channeler' else '') + ('; after-entry trigger checkpoint and actual private surveil request; fetch shuffle outcome controlled and asserted in adapters' if family == 'surveil' else '') + ('; exile by owner, after-alternative-cast state, final game outcome' if family == 'force' else '') + ('; after-alternative-cast state and resolution payment actor/cost' if family == 'daze' else '') + ('; exile by owner and after-cast public state' if family == 'removal' else '') + ('; public checkpoint and library sizes; library order and random outcomes NOT compared' if family in ('fetch', 'lands', 'removal', 'daze', 'force', 'surveil', 'negation', 'modals', 'control', 'price', 'divided', 'replicate', 'karakas', 'flash', 'entry', 'beanstalk', 'mana', 'thoughtseize', 'flute') else ''), 'reference_receipts': receipts, 'cases': result,
    })
    print(json.dumps({'compared': len(result), 'matched': sum(r['equal'] for r in result), 'engines': ['rust', *ENGINES]}))
    return any(not r['equal'] for r in result) or not result


if __name__ == '__main__':
    import argparse
    parser = argparse.ArgumentParser()
    parser.add_argument('--family', choices=['damage', 'combat', 'counter', 'fetch', 'lands', 'removal', 'daze', 'force', 'surveil', 'channeler', 'heat', 'bauble', 'lessons', 'cutter', 'talent', 'cantrips', 'negation', 'modals', 'control', 'price', 'divided', 'replicate', 'karakas', 'flash', 'entry', 'beanstalk', 'mana', 'thoughtseize', 'flute', 'revolt'], default='damage')
    parser.add_argument('--variant', choices=['authoritative-zones'])
    args = parser.parse_args()
    raise SystemExit(main(args.family, args.variant))
