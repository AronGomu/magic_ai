"""Bind Duress to the frozen roster and compare Session, Forge, and XMage evidence."""

import argparse
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess
import sys
from xml.etree import ElementTree

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from audit_coverage_reconcile import ROOT, read, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded

BASE = 'eabe911567a3b4c9a17ebc8211fb08c93550768a'
NAME = 'Duress'
IDENTITY = '33d405ea-7a9a-4970-b70f-9c05d90dd6f0'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
PARAGRAPHS = 'data/selected-pool/frozen/reviewed-oracle-paragraphs.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
PINS = 'data/reference-engines.json'
WINDOWS = 'fixtures/duress/windows.json'
SCOPE = 'tools/duress'
SEATS = ('One', 'Two')
RULE_NUMBERS = ('101.3', '115.1a', '115.5', '202.3', '307.1', '400.7',
                '601.2c', '601.2f', '601.2g', '601.2h', '608.2b', '608.2d',
                '614.1a', '701.9a', '701.9b', '701.20a', '701.20b', '702.11c', '716.4')


def save(path, value):
    path.write_text(json.dumps(value, sort_keys=True, indent=2) + '\n')


def window_names():
    return {f"{row['name']}-{seat}" for row in read(WINDOWS) for seat in SEATS}


def catalogue(path):
    names = path.read_text().splitlines()
    assert names == sorted(set(names)), path
    return set(names)


