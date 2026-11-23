"""Audit the frozen roster, compare pinned engines, and check both replay readers."""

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
from audit_coverage_reconcile import ROOT, build, read, sha
from build_oracle_catalog import read_cards
from build_selected_pool import encoded

BASE = '4add8a7645388ea93583684c84469721d145c92f'
NAME = 'Drown in the Loch'
IDENTITY = '0f264e5b-264e-4e97-9a8d-8ae1d6a286ce'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
PARAGRAPHS = 'data/selected-pool/frozen/reviewed-oracle-paragraphs.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
PINS = 'data/reference-engines.json'
WINDOWS = 'fixtures/drown-in-the-loch/windows.json'
SCOPE = 'tools/drown-in-the-loch'
SEATS = ('One', 'Two')
RULE_NUMBERS = ('110.2', '111.6', '112.2', '115.5', '117.1a', '202.3a', '202.3b',
                '202.3d', '202.3e', '400.3', '400.7', '601.2a', '601.2b', '601.2c',
                '601.2e', '601.2f', '601.2g', '601.2h', '608.2b', '700.2a', '701.6a',
                '701.8a', '701.8c', '702.12b', '707.10')


def save(path, value):
    path.write_text(json.dumps(value, sort_keys=True, indent=2) + '\n')


def names(path):
    rows = path.read_text().splitlines()
    assert rows == sorted(set(rows)), path
    return set(rows)


def window_names():
    return {f"{w['name']}-{seat}" for w in read(WINDOWS) for seat in SEATS}


