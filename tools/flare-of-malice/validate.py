"""Verify the Flare of Malice roster delta, pinned comparisons, and replays."""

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

BASE = 'eabe911567a3b4c9a17ebc8211fb08c93550768a'
NAME = 'Flare of Malice'
IDENTITY = '4ce156f8-6b0b-41ce-9e8f-b2735c757406'
POOL = 'data/selected-pool/frozen/pool.json'
ADMISSION = 'data/selected-pool/frozen/admission.json'
PARAGRAPHS = 'data/selected-pool/frozen/reviewed-oracle-paragraphs.json'
BACKLOG = 'docs/coverage/c03/backlog.json'
RULES = 'data/rules/MagicCompRules-20261106.txt'
PINS = 'data/reference-engines.json'
WINDOWS = 'fixtures/flare-of-malice/windows.json'
SEATS = ('One', 'Two')
RULE_NUMBERS = ('110.2', '111.6', '111.7', '115.10a', '117.1a', '118.9a', '118.9d',
                '202.3', '202.3a', '202.3b', '202.3e', '400.7', '601.2a', '601.2b',
                '601.2f', '601.2g', '601.2h', '603.3', '608.2c', '608.2d',
                '614.6', '701.21a', '702.11b', '702.12b', '707.2')


def write(path, value):
    path.write_text(json.dumps(value, sort_keys=True, indent=2) + '\n')


def catalogue(path):
    names = path.read_text().splitlines()
    assert names == sorted(set(names)), path
    return set(names)


def roster(before, after):
    old, current = catalogue(before), catalogue(after)
    assert NAME not in old and current == old | {NAME}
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
    assert {key: oracle[key] for key in face} == face and not oracle.get('all_parts')
    exact = {row['paragraph_id']: use['exact'] for row in read(PARAGRAPHS)
             for use in row['uses'] if use['oracle_id'] == IDENTITY}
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
    assert current - registered == {'Veil of Summer', 'Rough', 'Tumble'} and registered <= current

    def selected(names):
        return {key for key in pool['selected_card_ids'] if names.intersection(
            [pool['matrix'][key]['name'], *(side['name'] for side in pool['matrix'][key]['faces'])])}

    old_selected, current_selected = selected(old), selected(current)
    assert current_selected == old_selected | {IDENTITY}
    histograms = [Counter(), Counter()]
    affected, complete, copies = {}, {}, Counter()
    for key, variant in pool['variants'].items():
        assert variant == backlog['variants'][key]
        members = variant['main'].keys() | variant['sideboard'].keys()
        prior, later = members - old_selected, members - current_selected
        histograms[0][len(prior)] += 1
        histograms[1][len(later)] += 1
        if IDENTITY in members:
            counts = {zone: variant[zone].get(IDENTITY, 0) for zone in ('main', 'sideboard')}
            copies.update(counts)
            assert not admission[key]['play_accepted']
            affected[key] = {'copies': counts, 'missing_after': sorted(later)}
            if not later:
                assert prior == {IDENTITY}
                complete[key] = sorted(name for name, deck in backlog['decks'].items()
                                       if key in deck['variants'])
    assert [hist[0] for hist in histograms] == [330, 332]
    assert len(complete) == 2 and affected.keys() == set(frozen['source_list_usage'])
    inputs = set(live['inputs']) | {POOL, ADMISSION, PARAGRAPHS, BACKLOG, RULES, PINS, WINDOWS,
                                   owner['ticket'], binding['path']}
    return {
        'base_commit': BASE, 'identity': IDENTITY, 'owner_ticket': owner['ticket'],
        'face': face, 'clauses': frozen['ability_review'], 'oracle_source_binding': binding,
        'inputs_sha256': {path: sha(ROOT / path) for path in sorted(inputs)},
        'rules_paragraphs_sha256': rule_hashes,
        'compiled_catalogues_sha256': {'base': sha(before), 'current': sha(after)},
        'compiled_counts': {'base': len(old), 'current': len(current)},
        'selected_identities': len(pool['selected_card_ids']),
        'selected_definitions': {'base': len(old_selected), 'current': len(current_selected)},
        'frozen_variants': len(pool['variants']),
        'definition_complete_variants': {'base': histograms[0][0], 'current': histograms[1][0]},
        'new_definition_complete_variants': complete,
        'affected_variants': affected, 'copies_by_zone': copies,
        'qualification_granted': False,
    }