def identity(run, binary):
    before = run / 'base-catalogue.txt'
    after = run / 'current-catalogue.txt'
    old, current = catalogue(before), catalogue(after)
    assert current == old | {NAME} and NAME not in old
    pool, backlog, admission = map(read, (POOL, BACKLOG, ADMISSION))
    frozen = pool['matrix'][IDENTITY]
    owner = backlog['identities'][IDENTITY]
    assert frozen == owner['frozen_matrix'] and frozen['deck_selected']
    assert not (frozen['deck_limit_exception'] or frozen['whole_card_support_certified'])
    assert not (frozen['keyword_rule_bindings'] or owner['semantic_references'])
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + card['id']))
    assert sha256(encoded(oracle)).hexdigest() == binding['object_sha256'] == frozen['oracle_object_hash']
    assert binding['object_sha256'] in (ROOT / owner['ticket']).read_text()
    face, = frozen['faces']
    clause, = frozen['ability_review']
    assert {key: oracle[key] for key in face} == face and not oracle.get('all_parts')
    paragraph, = (entry for entry in read(PARAGRAPHS)
                  if entry['paragraph_id'] == clause['paragraph_id'])
    exact, = (use['exact'] for use in paragraph['uses'] if use['oracle_id'] == IDENTITY)
    assert exact == clause['oracle_text'] == face['oracle_text']
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    rule_hashes = {}
    for number in RULE_NUMBERS:
        line, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        rule_hashes[number] = sha256(line).hexdigest()

    def stock_names(key):
        row = pool['matrix'][key]
        return [row['name'], *(face['name'] for face in row['faces'])]

    def selected(names):
        return {key for key in pool['selected_card_ids'] if names.intersection(stock_names(key))}

    old_ids, new_ids = selected(old), selected(current)
    assert new_ids == old_ids | {IDENTITY}
    missing = [Counter(), Counter()]
    complete, uses = {}, {}
    copies = Counter()
    development = run / 'development'
    development.mkdir()
    config = read('fixtures/matches/forest-creatures.json')
    for plan in config['plans']:
        plan['rules'] = []
    for key, variant in pool['variants'].items():
        assert variant == backlog['variants'][key]
        members = variant['main'].keys() | variant['sideboard'].keys()
        prior, later = members - old_ids, members - new_ids
        missing[0][len(prior)] += 1
        missing[1][len(later)] += 1
        if IDENTITY not in members:
            continue
        amounts = {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')}
        copies.update(amounts)
        assert not admission[key]['play_accepted']
        uses[key] = {'copies': amounts, 'remaining_before': len(prior), 'remaining_after': len(later)}
        if later:
            continue
        assert prior == {IDENTITY}
        deck = {zone: {next(name for name in stock_names(card) if name in current): count
                       for card, count in variant[zone].items()} for zone in ('main', 'sideboard')}
        assert all(len(deck[zone]) == len(variant[zone]) for zone in deck)
        config['setup']['decks'] = [deck, deck]
        fixture = development / f'{key}.json'
        save(fixture, config)
        result = subprocess.run([binary.resolve(), '--check-development', fixture],
                                capture_output=True, text=True)
        (development / f'{key}.log').write_text(result.stdout + result.stderr)
        assert result.returncode == 0, result.stderr
        assert f'worker was reaped (fixture SHA-256 {sha(fixture)})' in result.stdout
        complete[key] = {
            'archetypes': sorted(name for name, deck in backlog['decks'].items() if key in deck['variants']),
            'duress_copies': amounts,
            'development_fixture_sha256': sha(fixture),
            'development_deck_slots_validated': 2,
            'play_accepted': False,
        }
    assert set(uses) == set(frozen['source_list_usage'])
    assert len(complete) == 2 and [hist[0] for hist in missing] == [330, 332]
    save(run / 'identity-a01.json', {
        'base_commit': BASE,
        'identity': IDENTITY,
        'owner_ticket': owner['ticket'],
        'oracle_source_binding': binding,
        'face': face,
        'clause': clause,
        'rules_paragraphs_sha256': rule_hashes,
        'inputs_sha256': {path: sha(ROOT / path) for path in
                          (POOL, BACKLOG, ADMISSION, PARAGRAPHS, RULES, PINS, WINDOWS, owner['ticket'])},
        'compiled_catalogues_sha256': {'base': sha(before), 'current': sha(after)},
        'compiled_counts': {'base': len(old), 'current': len(current)},
        'selected_identities': len(pool['selected_card_ids']),
        'selected_definitions': {'base': len(old_ids), 'current': len(new_ids)},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': {'base': missing[0][0], 'current': missing[1][0]},
        'missing_definition_histograms': {'base': missing[0], 'current': missing[1]},
        'affected_variants': len(uses),
        'copies_by_zone': copies,
        'new_definition_complete_variants': complete,
        'qualification_granted': False,
    })
    print(f'{len(old_ids)} -> {len(new_ids)} selected definitions, 330 -> 332 definition-complete variants')


def replays(run, binaries):
    output = run / 'cli'
    output.mkdir()

    def execute(program, *args):
        return subprocess.run([binaries.resolve() / program, *map(str, args)], capture_output=True)

    def verified(program, *args):
        result = execute(program, *args)
        assert result.returncode == 0, result.stderr.decode()
        return result.stdout

    def recording(path):
        assert b'Rules replay verified' in verified('mtg-runner', 'rules-verify', path)
        checkpoints = read(path)['checkpoints']
        frames = []
        for index, checkpoint in enumerate(checkpoints):
            for seat_index, seat in enumerate(SEATS):
                payload = verified('mtg-desktop', path, '--frame', index, '--player', seat.lower())
                replay = json.loads(payload)
                assert replay['verified'] and replay['inspection'] is None
                frame = replay['frame']['content']['Game']
                own, other = checkpoint['observations'][seat_index], checkpoint['observations'][1 - seat_index]
                assert frame['observation'] == own
                if frame['decision_actor'] != seat:
                    assert frame['prompt'] is None
                for card in other['state']['own_hand']:
                    assert str(card['id']) not in own['characteristics']
                    assert str(card['id']) not in own.get('mana_values', {})
                for key in ('previous_decision', 'next_decision'):
                    decision = frame[key]
                    if decision is not None and decision['actor'] != seat:
                        assert decision['action'] is None
                frames.append({'index': index, 'seat': seat, 'sha256': sha256(payload).hexdigest()})
        inspector = verified('mtg-desktop', path, '--frame', len(checkpoints) - 1, '--inspect')
        assert json.loads(inspector)['inspection']['Game']['checkpoint'] == checkpoints[-1]
        return path.name, frames

    paths = sorted((run / 'recordings').glob('*.json'))
    assert {path.stem for path in paths} == window_names() | {
        f'bot-{case}-{seat}' for case in ('hit', 'miss') for seat in SEATS}
    with ThreadPoolExecutor(max_workers=4) as workers:
        frames = dict(workers.map(recording, paths))
    save(output / 'frames.json', frames)

    original = run / 'recordings/mixed-hand-One.json'

    def action(record, key):
        value, = (row['action'][key] for row in record['case']['decisions']
                  if isinstance(row['action'], dict) and key in row['action'])
        return value

    wrong_target, wrong_payment, wrong_card, decline, wrong_observation = (read(original) for _ in range(5))
    action(wrong_target, 'PayWithManaAbilities')['action']['Cast']['target']['Player'] = 'One'
    action(wrong_payment, 'PayWithManaAbilities')['action']['Cast']['payment'][2] = 0
    action(wrong_card, 'Resolve')['choice']['Discard']['card'] = 8  # Island
    action(decline, 'Resolve')['choice']['Discard']['card'] = None
    reveal = next(row['observations'][1]['revealed_hand'] for row in wrong_observation['checkpoints']
                  if row['observations'][1].get('revealed_hand'))
    reveal[0]['card'] = 'Swamp'
    tampered = {
        'self-target': wrong_target,
        'short-payment': wrong_payment,
        'ineligible-discard': wrong_card,
        'declined-mandatory-choice': decline,
        'altered-second-seat-reveal': wrong_observation,
    }
    for label, record in tampered.items():
        path = output / f'{label}.json'
        save(path, record)
        for program, args in [('mtg-runner', ('rules-verify', path)), ('mtg-desktop', (path,))]:
            result = execute(program, *args)
            assert result.returncode != 0 and not result.stdout
            (output / f'{label}-{program}.log').write_bytes(result.stderr)
    summary = {
        'recordings_verified': len(frames),
        'checkpoints_verified': sum(len(views) // 2 for views in frames.values()),
        'desktop_perspectives_verified': sum(map(len, frames.values())),
        'desktop_inspections_verified': len(frames),
        'stock_definitions_content_hash': read(original)['content_hash'],
        'engine_source_hash': read(original)['engine_source_hash'],
        'tampered_payloads_rejected_by_both_readers': sorted(tampered),
    }
    save(output / 'summary.json', summary)
    print(json.dumps(summary, sort_keys=True))


def compare(rust, forge, xmage, output):
    project = (rust / 'project.revision').read_bytes()
    assert not (rust / 'project-source.status').read_bytes()
    projections = {p.stem: read(p) for p in (rust / 'projections').glob('*.json')}
    assert set(projections) == window_names()
    results = {}
    for engine, run, original_count in [('forge', forge, 1), ('xmage', xmage, 3)]:
        pin = read(PINS)[engine]['revision']
        assert (run / 'exit').read_text().strip() == '0'
        assert (run / 'project.revision').read_bytes() == project
        assert not (run / 'project-source.status').read_bytes()
        assert (run / 'revision').read_text().strip() == pin
        assert sha(run / 'input.json') == sha(ROOT / WINDOWS)
        assert sha(run / 'adapter.java') == sha(ROOT / SCOPE / engine / 'MagicAiDuressTest.java')
        cases = [case for report in (run / 'reports').glob('TEST-*.xml')
                 for case in ElementTree.parse(report).iter('testcase')]
        authored = [case for case in cases if case.get('classname').endswith('.MagicAiDuressTest')]
        originals = [f"{case.get('classname')}#{case.get('name')}" for case in cases if case not in authored]
        assert len(authored) == len(projections) and len(originals) == original_count
        assert not any(case.find(tag) is not None for case in cases for tag in ('failure', 'error', 'skipped'))
        reference = {p.stem: read(p) for p in (run / 'projections').glob('*.json')}
        assert reference.keys() == projections.keys()
        differences = {key: {'rust': projections[key], engine: reference[key]}
                       for key in projections if projections[key] != reference[key]}
        results[engine] = {
            'pin': pin,
            'authored_windows': len(authored),
            'unchanged_originals_passed': sorted(originals),
            'exact_matches': sorted(projections.keys() - differences.keys()),
            'differences': differences,
        }
    save(output, results)
    assert all(not result['differences'] for result in results.values()), output


if __name__ == '__main__':
    cli = argparse.ArgumentParser(description=__doc__)
    sub = cli.add_subparsers(dest='task', required=True)
    for command, args in [('identity', ('run', 'binary')),
                          ('replays', ('run', 'binaries')),
                          ('compare', ('rust', 'forge', 'xmage', 'output'))]:
        parser = sub.add_parser(command)
        for name in args:
            parser.add_argument(name, type=Path)
    args = vars(cli.parse_args())
    task = args.pop('task')
    {'identity': identity, 'replays': replays, 'compare': compare}[task](**args)