def identity(before, after):
    old, current = names(before), names(after)
    assert len(old) == 193 and len(current) == 194 and current == old | {NAME}
    pool, admission, backlog = map(read, (POOL, ADMISSION, BACKLOG))
    frozen = pool['matrix'][IDENTITY]
    owner = backlog['identities'][IDENTITY]
    assert frozen == owner['frozen_matrix'] and frozen['deck_selected']
    assert not frozen['deck_limit_exception'] and not frozen['whole_card_support_certified']
    assert not frozen['keyword_rule_bindings'] and not owner['semantic_references']
    binding = frozen['oracle_source_binding']
    assert sha(ROOT / binding['path']) == binding['file_sha256']
    oracle = next(card for card in read_cards(ROOT / binding['path'])
                  if card.get('oracle_id') == IDENTITY and binding['uri'].endswith('/' + card['id']))
    assert sha256(encoded(oracle)).hexdigest() == binding['object_sha256'] == frozen['oracle_object_hash']
    assert binding['object_sha256'] in (ROOT / owner['ticket']).read_text()
    face, = frozen['faces']
    assert {key: oracle[key] for key in face} == face
    assert not oracle.get('all_parts') and not frozen['keywords']
    exact = {entry['paragraph_id']: use['exact'] for entry in read(PARAGRAPHS)
             for use in entry['uses'] if use['oracle_id'] == IDENTITY}
    assert exact == {clause['paragraph_id']: clause['oracle_text'] for clause in frozen['ability_review']}
    assert sorted(exact.values()) == sorted(face['oracle_text'].splitlines())
    assert sha(ROOT / RULES) == pool['rules_source_hash']
    rules = (ROOT / RULES).read_bytes()
    rule_hashes = {}
    for number in RULE_NUMBERS:
        line, = re.findall(rb'^' + re.escape(number.encode()) + rb'\.? [^\r\n]*', rules, re.MULTILINE)
        rule_hashes[number] = sha256(line).hexdigest()

    live = build()
    registered = {card['name'] for card in live['cards'] if card['definition_registered']}
    card, = [card for card in live['cards'] if card['name'] == NAME]
    assert card['definition_registered'] and card['bulk_oracle_matches'] == [IDENTITY]
    assert not card['whole_card_or_deck_certified']
    assert registered <= current and current - registered == {'Veil of Summer', 'Rough', 'Tumble'}

    def selected(catalogue):
        return {key for key in pool['selected_card_ids'] if catalogue.intersection(
            [pool['matrix'][key]['name'], *(face['name'] for face in pool['matrix'][key]['faces'])])}

    old_ids, current_ids = selected(old), selected(current)
    assert current_ids == old_ids | {IDENTITY}
    histograms = [Counter(), Counter()]
    copies = Counter()
    affected, complete = {}, {}
    for key, variant in pool['variants'].items():
        assert variant == backlog['variants'][key]
        members = variant['main'].keys() | variant['sideboard'].keys()
        prior, later = members - old_ids, members - current_ids
        histograms[0][len(prior)] += 1
        histograms[1][len(later)] += 1
        if IDENTITY in members:
            count = {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')}
            copies.update(count)
            assert not admission[key]['play_accepted']
            affected[key] = {'copies': count, 'remaining_before': sorted(prior),
                             'remaining_after': sorted(later), 'play_accepted': False}
            if not later:
                assert prior == {IDENTITY}
                complete[key] = sorted(name for name, deck in backlog['decks'].items()
                                       if key in deck['variants'])
    assert len(complete) == 2 and [hist[0] for hist in histograms] == [325, 327]
    assert affected.keys() == set(frozen['source_list_usage'])
    inputs = set(live['inputs']) | {POOL, ADMISSION, PARAGRAPHS, BACKLOG, RULES, PINS, WINDOWS,
                                     owner['ticket'], binding['path']}
    return {
        'base_commit': BASE,
        'identity': IDENTITY,
        'owner_ticket': owner['ticket'],
        'oracle_source_binding': binding,
        'face': face,
        'clauses': frozen['ability_review'],
        'rules_paragraphs_sha256': rule_hashes,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'compiled_catalogues_sha256': {'base': sha(before), 'current': sha(after)},
        'compiled_counts': {'base': len(old), 'current': len(current)},
        'selected_identities': len(pool['selected_card_ids']),
        'selected_definitions': {'base': len(old_ids), 'current': len(current_ids)},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': {'base': histograms[0][0], 'current': histograms[1][0]},
        'missing_definition_histograms': {'base': histograms[0], 'current': histograms[1]},
        'new_definition_complete_variants': complete,
        'copies_by_zone': copies,
        'affected_variants': affected,
        'qualification_granted': False,
    }


def compare(rust, forge, xmage):
    project = (rust / 'project.revision').read_bytes()
    assert not (rust / 'project-source.status').read_bytes()
    projections = {p.stem: read(p) for p in (rust / 'projections').glob('*.json')}
    assert set(projections) == window_names()
    runs = {}
    for engine, run in [('forge', forge), ('xmage', xmage)]:
        assert (run / 'exit').read_text().strip() == '0'
        assert (run / 'project.revision').read_bytes() == project
        assert not (run / 'project-source.status').read_bytes()
        assert (run / 'revision').read_text().strip() == read(PINS)[engine]['revision']
        assert sha(run / 'input.json') == sha(ROOT / WINDOWS)
        assert sha(run / 'adapter.java') == sha(ROOT / SCOPE / engine / 'MagicAiDrownInTheLochTest.java')
        cases = [case for report in (run / 'reports').glob('TEST-*.xml')
                 for case in ElementTree.parse(report).iter('testcase')]
        authored = [case for case in cases if case.get('classname').endswith('.MagicAiDrownInTheLochTest')]
        originals = [f"{case.get('classname')}#{case.get('name')}" for case in cases if case not in authored]
        assert len(authored) == len(projections) and len(originals) == 1
        assert not any(case.find(tag) is not None for case in cases for tag in ('failure', 'error', 'skipped'))
        reference = {p.stem: read(p) for p in (run / 'projection').glob('*.json')}
        assert reference.keys() == projections.keys()
        differences = {key: {stage: {'rust': a.get(stage), engine: b.get(stage)}
                             for stage in sorted(a.keys() | b.keys()) if a.get(stage) != b.get(stage)}
                       for key, a in projections.items() if (b := reference[key]) != a}
        runs[engine] = {
            'pin': read(PINS)[engine]['revision'],
            'authored_windows': len(authored),
            'unchanged_originals_passed': originals,
            'exact_matches': sorted(projections.keys() - differences.keys()),
            'differences': differences,
        }
    return runs


def replays(run, binaries):
    output = run / 'cli'
    output.mkdir()

    def execute(program, args):
        return subprocess.run([binaries.resolve() / program, *map(str, args)], capture_output=True)

    def verified(program, *args):
        result = execute(program, args)
        assert result.returncode == 0, result.stderr.decode()
        return result.stdout

    def recording(path):
        assert b'Rules replay verified' in verified('mtg-runner', 'rules-verify', path)
        checkpoints = read(path)['checkpoints']
        views = []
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
                    assert str(card['id']) not in own['mana_values']
                for key in ('previous_decision', 'next_decision'):
                    decision = frame[key]
                    if decision is not None and decision['actor'] != seat:
                        assert decision['action'] is None
                views.append({'index': index, 'seat': seat, 'sha256': sha256(payload).hexdigest()})
        raw = verified('mtg-desktop', path, '--frame', len(checkpoints) - 1, '--inspect')
        assert json.loads(raw)['inspection']['Game']['checkpoint'] == checkpoints[-1]
        return path.name, views

    paths = sorted((run / 'recordings').glob('*.json'))
    extra = {f'drown-{test}-{seat}' for test in ('bot-true', 'bot-false', 'before-funding') for seat in SEATS}
    assert {p.stem for p in paths} == window_names() | extra
    with ThreadPoolExecutor(max_workers=4) as workers:
        frames = dict(workers.map(recording, paths))

    path = run / 'recordings' / 'counter-loses-graveyard-One.json'

    def action(record, key):
        item, = (row['action'][key] for row in record['case']['decisions']
                 if isinstance(row['action'], dict) and key in row['action'])
        return item

    def cast(record):
        item, = (row['action']['PayWithManaAbilities']['action']['CastMode']
                 for row in record['case']['decisions'] if isinstance(row['action'], dict)
                 and 'CastMode' in row['action'].get('PayWithManaAbilities', {}).get('action', {}))
        return item

    wrong_mode, short_payment, wrong_crypt = (read(path) for _ in range(3))
    cast(wrong_mode)['mode'] = 1
    cast(short_payment)['payment'][2] = 0
    action(wrong_crypt, 'ActivateArtifact')['target'] = 'One'
    rejects = {'changed-mode': wrong_mode, 'short-payment': short_payment,
               'changed-graveyard-target': wrong_crypt}
    for label, altered in rejects.items():
        tampered = output / f'{label}.json'
        save(tampered, altered)
        for program, args in [('mtg-runner', ('rules-verify', tampered)), ('mtg-desktop', (tampered,))]:
            result = execute(program, args)
            assert result.returncode != 0 and not result.stdout
            (output / f'{label}-{program}.log').write_bytes(result.stderr)

    sample = read(path)
    save(output / 'frames.json', frames)
    summary = {
        'engine_source_hash': sample['engine_source_hash'],
        'stock_definitions_content_hash': sample['content_hash'],
        'recordings_verified': len(frames),
        'checkpoints_verified': sum(len(views) // 2 for views in frames.values()),
        'desktop_perspectives_verified': sum(map(len, frames.values())),
        'desktop_inspections_verified': len(frames),
        'tampered_payloads_rejected_by_both_readers': sorted(rejects),
    }
    save(output / 'summary.json', summary)
    print(json.dumps(summary, sort_keys=True))


def preflight(run, binary):
    output = run / 'development'
    output.mkdir()
    pool = read(POOL)
    catalogue = names(run / 'current-catalogue.txt')
    audit = read(run / 'identity-a01.json')
    config = read('fixtures/matches/forest-creatures.json')

    def stock_name(identity):
        card = pool['matrix'][identity]
        name = card['name'] if card['name'] in catalogue else card['faces'][0]['name']
        assert name in catalogue
        return name

    for plan in config['plans']:
        plan['rules'] = []
    rows = {}
    for variant in audit['new_definition_complete_variants']:
        frozen = pool['variants'][variant]
        deck = {zone: {stock_name(c): count for c, count in frozen[zone].items()}
                for zone in ('main', 'sideboard')}
        assert all(len(deck[zone]) == len(frozen[zone]) for zone in deck)
        config['setup']['decks'] = [deck, deck]
        path = output / f'{variant}.json'
        save(path, config)
        result = subprocess.run([binary.resolve(), '--check-development', path],
                                capture_output=True, text=True)
        (output / f'{variant}.stdout').write_text(result.stdout)
        (output / f'{variant}.stderr').write_text(result.stderr)
        digest = sha(path)
        assert result.returncode == 0, result.stderr
        assert f'worker was reaped (fixture SHA-256 {digest})' in result.stdout
        rows[variant] = {'fixture_sha256': digest, 'development_deck_slots_validated': 2,
                         'production_play_accepted': False}
    save(output / 'summary.json', rows)
    print(f'{len(rows)} definition-complete frozen variants opened in both development deck slots')


if __name__ == '__main__':
    cli = argparse.ArgumentParser(description=__doc__)
    sub = cli.add_subparsers(dest='task', required=True)
    for command, args in [('identity', ('before', 'after', 'out')),
                          ('compare', ('rust', 'forge', 'xmage', 'out')),
                          ('replays', ('run', 'binaries')), ('preflight', ('run', 'binary'))]:
        parser = sub.add_parser(command)
        for name in args:
            parser.add_argument(name, type=Path)
    args = cli.parse_args()
    if args.task == 'identity':
        save(args.out, identity(args.before, args.after))
    elif args.task == 'compare':
        save(args.out, compare(args.rust, args.forge, args.xmage))
    elif args.task == 'replays':
        replays(args.run, args.binaries)
    else:
        preflight(args.run, args.binary)