def compare(rust, forge, xmage):
    def projections(run):
        return {path.stem: read(path) for path in run.glob('*.json')}

    expected = {f"{row['name']}-{seat}" for row in read(WINDOWS) for seat in SEATS}
    reference = projections(rust / 'projections')
    assert reference.keys() == expected
    report = {}
    for engine, run in [('forge', forge), ('xmage', xmage)]:
        assert (run / 'exit').read_text().strip() == '0'
        assert (run / 'project.revision').read_bytes() == (rust / 'project.revision').read_bytes()
        assert not (run / 'project-source.status').read_bytes()
        assert sha(run / 'input.json') == sha(ROOT / WINDOWS)
        assert sha(run / 'adapter.java') == sha(ROOT / 'tools/flare-of-malice' / engine /
                                                'MagicAiFlareOfMaliceTest.java')
        pin = (run / 'revision').read_text().strip()
        assert pin == read(PINS)[engine]['revision']
        cases = [case for xml in (run / 'reports').glob('TEST-*.xml')
                 for case in ElementTree.parse(xml).iter('testcase')]
        assert not any(case.find(tag) is not None for case in cases
                       for tag in ('failure', 'error', 'skipped'))
        authored = [case for case in cases if case.get('classname').endswith('.MagicAiFlareOfMaliceTest')]
        originals = [f"{case.get('classname')}#{case.get('name')}" for case in cases if case not in authored]
        assert len(authored) == len(expected) and originals
        native = projections(run / 'projection')
        assert native.keys() == expected
        differences = {name: {stage: {'rust': value.get(stage), engine: native[name].get(stage)}
                              for stage in value.keys() | native[name].keys()
                              if value.get(stage) != native[name].get(stage)}
                       for name, value in reference.items() if value != native[name]}
        report[engine] = {
            'pin': pin, 'authored_windows': len(authored),
            'archive_sha256': (run / 'archive.sha256').read_text().split()[0],
            'direct_original_references': (run / 'direct-originals.log').read_text().splitlines(),
            'related_originals_passed': sorted(originals),
            'matched_windows': sorted(expected - differences.keys()),
            'differences': differences,
            'empty_choice_callbacks': re.findall('^Empty native choice callback: (.*)$',
                                                (run / 'adapter.log').read_text(), re.MULTILINE),
        }
    return report


def replays(run, binary_dir):
    cli = run / 'cli'
    cli.mkdir()

    def invoke(program, *args, success=True):
        result = subprocess.run([binary_dir.resolve() / program, *map(str, args)], capture_output=True)
        if success:
            assert result.returncode == 0, result.stderr.decode()
        else:
            assert result.returncode != 0 and not result.stdout
        return result

    def check_recording(path):
        assert b'Rules replay verified' in invoke('mtg-runner', 'rules-verify', path).stdout
        checkpoints = read(path)['checkpoints']
        frames = []
        for index, checkpoint in enumerate(checkpoints):
            for seat_index, seat in enumerate(SEATS):
                raw = invoke('mtg-desktop', path, '--frame', index, '--player', seat.lower()).stdout
                game = json.loads(raw)
                assert game['verified'] and game['inspection'] is None
                frame = game['frame']['content']['Game']
                own, other = checkpoint['observations'][seat_index], checkpoint['observations'][1 - seat_index]
                assert frame['observation'] == own
                if frame['decision_actor'] != seat:
                    assert frame['prompt'] is None
                for decision in (frame['previous_decision'], frame['next_decision']):
                    if decision and decision['actor'] != seat:
                        assert decision['action'] is None
                for card in other['state']['own_hand']:
                    assert str(card['id']) not in own['characteristics']
                    assert str(card['id']) not in own['mana_values']
                frames.append(sha256(raw).hexdigest())
        report = invoke('mtg-desktop', path, '--frame', len(checkpoints) - 1, '--inspect').stdout
        assert json.loads(report)['inspection']['Game']['checkpoint'] == checkpoints[-1]
        return path.name, frames

    cases = sorted((run / 'recordings').glob('*.json'))
    names = [row['name'] for row in read(WINDOWS)] + [
        'taxed-sacrifice', 'token-ineligible', 'live-copy-value', 'bot-sacrifice', 'bot-empty']
    assert {path.stem for path in cases} == {f'{name}-{seat}' for name in names for seat in SEATS}
    with ThreadPoolExecutor(max_workers=4) as workers:
        frames = dict(workers.map(check_recording, cases))
    write(cli / 'frame-hashes.json', frames)
    fixture = run / 'recordings/sacrifice-tie-One.json'
    wrong_cost, wrong_sacrifice, wrong_view = (read(fixture) for _ in range(3))

    def bears(seat):
        object_id, = (index for index, card in enumerate(wrong_cost['case']['setup']['objects'], 1)
                      if card == {'card': 'Grizzly Bears', 'owner': seat, 'zone': 'Battlefield'})
        return object_id

    cost = wrong_cost['case']['decisions'][0]['action']['CastSpellPaid']['payment']['Alternative']
    cost['SacrificeCreature']['creature'] = bears('One')
    choice = wrong_sacrifice['case']['decisions'][-1]['action']['Resolve']['choice']['SacrificePermanent']
    choice['permanent'] = bears('Two')
    wrong_view['checkpoints'][-1]['observations'][1]['state']['hand_sizes'][0] += 1
    mutations = {'nonblack-alternative': wrong_cost, 'below-maximum': wrong_sacrifice,
                 'altered-seat-two-observation': wrong_view}
    for label, mutation in mutations.items():
        altered = cli / f'{label}.json'
        write(altered, mutation)
        runner = invoke('mtg-runner', 'rules-verify', altered, success=False)
        desktop = invoke('mtg-desktop', altered, success=False)
        (cli / f'{label}-runner.log').write_bytes(runner.stderr)
        (cli / f'{label}-desktop.log').write_bytes(desktop.stderr)
    sample = read(fixture)
    return {
        'engine_source_hash': sample['engine_source_hash'],
        'stock_definitions_content_hash': sample['content_hash'],
        'recordings': len(cases),
        'checkpoints': sum(len(views) // 2 for views in frames.values()),
        'desktop_perspectives': sum(map(len, frames.values())),
        'desktop_inspections': len(cases),
        'rejected_by_both_cli_readers': sorted(mutations),
    }


def preflight(run, binary):
    output = run / 'development'
    output.mkdir()
    pool = read(POOL)
    names = catalogue(run / 'current-catalogue.txt')
    config = read('fixtures/matches/forest-creatures.json')
    for plan in config['plans']:
        plan['rules'] = []

    def stock_name(identity):
        card = pool['matrix'][identity]
        return next(name for name in [card['name'], *(side['name'] for side in card['faces'])]
                    if name in names)

    rows = {}
    for variant in read(run / 'identity-a01.json')['new_definition_complete_variants']:
        frozen = pool['variants'][variant]
        deck = {zone: {stock_name(card): count for card, count in frozen[zone].items()}
                for zone in ('main', 'sideboard')}
        assert all(len(deck[zone]) == len(frozen[zone]) for zone in deck)
        config['setup']['decks'] = [deck, deck]
        path = output / f'{variant}.json'
        write(path, config)
        result = subprocess.run([binary.resolve(), '--check-development', path],
                                capture_output=True, text=True)
        path.with_suffix('.stdout').write_text(result.stdout)
        path.with_suffix('.stderr').write_text(result.stderr)
        digest = sha(path)
        assert result.returncode == 0, result.stderr
        assert f'worker was reaped (fixture SHA-256 {digest})' in result.stdout
        rows[variant] = {'fixture_sha256': digest, 'validated_deck_slots': 2,
                         'production_play_accepted': False}
    return rows


if __name__ == '__main__':
    cli = argparse.ArgumentParser(description=__doc__)
    sub = cli.add_subparsers(dest='task', required=True)
    for task, args in [('roster', ('before', 'after', 'out')),
                       ('compare', ('rust', 'forge', 'xmage', 'out')),
                       ('replays', ('run', 'binaries', 'out')),
                       ('preflight', ('run', 'binary', 'out'))]:
        command = sub.add_parser(task)
        for arg in args:
            command.add_argument(arg, type=Path)
    args = cli.parse_args()
    if args.task == 'roster':
        result = roster(args.before, args.after)
    elif args.task == 'compare':
        result = compare(args.rust, args.forge, args.xmage)
    elif args.task == 'replays':
        result = replays(args.run, args.binaries)
    else:
        result = preflight(args.run, args.binary)
    write(args.out, result)
